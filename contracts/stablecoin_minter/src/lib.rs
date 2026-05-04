#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env};

#[contracttype]
pub struct Config {
    pub admin: Address,
    pub lending_pool: Address,
    pub velausd_sac: Address,
}

#[contracttype]
pub enum DataKey {
    Config,
}

#[contract]
pub struct StablecoinMinter;

#[contractimpl]
impl StablecoinMinter {
    /// Store admin, lending pool, and velaUSD SAC addresses.
    pub fn initialize(env: Env, admin: Address, lending_pool: Address, velausd_sac: Address) {
        admin.require_auth();
        env.storage()
            .instance()
            .set(&DataKey::Config, &Config { admin, lending_pool, velausd_sac });
    }

    /// Mint `amount` velaUSD to `to`. Callable only by the registered lending pool.
    pub fn mint(env: Env, to: Address, amount: i128) {
        assert!(amount > 0, "amount must be positive");
        let cfg: Config = env.storage().instance().get(&DataKey::Config).expect("not initialized");
        cfg.lending_pool.require_auth();
        token::StellarAssetClient::new(&env, &cfg.velausd_sac).mint(&to, &amount);
    }

    /// Burn `amount` velaUSD from `from`. Callable only by the registered lending pool.
    pub fn burn(env: Env, from: Address, amount: i128) {
        assert!(amount > 0, "amount must be positive");
        let cfg: Config = env.storage().instance().get(&DataKey::Config).expect("not initialized");
        cfg.lending_pool.require_auth();
        token::Client::new(&env, &cfg.velausd_sac).burn(&from, &amount);
    }

    /// Returns the current circulating supply of velaUSD.
    pub fn total_supply(env: Env) -> i128 {
        let cfg: Config = env.storage().instance().get(&DataKey::Config).expect("not initialized");
        token::Client::new(&env, &cfg.velausd_sac).total_supply()
    }

    /// Admin-only: replace the lending pool address.
    pub fn set_lending_pool(env: Env, new_pool: Address) {
        let mut cfg: Config = env.storage().instance().get(&DataKey::Config).expect("not initialized");
        cfg.admin.require_auth();
        cfg.lending_pool = new_pool;
        env.storage().instance().set(&DataKey::Config, &cfg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{
        testutils::Address as _,
        token::{Client as TokenClient, StellarAssetClient},
        Address, Env,
    };

    fn setup(e: &Env) -> (StablecoinMinterClient, Address, Address, Address) {
        let admin = Address::generate(e);
        let lending_pool = Address::generate(e);

        // Deploy a real SAC test token
        let sac_admin = Address::generate(e);
        let velausd = e.register_stellar_asset_contract_v2(sac_admin.clone());
        let velausd_id = velausd.address();

        // Grant minting rights to the minter contract
        let minter_id = e.register_contract(None, StablecoinMinter);
        let client = StablecoinMinterClient::new(e, &minter_id);

        e.mock_all_auths();
        // Give the minter contract admin rights on the SAC so it can mint
        StellarAssetClient::new(e, &velausd_id).set_admin(&minter_id);

        client.initialize(&admin, &lending_pool, &velausd_id);
        (client, admin, lending_pool, velausd_id)
    }

    #[test]
    fn mint_increases_supply() {
        let e = Env::default();
        let (client, _, lending_pool, velausd_id) = setup(&e);
        let recipient = Address::generate(&e);

        e.mock_all_auths();
        client.mint(&recipient, &1_000_000_0i128);

        assert_eq!(TokenClient::new(&e, &velausd_id).balance(&recipient), 1_000_000_0);
        assert_eq!(client.total_supply(), 1_000_000_0);
        let _ = lending_pool; // used in auth
    }

    #[test]
    fn burn_decreases_supply() {
        let e = Env::default();
        let (client, _, _, velausd_id) = setup(&e);
        let holder = Address::generate(&e);

        e.mock_all_auths();
        client.mint(&holder, &2_000_000_0i128);
        client.burn(&holder, &1_000_000_0i128);

        assert_eq!(TokenClient::new(&e, &velausd_id).balance(&holder), 1_000_000_0);
    }

    #[test]
    #[should_panic(expected = "amount must be positive")]
    fn zero_mint_rejected() {
        let e = Env::default();
        let (client, _, _, _) = setup(&e);
        e.mock_all_auths();
        client.mint(&Address::generate(&e), &0);
    }

    #[test]
    #[should_panic(expected = "amount must be positive")]
    fn zero_burn_rejected() {
        let e = Env::default();
        let (client, _, _, _) = setup(&e);
        e.mock_all_auths();
        client.burn(&Address::generate(&e), &0);
    }

    #[test]
    #[should_panic]
    fn mint_by_non_lending_pool_rejected() {
        let e = Env::default();
        let (client, _, _, _) = setup(&e);
        // No mock_all_auths → lending_pool auth check fails
        client.mint(&Address::generate(&e), &1_000_000_0);
    }

    #[test]
    fn set_lending_pool_by_admin_succeeds() {
        let e = Env::default();
        let (client, _, _, _) = setup(&e);
        e.mock_all_auths();
        client.set_lending_pool(&Address::generate(&e)); // should not panic
    }

    #[test]
    #[should_panic]
    fn set_lending_pool_by_non_admin_rejected() {
        let e = Env::default();
        let (client, _, _, _) = setup(&e);
        // No mock_all_auths → admin auth check fails
        client.set_lending_pool(&Address::generate(&e));
    }
}
