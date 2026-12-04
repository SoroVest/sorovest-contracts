use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::{Client as TokenClient, StellarAssetClient},
    Address, Env,
};

use crate::{ContractError, VestingCore, VestingCoreClient};

fn setup() -> (Env, VestingCoreClient<'static>, TokenClient<'static>, Address) {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(VestingCore, ());
    let client = VestingCoreClient::new(&env, &contract_id);

    let token_admin = Address::generate(&env);
    let token_id = env
        .register_stellar_asset_contract_v2(token_admin.clone())
        .address();
    let token_client = TokenClient::new(&env, &token_id);
    StellarAssetClient::new(&env, &token_id).mint(&token_admin, &1_000_000_000);

    (env, client, token_client, token_admin)
}

fn set_time(env: &Env, t: u64) {
    env.ledger().with_mut(|l| l.timestamp = t);
}

#[test]
fn create_then_claim_after_cliff() {
    let (env, client, token, funder) = setup();
    let grantor = Address::generate(&env);
    let beneficiary = Address::generate(&env);
    token.transfer(&funder, &grantor, &1_000);

    let id = client.create_schedule(
        &grantor,
        &beneficiary,
        &token.address,
        &1_000,
        &0,   // start_time
        &100, // cliff_duration
        &200, // vesting_duration
        &true,
    );

    set_time(&env, 50); // before cliff
    assert_eq!(client.vested_amount(&id), 0);
    let err = client.try_claim(&id);
    assert_eq!(err, Err(Ok(ContractError::NothingToClaim)));

    set_time(&env, 150); // cliff passed, halfway through total duration
    assert_eq!(client.vested_amount(&id), 750);
    let claimed = client.claim(&id);
    assert_eq!(claimed, 750);
    assert_eq!(token.balance(&beneficiary), 750);

    // claiming again immediately with no new vesting yields nothing
    let err = client.try_claim(&id);
    assert_eq!(err, Err(Ok(ContractError::NothingToClaim)));

    set_time(&env, 1_000); // fully vested
    let claimed = client.claim(&id);
    assert_eq!(claimed, 250);
    assert_eq!(token.balance(&beneficiary), 1_000);
}

#[test]
fn revoke_freezes_vested_and_returns_remainder() {
    let (env, client, token, funder) = setup();
    let grantor = Address::generate(&env);
    let beneficiary = Address::generate(&env);
    token.transfer(&funder, &grantor, &1_000);

    let id = client.create_schedule(
        &grantor,
        &beneficiary,
        &token.address,
        &1_000,
        &0,
        &0,
        &100,
        &true,
    );

    set_time(&env, 40); // 40% vested
    let returned = client.revoke(&id);
    assert_eq!(returned, 600);
    assert_eq!(token.balance(&grantor), 600);

    // beneficiary can still claim what had vested before revocation
    assert_eq!(client.vested_amount(&id), 400);
    let claimed = client.claim(&id);
    assert_eq!(claimed, 400);
    assert_eq!(token.balance(&beneficiary), 400);

    // further time passing after revocation does not unlock more
    set_time(&env, 100);
    assert_eq!(client.vested_amount(&id), 400);

    // revoking twice is rejected
    let err = client.try_revoke(&id);
    assert_eq!(err, Err(Ok(ContractError::AlreadyRevoked)));
}

#[test]
fn irrevocable_schedule_cannot_be_revoked() {
    let (env, client, token, funder) = setup();
    let grantor = Address::generate(&env);
    let beneficiary = Address::generate(&env);
    token.transfer(&funder, &grantor, &1_000);

    let id = client.create_schedule(
        &grantor,
        &beneficiary,
        &token.address,
        &1_000,
        &0,
        &0,
        &100,
        &false,
    );

    let err = client.try_revoke(&id);
    assert_eq!(err, Err(Ok(ContractError::NotRevocable)));
}

#[test]
fn rejects_cliff_longer_than_vesting_duration() {
    let (env, client, token, funder) = setup();
    let grantor = Address::generate(&env);
    let beneficiary = Address::generate(&env);
    token.transfer(&funder, &grantor, &1_000);

    let err = client.try_create_schedule(
        &grantor,
        &beneficiary,
        &token.address,
        &1_000,
        &0,
        &200, // cliff > duration
        &100,
        &true,
    );
    assert_eq!(err, Err(Ok(ContractError::CliffExceedsVestingDuration)));
}

#[test]
fn rejects_zero_amount_and_zero_duration() {
    let (env, client, token, funder) = setup();
    let grantor = Address::generate(&env);
    let beneficiary = Address::generate(&env);
    token.transfer(&funder, &grantor, &1_000);

    let err = client.try_create_schedule(
        &grantor, &beneficiary, &token.address, &0, &0, &0, &100, &true,
    );
    assert_eq!(err, Err(Ok(ContractError::InvalidAmount)));

    let err = client.try_create_schedule(
        &grantor, &beneficiary, &token.address, &1_000, &0, &0, &0, &true,
    );
    assert_eq!(err, Err(Ok(ContractError::ZeroVestingDuration)));
}

#[test]
fn unknown_schedule_id_errors() {
    let (_env, client, _token, _funder) = setup();
    let err = client.try_vested_amount(&999);
    assert_eq!(err, Err(Ok(ContractError::ScheduleNotFound)));
}
