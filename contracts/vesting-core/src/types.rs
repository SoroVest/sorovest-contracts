use soroban_sdk::{contracttype, Address};

/// A single vesting grant: `total_amount` of `token`, owned by `beneficiary`,
/// funded by `grantor`, released linearly between `start_time + cliff_duration`
/// and `start_time + vesting_duration`.
#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct VestingSchedule {
    pub grantor: Address,
    pub beneficiary: Address,
    pub token: Address,
    pub total_amount: i128,
    /// Unix timestamp (ledger time) the schedule begins accruing from.
    pub start_time: u64,
    /// Seconds after `start_time` before anything is vested at all.
    /// Must be `<= vesting_duration`. A cliff of `0` means linear-from-start.
    pub cliff_duration: u64,
    /// Seconds after `start_time` at which the schedule is 100% vested.
    pub vesting_duration: u64,
    /// Whether `grantor` may `revoke()` this schedule before it fully vests.
    pub revocable: bool,
    /// Set once `revoke()` is called. Freezes `vested_amount` at the value
    /// it had at the moment of revocation (see `revoked_vested_amount`).
    pub revoked: bool,
    /// Vested amount at the instant of revocation, if `revoked`. Irrelevant
    /// while `revoked == false`.
    pub revoked_vested_amount: i128,
    /// Running total already transferred to the beneficiary via `claim()`.
    pub claimed_amount: i128,
}
