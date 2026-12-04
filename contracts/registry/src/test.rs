use soroban_sdk::{testutils::Address as _, vec, Address, Env};

use crate::{RegistryError, VestingRegistry, VestingRegistryClient};

fn setup() -> (Env, VestingRegistryClient<'static>, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();

    let registry_id = env.register(VestingRegistry, ());
    let client = VestingRegistryClient::new(&env, &registry_id);

    let admin = Address::generate(&env);
    let recorder = Address::generate(&env);
    client.initialize(&admin);
    client.add_recorder(&admin, &recorder);

    (env, client, admin, recorder)
}

#[test]
fn records_and_lists_by_grantor_and_beneficiary() {
    let (env, client, _admin, recorder) = setup();
    let grantor = Address::generate(&env);
    let beneficiary = Address::generate(&env);

    client.record_schedule(&recorder, &grantor, &beneficiary, &1);
    client.record_schedule(&recorder, &grantor, &beneficiary, &2);

    assert_eq!(client.schedules_by_grantor(&grantor), vec![&env, 1, 2]);
    assert_eq!(client.schedules_by_beneficiary(&beneficiary), vec![&env, 1, 2]);
}

#[test]
fn unauthorized_recorder_is_rejected() {
    let (env, client, _admin, _recorder) = setup();
    let stranger = Address::generate(&env);
    let grantor = Address::generate(&env);
    let beneficiary = Address::generate(&env);

    let err = client.try_record_schedule(&stranger, &grantor, &beneficiary, &1);
    assert_eq!(err, Err(Ok(RegistryError::NotAuthorizedRecorder)));
}

#[test]
fn removed_recorder_loses_access() {
    let (env, client, admin, recorder) = setup();
    let grantor = Address::generate(&env);
    let beneficiary = Address::generate(&env);

    client.remove_recorder(&admin, &recorder);
    let err = client.try_record_schedule(&recorder, &grantor, &beneficiary, &1);
    assert_eq!(err, Err(Ok(RegistryError::NotAuthorizedRecorder)));
}

#[test]
fn only_admin_can_manage_recorders() {
    let (env, client, _admin, _recorder) = setup();
    let stranger = Address::generate(&env);
    let someone = Address::generate(&env);

    let err = client.try_add_recorder(&stranger, &someone);
    assert_eq!(err, Err(Ok(RegistryError::NotAdmin)));
}

#[test]
fn double_initialize_rejected() {
    let (_env, client, admin, _recorder) = setup();
    let err = client.try_initialize(&admin);
    assert_eq!(err, Err(Ok(RegistryError::AlreadyInitialized)));
}

#[test]
fn unknown_address_returns_empty_list() {
    let (env, client, _admin, _recorder) = setup();
    let nobody = Address::generate(&env);
    assert_eq!(client.schedules_by_grantor(&nobody).len(), 0);
}
