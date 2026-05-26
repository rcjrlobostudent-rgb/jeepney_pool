#![cfg(test)]
use super::*;
use soroban_sdk::{testutils::Address as _, token, Address, Env};

fn setup_pool_env<'a>() -> (Env, JeepneyPoolClient, token::Client<'a>, Address, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, JeepneyPool);
    let contract_client = JeepneyPoolClient::new(&env, &contract_id);

    let coop_addr = Address::generate(&env);
    let driver_addr = Address::generate(&env);
    let passenger_addr = Address::generate(&env);

    let token_admin = Address::generate(&env);
    let token_id = env.register_stellar_asset_contract(token_admin.clone());
    let token_client = token::Client::new(&env, &token_id);
    let token_admin_client = token::AdminClient::new(&env, &token_id);

    // Give passenger some fare cash (PHP Stablecoins)
    token_admin_client.mint(&passenger_addr, &100);

    (env, contract_client, token_client, coop_addr, driver_addr, passenger_addr)
}

#[test]
fn test_happy_path_fare_split() {
    let (env, contract_client, token_client, coop, driver, passenger) = setup_pool_env();

    // Initialize with a 20% (2000 BPS) cooperative maintenance split
    contract_client.initialize(&coop, &driver, &token_client.address, &2000);
    
    // Passenger pays a 15 PHP fare
    contract_client.pay_fare(&passenger, &15);

    // Coop gets 20% of 15 = 3 PHP. Driver gets the rest = 12 PHP.
    assert_eq!(token_client.balance(&coop), 3);
    assert_eq!(token_client.balance(&driver), 12);
    assert_eq!(token_client.balance(&passenger), 85);
}

#[test]
#[should_panic(expected = "Invalid basis points value")]
fn test_edge_case_invalid_bps_fails() {
    let (env, contract_client, token_client, coop, driver, _) = setup_pool_env();
    
    // Setting more than 100% (10000 BPS) must fail
    contract_client.initialize(&coop, &driver, &token_client.address, &15000);
}

#[test]
fn test_state_verification_bps() {
    let (env, contract_client, token_client, coop, driver, _) = setup_pool_env();
    contract_client.initialize(&coop, &driver, &token_client.address, &1500);

    assert_eq!(contract_client.get_coop_share(), 1500);
}

#[test]
#[should_panic]
fn test_unauthorized_initialization() {
    let env = Env::default();
    let contract_id = env.register_contract(None, JeepneyPool);
    let contract_client = JeepneyPoolClient::new(&env, &contract_id);

    let coop = Address::generate(&env);
    let driver = Address::generate(&env);
    let token = Address::generate(&env);

    // Fails due to lack of mock authorization setup environment values
    contract_client.initialize(&coop, &driver, &token, &2000);
}

#[test]
#[should_panic]
fn test_insufficient_passenger_funds() {
    let (env, contract_client, token_client, coop, driver, passenger) = setup_pool_env();
    contract_client.initialize(&coop, &driver, &token_client.address, &2000);

    // Passenger trying to pay a 500 PHP fare when they only have 100 PHP will panic
    contract_client.pay_fare(&passenger, &500);
}