//! Fuzz target for vesting-core's pure vesting-curve math.
//!
//! Exercises `vested_amount_unrevoked` across the full input space (random
//! amounts, durations, and query times, including values at and around the
//! i128 boundary) and checks two invariants that must hold for every input,
//! not just the hand-picked cases in `math.rs`'s unit tests:
//!
//!   1. The result never panics (no unchecked overflow slipping through).
//!   2. The result is always within `[0, total_amount]` — vesting can never
//!      report more than was escrowed, or a negative amount.
//!
//! Run with: `cargo fuzz run fuzz_vested_amount`

#![no_main]

use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use soroban_sdk::testutils::Address as _;
use soroban_sdk::{Address, Env};
use vesting_core::math::vested_amount_unrevoked;
use vesting_core::types::VestingSchedule;

#[derive(Debug, Arbitrary)]
struct Input {
    total_amount_raw: i128,
    start_time: u64,
    cliff_duration: u64,
    vesting_duration_raw: u64,
    now: u64,
}

fuzz_target!(|input: Input| {
    let env = Env::default();

    // total_amount: any non-negative value, including near i128::MAX.
    // `unsigned_abs() as i128` looks sufficient but isn't: i128::MIN's
    // magnitude (2^127) doesn't fit back into i128 (max 2^127 - 1), so the
    // `as i128` cast silently wraps around to a *negative* i128 for that one
    // input — defeating the whole point of unsigned_abs() for exactly the
    // value it was meant to handle. `checked_abs()` returns None only for
    // i128::MIN, so map that single case to i128::MAX instead of wrapping.
    let total_amount = input.total_amount_raw.checked_abs().unwrap_or(i128::MAX);
    // vesting_duration must be > 0 — the contract itself rejects 0 at
    // create_schedule time, so clamp here to only fuzz valid schedules.
    let vesting_duration = input.vesting_duration_raw.max(1);
    // cliff_duration must be <= vesting_duration per create_schedule's
    // validation — clamp so this target only explores reachable states.
    // `saturating_add` guards the case where vesting_duration is already
    // u64::MAX (a legitimate, if extreme, create_schedule input) — a plain
    // `+ 1` there panics on overflow in the harness itself, which is a bug
    // in this fuzz target, not in the production math it's exercising.
    let cliff_duration = input.cliff_duration % vesting_duration.saturating_add(1).max(1);

    let schedule = VestingSchedule {
        grantor: Address::generate(&env),
        beneficiary: Address::generate(&env),
        token: Address::generate(&env),
        total_amount,
        start_time: input.start_time,
        cliff_duration,
        vesting_duration,
        revocable: true,
        revoked: false,
        revoked_vested_amount: 0,
        claimed_amount: 0,
    };

    match vested_amount_unrevoked(&schedule, input.now) {
        Ok(vested) => {
            assert!(vested >= 0, "vested amount went negative: {vested}");
            assert!(
                vested <= total_amount,
                "vested amount {vested} exceeded total_amount {total_amount}"
            );
        }
        // MathOverflow is an acceptable outcome for pathological inputs —
        // the invariant is "never panic and never return an out-of-range
        // value", not "never error".
        Err(_) => {}
    }
});
