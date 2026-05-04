#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env};

#[contract]
pub struct LiquidationEngine;

#[contractimpl]
impl LiquidationEngine {
    /// Initialize the liquidation engine.
    pub fn initialize(_env: Env, _admin: Address, _lending_pool: Address, _oracle: Address) {
        // TODO: store config (issue #5)
    }

    /// Liquidate an unhealthy position.
    pub fn liquidate(_env: Env, _liquidator: Address, _borrower: Address, _repay_amount_usd: i128) {
        // TODO: check health factor, repay, seize collateral (issue #5)
    }

    /// Admin-only: update the lending pool address.
    pub fn set_lending_pool(_env: Env, _new_pool: Address) {
        // TODO: auth check + update (issue #5)
    }
}
