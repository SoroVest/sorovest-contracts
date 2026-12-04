//! SoroVest Registry — on-chain index of vesting schedules by grantor and
//! by beneficiary, so a frontend can discover "schedules I created" and
//! "schedules vesting to me" without an off-chain indexer.
//!
//! The registry doesn't learn about schedules automatically — it has no
//! way to observe another contract's storage. Instead, a trusted "recorder"
//! contract (vesting-core and/or factory) calls `record_schedule` as part
//! of the same transaction that creates the schedule. The admin controls
//! which contract addresses are trusted recorders.
#![no_std]

mod error;

#[cfg(test)]
mod test;

use soroban_sdk::{contract, contractimpl, symbol_short, Address, Env, Symbol, Vec};

pub use error::RegistryError;

/// Bound on how many schedule ids are retained per address, to cap storage
/// growth for any single grantor/beneficiary.
pub const MAX_SCHEDULES_PER_ADDRESS: u32 = 10_000;

fn admin_key() -> Symbol {
    symbol_short!("admin")
}

fn recorder_key(recorder: &Address) -> (Symbol, Address) {
    (symbol_short!("recorder"), recorder.clone())
}

fn by_grantor_key(grantor: &Address) -> (Symbol, Address) {
    (symbol_short!("by_grant"), grantor.clone())
}

fn by_beneficiary_key(beneficiary: &Address) -> (Symbol, Address) {
    (symbol_short!("by_benef"), beneficiary.clone())
}

#[contract]
pub struct VestingRegistry;

#[contractimpl]
impl VestingRegistry {
    /// Set the registry admin. Callable exactly once.
    pub fn initialize(env: Env, admin: Address) -> Result<(), RegistryError> {
        if env.storage().instance().has(&admin_key()) {
            return Err(RegistryError::AlreadyInitialized);
        }
        env.storage().instance().set(&admin_key(), &admin);
        Ok(())
    }

    /// Grant `recorder` permission to call `record_schedule`. Admin-only.
    pub fn add_recorder(env: Env, admin: Address, recorder: Address) -> Result<(), RegistryError> {
        Self::require_admin(&env, &admin)?;
        env.storage().persistent().set(&recorder_key(&recorder), &true);
        Ok(())
    }

    /// Revoke `recorder`'s permission to call `record_schedule`. Admin-only.
    pub fn remove_recorder(
        env: Env,
        admin: Address,
        recorder: Address,
    ) -> Result<(), RegistryError> {
        Self::require_admin(&env, &admin)?;
        env.storage().persistent().remove(&recorder_key(&recorder));
        Ok(())
    }

    /// Record that `schedule_id` was created with `grantor` and
    /// `beneficiary`. Requires `recorder.require_auth()` and `recorder`
    /// must have been granted recorder permission via `add_recorder`.
    pub fn record_schedule(
        env: Env,
        recorder: Address,
        grantor: Address,
        beneficiary: Address,
        schedule_id: u64,
    ) -> Result<(), RegistryError> {
        recorder.require_auth();
        if !env
            .storage()
            .persistent()
            .get::<_, bool>(&recorder_key(&recorder))
            .unwrap_or(false)
        {
            return Err(RegistryError::NotAuthorizedRecorder);
        }

        Self::append_bounded(&env, &by_grantor_key(&grantor), schedule_id)?;
        Self::append_bounded(&env, &by_beneficiary_key(&beneficiary), schedule_id)?;
        Ok(())
    }

    /// All schedule ids created by `grantor`, oldest first.
    pub fn schedules_by_grantor(env: Env, grantor: Address) -> Vec<u64> {
        env.storage()
            .persistent()
            .get(&by_grantor_key(&grantor))
            .unwrap_or(Vec::new(&env))
    }

    /// All schedule ids vesting to `beneficiary`, oldest first.
    pub fn schedules_by_beneficiary(env: Env, beneficiary: Address) -> Vec<u64> {
        env.storage()
            .persistent()
            .get(&by_beneficiary_key(&beneficiary))
            .unwrap_or(Vec::new(&env))
    }

    fn require_admin(env: &Env, caller: &Address) -> Result<(), RegistryError> {
        caller.require_auth();
        let admin: Address = env
            .storage()
            .instance()
            .get(&admin_key())
            .ok_or(RegistryError::NotAdmin)?;
        if admin != *caller {
            return Err(RegistryError::NotAdmin);
        }
        Ok(())
    }

    fn append_bounded(
        env: &Env,
        key: &(Symbol, Address),
        schedule_id: u64,
    ) -> Result<(), RegistryError> {
        let mut list: Vec<u64> = env.storage().persistent().get(key).unwrap_or(Vec::new(env));
        if list.len() >= MAX_SCHEDULES_PER_ADDRESS {
            return Err(RegistryError::TooManySchedules);
        }
        list.push_back(schedule_id);
        env.storage().persistent().set(key, &list);
        Ok(())
    }
}
