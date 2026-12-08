//! Pure vesting-curve math, isolated from storage/auth so it's cheap to
//! fuzz and unit-test exhaustively — this is the part most likely to hide
//! an off-by-one or truncation bug.

use crate::error::ContractError;
use crate::types::VestingSchedule;

/// Amount vested as of `now`, ignoring `claimed_amount` (i.e. the total
/// entitlement so far, not what's left to claim).
///
/// - Before `start_time + cliff_duration`: `0`.
/// - At/after `start_time + vesting_duration`: `total_amount` in full.
/// - In between: linear interpolation from the schedule start, truncated
///   down (never over-reports what's vested).
/// - If the schedule has been revoked, returns the amount frozen at the
///   moment of revocation instead of recomputing from `now`.
pub fn vested_amount(schedule: &VestingSchedule, now: u64) -> Result<i128, ContractError> {
    if schedule.revoked {
        return Ok(schedule.revoked_vested_amount);
    }
    vested_amount_unrevoked(schedule, now)
}

/// Same computation as [`vested_amount`] but always recomputed from `now`,
/// regardless of `revoked` — used internally by `revoke()` to work out how
/// much to freeze at the revocation instant, before `revoked` is set.
pub fn vested_amount_unrevoked(
    schedule: &VestingSchedule,
    now: u64,
) -> Result<i128, ContractError> {
    let cliff_time = schedule.start_time.saturating_add(schedule.cliff_duration);
    let end_time = schedule.start_time.saturating_add(schedule.vesting_duration);

    if now < cliff_time {
        return Ok(0);
    }
    if now >= end_time {
        return Ok(schedule.total_amount);
    }

    // cliff_time <= now < end_time, and end_time > start_time (vesting_duration
    // was validated > 0 at creation), so this subtraction and division are safe.
    let elapsed = (now - schedule.start_time) as u128;
    let duration = schedule.vesting_duration as u128;
    let total = schedule.total_amount as u128;

    let scaled = total
        .checked_mul(elapsed)
        .ok_or(ContractError::MathOverflow)?;
    let vested = scaled / duration;

    i128::try_from(vested).map_err(|_| ContractError::MathOverflow)
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Address, Env};

    fn schedule(env: &Env, total: i128, start: u64, cliff: u64, duration: u64) -> VestingSchedule {
        VestingSchedule {
            grantor: Address::generate(env),
            beneficiary: Address::generate(env),
            token: Address::generate(env),
            total_amount: total,
            start_time: start,
            cliff_duration: cliff,
            vesting_duration: duration,
            revocable: true,
            revoked: false,
            revoked_vested_amount: 0,
            claimed_amount: 0,
        }
    }

    #[test]
    fn before_start_is_zero() {
        let env = Env::default();
        let s = schedule(&env, 1_000, 1_000, 0, 100);
        assert_eq!(vested_amount(&s, 500).unwrap(), 0);
    }

    #[test]
    fn before_cliff_is_zero() {
        let env = Env::default();
        let s = schedule(&env, 1_000, 0, 50, 100);
        assert_eq!(vested_amount(&s, 49).unwrap(), 0);
    }

    #[test]
    fn exactly_at_cliff_with_zero_cliff_starts_accruing() {
        let env = Env::default();
        let s = schedule(&env, 1_000, 0, 0, 100);
        assert_eq!(vested_amount(&s, 0).unwrap(), 0);
        assert_eq!(vested_amount(&s, 1).unwrap(), 10);
    }

    #[test]
    fn exactly_at_cliff_with_nonzero_cliff_is_still_zero_until_elapsed_matches() {
        let env = Env::default();
        let s = schedule(&env, 1_000, 0, 50, 100);
        // At the cliff instant itself, elapsed == cliff_duration == 50, so
        // 50/100 of the total is already owed — the cliff unlocks the
        // accrued amount at once, it doesn't reset the clock.
        assert_eq!(vested_amount(&s, 50).unwrap(), 500);
    }

    #[test]
    fn linear_midpoint() {
        let env = Env::default();
        let s = schedule(&env, 1_000, 0, 0, 100);
        assert_eq!(vested_amount(&s, 25).unwrap(), 250);
        assert_eq!(vested_amount(&s, 50).unwrap(), 500);
        assert_eq!(vested_amount(&s, 75).unwrap(), 750);
    }

    #[test]
    fn truncates_down_on_non_divisible_amounts() {
        let env = Env::default();
        let s = schedule(&env, 1_000, 0, 0, 3);
        // 1 of 3 seconds elapsed: 1000/3 = 333.33 -> truncates to 333, never 334.
        assert_eq!(vested_amount(&s, 1).unwrap(), 333);
    }

    #[test]
    fn exactly_at_end_is_full_amount() {
        let env = Env::default();
        let s = schedule(&env, 1_000, 0, 0, 100);
        assert_eq!(vested_amount(&s, 100).unwrap(), 1_000);
    }

    #[test]
    fn past_end_is_still_capped_at_full_amount() {
        let env = Env::default();
        let s = schedule(&env, 1_000, 0, 0, 100);
        assert_eq!(vested_amount(&s, 10_000).unwrap(), 1_000);
    }

    #[test]
    fn revoked_schedule_ignores_now_and_returns_frozen_amount() {
        let env = Env::default();
        let mut s = schedule(&env, 1_000, 0, 0, 100);
        s.revoked = true;
        s.revoked_vested_amount = 420;
        // `now` says fully vested, but revocation froze it at 420.
        assert_eq!(vested_amount(&s, 10_000).unwrap(), 420);
    }

    #[test]
    fn zero_total_amount_is_always_zero() {
        let env = Env::default();
        let s = schedule(&env, 0, 0, 0, 100);
        assert_eq!(vested_amount(&s, 50).unwrap(), 0);
        assert_eq!(vested_amount(&s, 100).unwrap(), 0);
    }

    #[test]
    fn near_max_duration_does_not_panic() {
        // Regression test for a fuzz-harness bug (not a production bug):
        // vesting_duration at u64::MAX is a legitimate, if extreme,
        // create_schedule input (duration isn't capped). Confirms the
        // production math handles it via saturating_add without panicking,
        // both before the cliff and once fully vested.
        let env = Env::default();
        let s = schedule(&env, 1_000, 0, u64::MAX - 1, u64::MAX);
        assert_eq!(vested_amount(&s, 0).unwrap(), 0);
        assert_eq!(vested_amount(&s, u64::MAX).unwrap(), 1_000);
    }

    #[test]
    fn near_i128_max_amount_fully_vested_does_not_go_negative() {
        // Regression test for a fuzz-HARNESS bug (not a production bug): the
        // harness derived total_amount via `total_amount_raw.unsigned_abs()
        // as i128`, which wraps around to a negative value for the single
        // input total_amount_raw == i128::MIN (its magnitude, 2^127, doesn't
        // fit back into i128). That's not a value create_schedule could ever
        // produce — it always validates total_amount > 0 — but this test
        // confirms production math handles a legitimately huge total_amount
        // (i128::MAX, what the fixed harness now clamps to instead) correctly
        // in the "past end_time, return total_amount in full" branch using
        // the exact start_time/cliff/duration/now the fuzzer found.
        let env = Env::default();
        let s = schedule(&env, i128::MAX, 150_323_855_360, 0, 1);
        assert_eq!(vested_amount(&s, u64::MAX).unwrap(), i128::MAX);
    }

    #[test]
    fn large_amount_does_not_overflow() {
        let env = Env::default();
        // A realistic upper bound: ~170 undecillion base units, well under
        // i128::MAX (~1.7e38), vested over a 4-year schedule in seconds.
        let s = schedule(&env, 170_000_000_000_000_000_000_000_000_000, 0, 0, 126_144_000);
        let v = vested_amount(&s, 63_072_000).unwrap(); // halfway
        assert_eq!(v, 85_000_000_000_000_000_000_000_000_000);
    }
}
