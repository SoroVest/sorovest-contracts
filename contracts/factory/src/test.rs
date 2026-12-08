use registry::{VestingRegistry, VestingRegistryClient};
use soroban_sdk::{
    testutils::Address as _,
    token::{Client as TokenClient, StellarAssetClient},
    vec, Address, Env,
};
use vesting_core::{VestingCore, VestingCoreClient};

use crate::{FactoryError, GrantInput, VestingFactory, VestingFactoryClient};

fn setup() -> (
    Env,
    VestingFactoryClient<'static>,
    VestingCoreClient<'static>,
    TokenClient<'static>,
    Address,
    VestingRegistryClient<'static>,
) {
    let env = Env::default();
    // The grantor's auth for create_schedule is required three calls deep
    // (test -> factory -> vesting-core), and vesting-core's own call into
    // the registry is deeper still, so the real transaction must carry
    // explicit auth entries scoped to each nested call for this to work
    // on-chain.
    env.mock_all_auths_allowing_non_root_auth();

    let core_id = env.register(VestingCore, ());
    let core_client = VestingCoreClient::new(&env, &core_id);

    let factory_id = env.register(VestingFactory, ());
    let factory_client = VestingFactoryClient::new(&env, &factory_id);

    let token_admin = Address::generate(&env);
    let token_id = env
        .register_stellar_asset_contract_v2(token_admin.clone())
        .address();
    let token_client = TokenClient::new(&env, &token_id);
    StellarAssetClient::new(&env, &token_id).mint(&token_admin, &1_000_000_000);

    let registry_id = env.register(VestingRegistry, ());
    let registry_client = VestingRegistryClient::new(&env, &registry_id);
    let registry_admin = Address::generate(&env);
    registry_client.initialize(&registry_admin);
    registry_client.add_recorder(&registry_admin, &core_id);

    (
        env,
        factory_client,
        core_client,
        token_client,
        token_admin,
        registry_client,
    )
}

#[test]
fn batch_creates_one_schedule_per_grant() {
    let (env, factory, core, token, funder, registry) = setup();
    let grantor = Address::generate(&env);
    let b1 = Address::generate(&env);
    let b2 = Address::generate(&env);
    token.transfer(&funder, &grantor, &3_000);

    let grants = vec![
        &env,
        GrantInput {
            beneficiary: b1.clone(),
            total_amount: 1_000,
            start_time: 0,
            cliff_duration: 0,
            vesting_duration: 100,
            revocable: true,
        },
        GrantInput {
            beneficiary: b2.clone(),
            total_amount: 2_000,
            start_time: 0,
            cliff_duration: 10,
            vesting_duration: 200,
            revocable: false,
        },
    ];

    let ids = factory.batch_create_schedules(
        &core.address,
        &grantor,
        &token.address,
        &grants,
        &registry.address,
    );
    assert_eq!(ids.len(), 2);

    let s1 = core.get_schedule(&ids.get(0).unwrap());
    assert_eq!(s1.beneficiary, b1);
    assert_eq!(s1.total_amount, 1_000);

    let s2 = core.get_schedule(&ids.get(1).unwrap());
    assert_eq!(s2.beneficiary, b2);
    assert_eq!(s2.total_amount, 2_000);
    assert_eq!(s2.revocable, false);

    // all funds were pulled from the grantor into escrow
    assert_eq!(token.balance(&grantor), 0);

    // both grants were recorded in the registry under the same grantor
    assert_eq!(registry.schedules_by_grantor(&grantor).len(), 2);
    assert_eq!(registry.schedules_by_beneficiary(&b1).len(), 1);
    assert_eq!(registry.schedules_by_beneficiary(&b2).len(), 1);
}

#[test]
fn rejects_empty_batch() {
    let (env, factory, core, token, _funder, registry) = setup();
    let grantor = Address::generate(&env);
    let grants = vec![&env];

    let err = factory.try_batch_create_schedules(
        &core.address,
        &grantor,
        &token.address,
        &grants,
        &registry.address,
    );
    assert_eq!(err, Err(Ok(FactoryError::EmptyBatch)));
}

#[test]
fn rejects_batch_over_max_size() {
    let (env, factory, core, token, funder, registry) = setup();
    let grantor = Address::generate(&env);
    token.transfer(&funder, &grantor, &1_000_000);

    let mut grants = vec![&env];
    for _ in 0..(crate::MAX_BATCH_SIZE + 1) {
        grants.push_back(GrantInput {
            beneficiary: Address::generate(&env),
            total_amount: 1,
            start_time: 0,
            cliff_duration: 0,
            vesting_duration: 10,
            revocable: true,
        });
    }

    let err = factory.try_batch_create_schedules(
        &core.address,
        &grantor,
        &token.address,
        &grants,
        &registry.address,
    );
    assert_eq!(err, Err(Ok(FactoryError::BatchTooLarge)));
}
