use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum RegistryError {
    /// `initialize` was called more than once.
    AlreadyInitialized = 1,
    /// Caller is not the registry admin.
    NotAdmin = 2,
    /// `record_schedule` was called by an address not in the recorder set.
    NotAuthorizedRecorder = 3,
    /// An address's schedule list is already at `MAX_SCHEDULES_PER_ADDRESS`.
    TooManySchedules = 4,
}
