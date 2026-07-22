#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env};

#[test]
fn test_happy_path_mint_and_purchase() {
    let env = Env::default();
    env.mock_all_signatures();

    let contract_id = env.register_contract(None, SolarCreditsContract);
    let client = SolarCreditsContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let operator = Address::generate(&env);
    let buyer = Address::generate(&env);

    // Initialize & Register
    client.initialize(&admin);
    client.register_operator(&operator);

    // Mint 500 kWh of RECs
    let balance_after_mint = client.mint_credits(&operator, &500);
    assert_eq!(balance_after_mint, 500);

    // Corporate Buyer purchases 200 kWh at 2 USDC (scaled) per unit
    client.purchase_credits(&buyer, &operator, &200, &2_000_000);

    // Verify balances post-trade
    assert_eq!(client.get_balance(&operator), 300);
    assert_eq!(client.get_balance(&buyer), 200);
}

#[test]
#[should_panic(expected = "Unauthorized operator")]
fn test_unauthorized_mint_failure() {
    let env = Env::default();
    env.mock_all_signatures();

    let contract_id = env.register_contract(None, SolarCreditsContract);
    let client = SolarCreditsContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let unverified_operator = Address::generate(&env);

    client.initialize(&admin);

    // Should fail because unverified_operator was never registered
    client.mint_credits(&unverified_operator, &100);
}

#[test]
#[should_panic(expected = "Insufficient credit balance")]
fn test_insufficient_balance_purchase() {
    let env = Env::default();
    env.mock_all_signatures();

    let contract_id = env.register_contract(None, SolarCreditsContract);
    let client = SolarCreditsContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let operator = Address::generate(&env);
    let buyer = Address::generate(&env);

    client.initialize(&admin);
    client.register_operator(&operator);

    client.mint_credits(&operator, &50);

    // Attempting to buy 100 kWh when only 50 exist
    client.purchase_credits(&buyer, &operator, &100, &1_000_000);
}

#[test]
fn test_state_verification_total_minted() {
    let env = Env::default();
    env.mock_all_signatures();

    let contract_id = env.register_contract(None, SolarCreditsContract);
    let client = SolarCreditsContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let operator1 = Address::generate(&env);
    let operator2 = Address::generate(&env);

    client.initialize(&admin);
    client.register_operator(&operator1);
    client.register_operator(&operator2);

    client.mint_credits(&operator1, &300);
    client.mint_credits(&operator2, &450);

    assert_eq!(client.get_balance(&operator1), 300);
    assert_eq!(client.get_balance(&operator2), 450);
}

#[test]
#[should_panic(expected = "Already initialized")]
fn test_double_initialization_fails() {
    let env = Env::default();
    env.mock_all_signatures();

    let contract_id = env.register_contract(None, SolarCreditsContract);
    let client = SolarCreditsContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);

    client.initialize(&admin);
    // Double initialize attempt
    client.initialize(&admin);
}