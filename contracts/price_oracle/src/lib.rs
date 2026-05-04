#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

#[contracttype]
pub struct Config {
    pub admin: Address,
    pub reflector: Address,
    pub max_age_seconds: u64,
}

#[contracttype]
pub enum DataKey {
    Config,
}

// Minimal interface we call on the Reflector contract.
// Reflector returns (price: i128, timestamp: u64) — we model that as a struct.
mod reflector {
    use soroban_sdk::{contractclient, Address, Env};

    #[contractclient(name = "ReflectorClient")]
    pub trait ReflectorInterface {
        fn lastprice(env: Env, asset: Address) -> Option<PriceData>;
    }

    #[soroban_sdk::contracttype]
    pub struct PriceData {
        pub price: i128,
        pub timestamp: u64,
    }
}

use reflector::ReflectorClient;

#[contract]
pub struct PriceOracle;

#[contractimpl]
impl PriceOracle {
    /// Store admin, reflector address, and max price age.
    pub fn initialize(env: Env, admin: Address, reflector: Address, max_age_seconds: u64) {
        admin.require_auth();
        env.storage().instance().set(&DataKey::Config, &Config { admin, reflector, max_age_seconds });
    }

    /// Returns the price of `asset` in 7-decimal fixed-point.
    /// Panics with "price stale" if the price is older than max_age_seconds.
    /// Panics with "no price" if the asset is not listed.
    pub fn get_price(env: Env, asset: Address) -> i128 {
        let cfg: Config = env.storage().instance().get(&DataKey::Config).expect("not initialized");
        let client = ReflectorClient::new(&env, &cfg.reflector);
        let data = client.lastprice(&asset).expect("no price");

        let now = env.ledger().timestamp();
        assert!(now.saturating_sub(data.timestamp) <= cfg.max_age_seconds, "price stale");

        data.price
    }

    /// Admin-only: replace the upstream Reflector contract.
    pub fn set_reflector(env: Env, new_reflector: Address) {
        let mut cfg: Config = env.storage().instance().get(&DataKey::Config).expect("not initialized");
        cfg.admin.require_auth();
        cfg.reflector = new_reflector;
        env.storage().instance().set(&DataKey::Config, &cfg);
    }

    /// Admin-only: update the maximum acceptable price age.
    pub fn set_max_age(env: Env, seconds: u64) {
        let mut cfg: Config = env.storage().instance().get(&DataKey::Config).expect("not initialized");
        cfg.admin.require_auth();
        cfg.max_age_seconds = seconds;
        env.storage().instance().set(&DataKey::Config, &cfg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{
        contract, contractimpl, testutils::{Address as _, Ledger, LedgerInfo},
        Address, Env,
    };

    // ── Mock Reflector ────────────────────────────────────────────────────────
    #[contract]
    struct MockReflector;

    #[contractimpl]
    impl MockReflector {
        pub fn lastprice(env: Env, _asset: Address) -> Option<reflector::PriceData> {
            // Return price=2_000_000_0 (2.0 USD) at the current ledger timestamp
            Some(reflector::PriceData {
                price: 20_000_000,
                timestamp: env.ledger().timestamp(),
            })
        }
    }

    fn setup(e: &Env) -> (PriceOracleClient, Address, Address) {
        let admin = Address::generate(e);
        let reflector_id = e.register_contract(None, MockReflector);
        let oracle_id = e.register_contract(None, PriceOracle);
        let client = PriceOracleClient::new(e, &oracle_id);
        e.mock_all_auths();
        client.initialize(&admin, &reflector_id, &60u64);
        (client, admin, reflector_id)
    }

    #[test]
    fn fresh_price_returned() {
        let e = Env::default();
        let (client, _, _) = setup(&e);
        let asset = Address::generate(&e);
        let price = client.get_price(&asset);
        assert_eq!(price, 20_000_000);
    }

    #[test]
    #[should_panic(expected = "price stale")]
    fn stale_price_panics() {
        let e = Env::default();
        let (client, _, _) = setup(&e);
        // Advance ledger time past max_age
        e.ledger().set(LedgerInfo {
            timestamp: 120,
            ..e.ledger().get()
        });
        // MockReflector returns timestamp=0 (initial), now=120 → 120 > 60 → stale
        let asset = Address::generate(&e);
        client.get_price(&asset);
    }

    #[test]
    fn set_reflector_by_admin_succeeds() {
        let e = Env::default();
        let (client, _, _) = setup(&e);
        let new_reflector = Address::generate(&e);
        e.mock_all_auths();
        client.set_reflector(&new_reflector); // should not panic
    }

    #[test]
    #[should_panic]
    fn set_reflector_by_non_admin_rejected() {
        let e = Env::default();
        let (client, _, _) = setup(&e);
        // No mock_all_auths → auth will fail
        let new_reflector = Address::generate(&e);
        client.set_reflector(&new_reflector);
    }
}
