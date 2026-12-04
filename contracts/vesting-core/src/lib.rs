//! SoroVest Vesting Core — linear/cliff token vesting schedules on Soroban.
//!
//! A grantor locks `total_amount` of a token for a beneficiary, releasing it
//! linearly between an optional cliff and the schedule's end. The beneficiary
//! claims whatever has vested at any time; the grantor may optionally revoke
//! an unfinished schedule, recovering only the still-unvested remainder.
#![no_std]

mod error;
pub mod math;
mod storage;
pub mod types;

#[cfg(test)]
mod test;

use soroban_sdk::{contract, contractimpl, token, Address, Env};

pub use error::ContractError;
use types::VestingSchedule;

#[contract]
pub struct VestingCore;

#[contractimpl]
impl VestingCore {
    /// Create a new vesting schedule and escrow `total_amount` of `token`
    /// into this contract, debited from `grantor`.
    ///
    /// Requires `grantor.require_auth()`. Returns the new schedule's id.
    pub fn create_schedule(
        env: Env,
        grantor: Address,
        beneficiary: Address,
        token: Address,
        total_amount: i128,
        start_time: u64,
        cliff_duration: u64,
        vesting_duration: u64,
        revocable: bool,
    ) -> Result<u64, ContractError> {
        grantor.require_auth();

        if total_amount <= 0 {
            return Err(ContractError::InvalidAmount);
        }
        if vesting_duration == 0 {
            return Err(ContractError::ZeroVestingDuration);
        }
        if cliff_duration > vesting_duration {
            return Err(ContractError::CliffExceedsVestingDuration);
        }

        token::Client::new(&env, &token).transfer(
            &grantor,
            &env.current_contract_address(),
            &total_amount,
        );

        let schedule = VestingSchedule {
            grantor,
            beneficiary,
            token,
            total_amount,
            start_time,
            cliff_duration,
            vesting_duration,
            revocable,
            revoked: false,
            revoked_vested_amount: 0,
            claimed_amount: 0,
        };

        let schedule_id = storage::next_schedule_id(&env);
        storage::set_schedule(&env, schedule_id, &schedule);
        Ok(schedule_id)
    }

    /// Total amount vested so far for `schedule_id` (claimed or not).
    pub fn vested_amount(env: Env, schedule_id: u64) -> Result<i128, ContractError> {
        let schedule =
            storage::get_schedule(&env, schedule_id).ok_or(ContractError::ScheduleNotFound)?;
        math::vested_amount(&schedule, env.ledger().timestamp())
    }

    /// Transfer whatever is currently claimable (vested minus already
    /// claimed) to the beneficiary. Requires `beneficiary.require_auth()`.
    pub fn claim(env: Env, schedule_id: u64) -> Result<i128, ContractError> {
        let mut schedule =
            storage::get_schedule(&env, schedule_id).ok_or(ContractError::ScheduleNotFound)?;
        schedule.beneficiary.require_auth();

        let vested = math::vested_amount(&schedule, env.ledger().timestamp())?;
        let claimable = vested - schedule.claimed_amount;
        if claimable <= 0 {
            return Err(ContractError::NothingToClaim);
        }

        token::Client::new(&env, &schedule.token).transfer(
            &env.current_contract_address(),
            &schedule.beneficiary,
            &claimable,
        );

        schedule.claimed_amount += claimable;
        storage::set_schedule(&env, schedule_id, &schedule);
        Ok(claimable)
    }

    /// Revoke an unfinished, revocable schedule: the amount vested up to
    /// this instant is frozen (still claimable by the beneficiary), and the
    /// remaining unvested balance is returned to the grantor immediately.
    /// Requires `grantor.require_auth()`.
    pub fn revoke(env: Env, schedule_id: u64) -> Result<i128, ContractError> {
        let mut schedule =
            storage::get_schedule(&env, schedule_id).ok_or(ContractError::ScheduleNotFound)?;
        schedule.grantor.require_auth();

        if !schedule.revocable {
            return Err(ContractError::NotRevocable);
        }
        if schedule.revoked {
            return Err(ContractError::AlreadyRevoked);
        }

        let vested_now = math::vested_amount_unrevoked(&schedule, env.ledger().timestamp())?;
        let unvested = schedule.total_amount - vested_now;

        if unvested > 0 {
            token::Client::new(&env, &schedule.token).transfer(
                &env.current_contract_address(),
                &schedule.grantor,
                &unvested,
            );
        }

        schedule.revoked = true;
        schedule.revoked_vested_amount = vested_now;
        storage::set_schedule(&env, schedule_id, &schedule);
        Ok(unvested)
    }

    /// Read-only accessor for a schedule's full stored state.
    pub fn get_schedule(env: Env, schedule_id: u64) -> Result<VestingSchedule, ContractError> {
        storage::get_schedule(&env, schedule_id).ok_or(ContractError::ScheduleNotFound)
    }
}
