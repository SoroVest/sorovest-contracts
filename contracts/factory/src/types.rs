use soroban_sdk::{contracttype, Address};

/// One grant to create as part of a batch. Mirrors `create_schedule`'s
/// per-schedule parameters on vesting-core, minus `grantor`/`token` which
/// are shared across the whole batch.
#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct GrantInput {
    pub beneficiary: Address,
    pub total_amount: i128,
    pub start_time: u64,
    pub cliff_duration: u64,
    pub vesting_duration: u64,
    pub revocable: bool,
}
