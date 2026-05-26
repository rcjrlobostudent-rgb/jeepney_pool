#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env};

#[contracttype]
#[derive(Clone)]
pub enum StorageKey {
    Cooperative,
    Driver,
    CoopShareBps, 
    StablecoinToken,
}

// FIX: Changed from @contract to #[contract]
#[contract]
pub struct JeepneyPool;

// FIX: Changed from @contractimpl to #[contractimpl]
#[contractimpl]
impl JeepneyPool {
    // Initializes the route pool agreement between a driver and their cooperative
    pub fn initialize(env: Env, cooperative: Address, driver: Address, token: Address, coop_share_bps: i128) {
        cooperative.require_auth();
        if coop_share_bps < 0 || coop_share_bps > 10000 {
            panic!("Invalid basis points value");
        }
        env.storage().instance().set(&StorageKey::Cooperative, &cooperative);
        env.storage().instance().set(&StorageKey::Driver, &driver);
        env.storage().instance().set(&StorageKey::StablecoinToken, &token);
        env.storage().instance().set(&StorageKey::CoopShareBps, &coop_share_bps);
    }

    // Processes a single passenger fare split payment instantly
    pub fn pay_fare(env: Env, passenger: Address, fare_amount: i128) {
        passenger.require_auth();

        let cooperative: Address = env.storage().instance().get(&StorageKey::Cooperative).unwrap();
        let driver: Address = env.storage().instance().get(&StorageKey::Driver).unwrap();
        let token_addr: Address = env.storage().instance().get(&StorageKey::StablecoinToken).unwrap();
        let coop_share_bps: i128 = env.storage().instance().get(&StorageKey::CoopShareBps).unwrap();

        // Calculate split values
        let coop_share = (fare_amount * coop_share_bps) / 10000;
        let driver_share = fare_amount - coop_share;

        let token_client = token::Client::new(&env, &token_addr);

        // route split allocations directly on-chain
        if coop_share > 0 {
            token_client.transfer(&passenger, &cooperative, &coop_share);
        }
        if driver_share > 0 {
            token_client.transfer(&passenger, &driver, &driver_share);
        }
    }

    // Read function to check split configuration
    pub fn get_coop_share(env: Env) -> i128 {
        env.storage().instance().get(&StorageKey::CoopShareBps).unwrap_or(0)
    }
}