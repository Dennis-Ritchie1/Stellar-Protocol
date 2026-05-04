# [Wave] Implement Permissionless Liquidation Engine

**Labels:** `drips-wave` `rust-contract` `enhancement` `security`
**Complexity:** High — 200 pts

---

## Background / Context

When a borrower's health factor drops below 1.0 (i.e., `collateral_value_usd < debt_usd`), their position becomes eligible for liquidation. Any account may call `liquidation_engine::liquidate`, repay part of the borrower's debt, and receive the equivalent collateral plus a liquidation bonus (default 5 %).

A well-implemented liquidation engine is essential for protocol solvency. It must atomically verify the health factor, accept the repayment, reduce the borrower's debt, and transfer seized collateral — all within a single Soroban transaction.

Depends on: issues #2 (price oracle) and #4 (lending pool) merged or mocked.

---

## Acceptance Criteria

- [ ] `contracts/liquidation_engine/src/lib.rs` exposes a Soroban contract with:
  - `initialize(admin: Address, lending_pool: Address, oracle: Address)`
  - `liquidate(liquidator: Address, borrower: Address, repay_amount_usd: i128)`
  - `set_lending_pool(new_pool: Address)` — admin-only
- [ ] `liquidate` flow (all steps must be atomic within the transaction):
  1. Call `lending_pool::get_health_factor(borrower)`; revert with `"position healthy"` if ≥ `1e7`.
  2. Require `liquidator` auth (`env.require_auth(&liquidator)`).
  3. Transfer `repay_amount_usd` worth of `velaUSD` from `liquidator` to this contract.
  4. Call `lending_pool::repay` on behalf of `borrower` for `repay_amount_usd`.
  5. Compute `collateral_seized = repay_amount_usd / oracle_price × (1 + liquidation_bonus)`.
  6. Transfer `collateral_seized` from `lending_pool` collateral to `liquidator`.
- [ ] `repay_amount_usd` must not exceed 50 % of the borrower's total debt (close factor = 50 %).
- [ ] Revert with `"exceeds close factor"` if the above limit is breached.
- [ ] Unit tests (mock lending_pool and oracle) cover:
  - [ ] Healthy position cannot be liquidated
  - [ ] Unhealthy position: liquidator receives correct collateral + bonus
  - [ ] Exceeding close factor reverts
  - [ ] Unauthorised liquidator (missing auth) reverts
  - [ ] Collateral seized calculation is correct at boundary values
- [ ] `cargo test -p liquidation_engine` passes; `cargo clippy -p liquidation_engine -- -D warnings` is clean.

---

## Review Expectations

- Complete within **one Wave cycle**.
- Add `Closes #5` in your PR description.
- The close-factor check and health-factor check must both be present; removing either is a security regression and will block merge.
- All fixed-point arithmetic must use checked operations.

---

**Activity Tags:** `rust-contract` `enhancement` `security` `drips-wave`
