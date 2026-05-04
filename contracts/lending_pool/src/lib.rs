#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env};

#[contract]
pub struct LendingPool;

#[contractimpl]
impl LendingPool {
    /// Initialize the lending pool.
    pub fn initialize(
        _env: Env,
        _admin: Address,
        _oracle: Address,
        _minter: Address,
        _rate_model: Address,
        _min_cr: i128,
        _liquidation_bonus: i128,
    ) {
        // TODO: store config (issue #4)
    }

    /// Deposit collateral.
    pub fn deposit(_env: Env, _asset: Address, _amount: i128) {
        // TODO: transfer + record collateral (issue #4)
    }

    /// Borrow velaUSD.
    pub fn borrow(_env: Env, _amount_usd: i128) {
        // TODO: check CR + mint (issue #4)
    }

    /// Repay velaUSD.
    pub fn repay(_env: Env, _amount_usd: i128) {
        // TODO: burn + reduce debt (issue #4)
    }

    /// Redeem collateral.
    pub fn redeem(_env: Env, _asset: Address, _amount: i128) {
        // TODO: check CR + transfer (issue #4)
    }

    /// Returns the health factor for `account`.
    pub fn get_health_factor(_env: Env, _account: Address) -> i128 {
        // TODO: compute (collateral_usd × 1e7) / debt_usd (issue #4)
        i128::MAX
    }
}
