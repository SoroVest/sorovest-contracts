use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum FactoryError {
    /// `batch_create_schedules` was called with an empty grant list.
    EmptyBatch = 1,
    /// The grant list exceeds `MAX_BATCH_SIZE` — split into multiple calls.
    BatchTooLarge = 2,
}
