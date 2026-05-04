#![no_std]
use soroban_sdk::{contract, contractimpl, Env};

// All values use 7-decimal fixed-point: 1.0 == 1_000_000_0 (1e7)
const SCALE: i128 = 10_000_000; // 1e7

// Default jump-rate parameters
const BASE_RATE: i128 = 200_000; // 2%
const MULTIPLIER: i128 = 1_000_000; // 10%
const JUMP_MULTIPLIER: i128 = 10_000_000; // 100%
const KINK: i128 = 8_000_000; // 80%

#[contract]
pub struct InterestRateModel;

#[contractimpl]
impl InterestRateModel {
    /// Returns the borrow APR in 7-decimal fixed-point.
    ///
    /// - `total_deposits`: total deposited assets (7-decimal)
    /// - `total_borrows`: total borrowed assets (7-decimal)
    pub fn borrow_rate(_env: Env, total_deposits: i128, total_borrows: i128) -> i128 {
        if total_deposits == 0 {
            return BASE_RATE;
        }
        let util = total_borrows
            .checked_mul(SCALE)
            .expect("overflow")
            .checked_div(total_deposits)
            .expect("div zero");

        if util <= KINK {
            BASE_RATE
                + MULTIPLIER
                    .checked_mul(util)
                    .expect("overflow")
                    .checked_div(SCALE)
                    .expect("div zero")
        } else {
            let normal = MULTIPLIER
                .checked_mul(KINK)
                .expect("overflow")
                .checked_div(SCALE)
                .expect("div zero");
            let excess = JUMP_MULTIPLIER
                .checked_mul(util - KINK)
                .expect("overflow")
                .checked_div(SCALE)
                .expect("div zero");
            BASE_RATE + normal + excess
        }
    }

    /// Returns the supply APR in 7-decimal fixed-point.
    ///
    /// `supply_rate = borrow_rate × utilisation × (1 − reserve_factor)`
    ///
    /// - `reserve_factor`: fraction kept as protocol reserve (7-decimal, e.g. 500_000 = 5%)
    pub fn supply_rate(env: Env, total_deposits: i128, total_borrows: i128, reserve_factor: i128) -> i128 {
        if total_deposits == 0 {
            return 0;
        }
        let borrow_r = Self::borrow_rate(env, total_deposits, total_borrows);
        let util = total_borrows
            .checked_mul(SCALE)
            .expect("overflow")
            .checked_div(total_deposits)
            .expect("div zero");
        let one_minus_rf = SCALE - reserve_factor;

        borrow_r
            .checked_mul(util)
            .expect("overflow")
            .checked_div(SCALE)
            .expect("div zero")
            .checked_mul(one_minus_rf)
            .expect("overflow")
            .checked_div(SCALE)
            .expect("div zero")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::Env;

    fn env() -> Env {
        Env::default()
    }

    fn client(e: &Env) -> InterestRateModelClient {
        let id = e.register_contract(None, InterestRateModel);
        InterestRateModelClient::new(e, &id)
    }

    #[test]
    fn zero_utilisation() {
        let e = env();
        let c = client(&e);
        // 0 borrows → base rate
        assert_eq!(c.borrow_rate(&1_000_000_000, &0), BASE_RATE);
        assert_eq!(c.supply_rate(&1_000_000_000, &0, &500_000), 0);
    }

    #[test]
    fn zero_deposits_returns_base() {
        let e = env();
        let c = client(&e);
        assert_eq!(c.borrow_rate(&0, &0), BASE_RATE);
        assert_eq!(c.supply_rate(&0, &0, &0), 0);
    }

    #[test]
    fn at_kink_80_percent() {
        let e = env();
        let c = client(&e);
        // util = 80% → borrow_rate = base + multiplier * 0.8
        // = 200_000 + 1_000_000 * 8_000_000 / 1e7 = 200_000 + 800_000 = 1_000_000 (10%)
        let rate = c.borrow_rate(&10_000_000_0, &8_000_000_0);
        assert_eq!(rate, 1_000_000);
    }

    #[test]
    fn above_kink_95_percent() {
        let e = env();
        let c = client(&e);
        // util = 95%
        // normal = 1_000_000 * 8_000_000 / 1e7 = 800_000
        // excess = 10_000_000 * (9_500_000 - 8_000_000) / 1e7 = 10_000_000 * 1_500_000 / 1e7 = 1_500_000
        // total = 200_000 + 800_000 + 1_500_000 = 2_500_000 (25%)
        let rate = c.borrow_rate(&10_000_000_0, &9_500_000_0);
        assert_eq!(rate, 2_500_000);
    }

    #[test]
    fn full_utilisation_100_percent() {
        let e = env();
        let c = client(&e);
        // util = 100%
        // excess = 10_000_000 * 2_000_000 / 1e7 = 2_000_000
        // total = 200_000 + 800_000 + 2_000_000 = 3_000_000 (30%)
        let rate = c.borrow_rate(&10_000_000_0, &10_000_000_0);
        assert_eq!(rate, 3_000_000);
    }

    #[test]
    fn supply_rate_with_reserve_factor() {
        let e = env();
        let c = client(&e);
        // util = 50%, borrow_rate = 200_000 + 1_000_000*5_000_000/1e7 = 700_000
        // supply = 700_000 * 5_000_000/1e7 * (1e7 - 500_000)/1e7
        //        = 700_000 * 0.5 * 0.95 = 332_500
        let rate = c.supply_rate(&10_000_000_0, &5_000_000_0, &500_000);
        assert_eq!(rate, 332_500);
    }
}
