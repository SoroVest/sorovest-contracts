//! Persistent storage helpers for vesting-core.
//!
//! Schedules live in persistent storage keyed by `schedule_id`; the id
//! counter itself lives in instance storage since it's read/written on
//! every `create_schedule` call.

use soroban_sdk::{symbol_short, Env, Symbol};

use crate::types::VestingSchedule;

/// Bump TTL by this many ledgers whenever a schedule's remaining TTL falls
/// below `SCHEDULE_TTL_THRESHOLD` (~30 days at ~5s/ledger).
pub const SCHEDULE_TTL_THRESHOLD: u32 = 518_400;
pub const SCHEDULE_TTL_EXTEND_TO: u32 = 1_036_800;

fn next_id_key() -> Symbol {
    symbol_short!("next_id")
}

fn schedule_key(schedule_id: u64) -> (Symbol, u64) {
    (symbol_short!("sched"), schedule_id)
}

/// Allocate the next schedule id and persist the incremented counter.
pub fn next_schedule_id(env: &Env) -> u64 {
    let key = next_id_key();
    let id: u64 = env.storage().instance().get(&key).unwrap_or(0);
    env.storage().instance().set(&key, &(id + 1));
    id
}

pub fn get_schedule(env: &Env, schedule_id: u64) -> Option<VestingSchedule> {
    let key = schedule_key(schedule_id);
    env.storage().persistent().get(&key)
}

pub fn set_schedule(env: &Env, schedule_id: u64, schedule: &VestingSchedule) {
    let key = schedule_key(schedule_id);
    env.storage().persistent().set(&key, schedule);
    env.storage().persistent().extend_ttl(
        &key,
        SCHEDULE_TTL_THRESHOLD,
        SCHEDULE_TTL_EXTEND_TO,
    );
}
