//! SoroVest Factory — batch-create vesting schedules in one call.
//!
//! Onboarding a whole team or distributing a community grant means creating
//! many schedules under one token/grantor. Calling `create_schedule` on
//! vesting-core once per beneficiary means one signed transaction per grant;
//! this factory lets a grantor submit the whole batch in a single call,
//! fanning out to vesting-core via cross-contract calls.
#![no_std]

mod error;
mod types;

#[cfg(test)]
mod test;

use soroban_sdk::{contract, contractimpl, vec, Address, Env, Vec};
use vesting_core::VestingCoreClient;

pub use error::FactoryError;
pub use types::GrantInput;

/// Hard cap on grants per call — bounds the cross-contract call count so a
/// single invocation can't blow the instruction budget.
pub const MAX_BATCH_SIZE: u32 = 50;

#[contract]
pub struct VestingFactory;

#[contractimpl]
impl VestingFactory {
    /// Create one vesting schedule per entry in `grants`, all funded by
    /// `grantor` in `token`, via cross-contract calls into the vesting-core
    /// contract at `vesting_core`. Each schedule is recorded in `registry`
    /// (vesting-core must already be a trusted recorder there — this
    /// factory never talks to the registry directly). Returns the new
    /// schedule ids in the same order as `grants`. Requires
    /// `grantor.require_auth()` (vesting-core also requires it per-schedule,
    /// since the auth tree covers the whole invocation).
    pub fn batch_create_schedules(
        env: Env,
        vesting_core: Address,
        grantor: Address,
        token: Address,
        grants: Vec<GrantInput>,
        registry: Address,
    ) -> Result<Vec<u64>, FactoryError> {
        if grants.is_empty() {
            return Err(FactoryError::EmptyBatch);
        }
        if grants.len() > MAX_BATCH_SIZE {
            return Err(FactoryError::BatchTooLarge);
        }

        let client = VestingCoreClient::new(&env, &vesting_core);
        let mut ids = vec![&env];

        for grant in grants.iter() {
            let id = client.create_schedule(
                &grantor,
                &grant.beneficiary,
                &token,
                &grant.total_amount,
                &grant.start_time,
                &grant.cliff_duration,
                &grant.vesting_duration,
                &grant.revocable,
                &registry,
            );
            ids.push_back(id);
        }

        Ok(ids)
    }
}
