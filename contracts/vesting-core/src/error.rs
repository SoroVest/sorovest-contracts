use soroban_sdk::contracterror;

/// Stable error taxonomy — discriminants must never be reordered, only appended.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum ContractError {
    /// `cliff_duration` is greater than `vesting_duration`.
    CliffExceedsVestingDuration = 1,
    /// `vesting_duration` is zero.
    ZeroVestingDuration = 2,
    /// `total_amount` is zero or negative.
    InvalidAmount = 3,
    /// The referenced schedule id does not exist.
    ScheduleNotFound = 4,
    /// Caller is not the schedule's beneficiary.
    NotBeneficiary = 5,
    /// Caller is not the schedule's grantor.
    NotGrantor = 6,
    /// `claim()` was called but nothing is currently claimable.
    NothingToClaim = 7,
    /// `revoke()` was called on a schedule created with `revocable = false`.
    NotRevocable = 8,
    /// `revoke()` was called on a schedule that was already revoked.
    AlreadyRevoked = 9,
    /// Vesting math overflowed i128 — reject rather than return a wrong amount.
    MathOverflow = 10,
}
