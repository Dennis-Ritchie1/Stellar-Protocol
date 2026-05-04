# [Wave] Implement Lending Pool — deposit, borrow, repay, redeem

**Labels:** `drips-wave` `rust-contract` `enhancement`
**Complexity:** High — 200 pts

---

## Background / Context

`lending_pool` is the primary entry point for all user-facing operations in Vela Protocol. It tracks each account's collateral and debt, enforces the minimum collateral ratio, and delegates minting/burning of `velaUSD` to `stablecoin_minter`. It also queries `price_oracle` for USD valuations and `interest_rate_model` for the current borrow rate.

This issue covers the four core user functions. The liquidation path is handled separately in issue #5.

Dependencies: issues #1 (interest rate model), #2 (price oracle), and #3 (stablecoin minter) should be merged first, but you may develop against their interfaces using mock contracts.

---

## Acceptance Criteria

- [ ] `contracts/lending_pool/src/lib.rs` exposes a Soroban contract with:
  - `initialize(admin, oracle, minter, rate_model, min_cr: i128, liquidation_bonus: i128)`
  - `deposit(asset: Address, amount: i128)` — transfers `asset` from invoker; records collateral
  - `borrow(amount_usd: i128)` — checks collateral ratio; calls `stablecoin_minter::mint`
  - `repay(amount_usd: i128)` — calls `stablecoin_minter::burn`; reduces debt
  - `redeem(asset: Address, amount: i128)` — returns collateral if health factor remains ≥ 1 post-withdrawal
  - `get_health_factor(account: Address) -> i128` — returns `(collateral_usd × 1e7) / debt_usd`; returns `i128::MAX` when debt is zero
- [ ] `deposit` uses `token::Client::transfer_from` to pull tokens from the caller.
- [ ] `borrow` reverts with `"undercollateralised"` if post-borrow health factor would fall below `min_cr`.
- [ ] `redeem` reverts with `"undercollateralised"` if post-redeem health factor would fall below `min_cr`.
- [ ] Collateral and debt are stored per-account in `Persistent` storage.
- [ ] All cross-contract addresses (`oracle`, `minter`, `rate_model`) are stored in `Instance` storage and injected at `initialize` time.
- [ ] Unit tests (using mock contracts for oracle, minter, rate_model) cover:
  - [ ] Deposit increases collateral balance
  - [ ] Borrow below limit succeeds; above limit reverts
  - [ ] Repay reduces debt; over-repay reverts
  - [ ] Redeem within safe ratio succeeds; redeem that breaks ratio reverts
  - [ ] `get_health_factor` returns `i128::MAX` for zero-debt account
- [ ] `cargo test -p lending_pool` passes; `cargo clippy -p lending_pool -- -D warnings` is clean.

---

## Review Expectations

- Complete within **one Wave cycle**.
- Add `Closes #4` in your PR description.
- Mock contracts for oracle/minter/rate_model must live in `#[cfg(test)]`.
- Do not implement liquidation logic here — that belongs in issue #5.
- Every arithmetic operation on `i128` must use checked variants.

---

**Activity Tags:** `rust-contract` `enhancement` `drips-wave`
