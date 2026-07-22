#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, Symbol};

// Storage keys for contract state management
#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    GridOperator(Address),
    CreditBalance(Address),
    TotalMinted,
}

// Energy Credit record structure
#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct EnergyCredit {
    pub kwh_amount: u64,
    pub price_per_kwh_usdc: u64,
    pub verified: bool,
}

const USDC_PRECISION: u64 = 1_000_000; // 7 decimals standard, scaled for micro-units

#[contract]
pub struct SolarCreditsContract;

#[contractimpl]
impl SolarCreditsContract {
    /// Initializes the contract with an admin address
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::TotalMinted, &0u64);
    }

    /// Registers a microgrid operator authorized to issue carbon credits
    pub fn register_operator(env: Env, operator: Address) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        env.storage().instance().set(&DataKey::GridOperator(operator.clone()), &true);
    }

    /// Mints verified Solar Renewable Energy Credits (RECs) based on verified kWh output
    pub fn mint_credits(env: Env, operator: Address, kwh_amount: u64) -> u64 {
        operator.require_auth();

        // Verify authorized status
        let is_authorized: bool = env
            .storage()
            .instance()
            .get(&DataKey::GridOperator(operator.clone()))
            .unwrap_or(false);
        if !is_authorized {
            panic!("Unauthorized operator");
        }

        // Fetch and update balances
        let current_balance: u64 = env
            .storage()
            .instance()
            .get(&DataKey::CreditBalance(operator.clone()))
            .unwrap_or(0);

        let new_balance = current_balance + kwh_amount;
        env.storage().instance().set(&DataKey::CreditBalance(operator.clone()), &new_balance);

        let total_minted: u64 = env.storage().instance().get(&DataKey::TotalMinted).unwrap_or(0);
        env.storage().instance().set(&DataKey::TotalMinted, &(total_minted + kwh_amount));

        // Publish event
        env.events().publish(
            (symbol_short!("mint"), operator),
            kwh_amount,
        );

        new_balance
    }

    /// Atomic settlement: Corporate buyer purchases RECs directly using USDC equivalent units
    pub fn purchase_credits(
        env: Env,
        buyer: Address,
        seller: Address,
        kwh_amount: u64,
        price_per_kwh: u64,
    ) {
        buyer.require_auth();

        let seller_balance: u64 = env
            .storage()
            .instance()
            .get(&DataKey::CreditBalance(seller.clone()))
            .unwrap_or(0);

        if seller_balance < kwh_amount {
            panic!("Insufficient credit balance");
        }

        // Deduct credits from seller
        env.storage().instance().set(
            &DataKey::CreditBalance(seller.clone()),
            &(seller_balance - kwh_amount),
        );

        // Credit buyer
        let buyer_balance: u64 = env
            .storage()
            .instance()
            .get(&DataKey::CreditBalance(buyer.clone()))
            .unwrap_or(0);
        env.storage().instance().set(
            &DataKey::CreditBalance(buyer.clone()),
            &(buyer_balance + kwh_amount),
        );

        let total_cost = kwh_amount * price_per_kwh;

        // Publish settlement event
        env.events().publish(
            (symbol_short!("trade"), buyer, seller),
            total_cost,
        );
    }

    /// Read function to fetch user's REC balance
    pub fn get_balance(env: Env, account: Address) -> u64 {
        env.storage()
            .instance()
            .get(&DataKey::CreditBalance(account))
            .unwrap_or(0)
    }
}