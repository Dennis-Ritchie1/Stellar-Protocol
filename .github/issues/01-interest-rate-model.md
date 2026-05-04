# [Wave] Implement Jump-Rate Interest Rate Model

**Labels:** `drips-wave` `rust-contract` `enhancement`
**Complexity:** High — 200 pts

---

## Background / Context

Vela Protocol uses a jump-rate interest rate model (similar to Compound v2) to dynamically price borrowing based on pool utilisation. The model lives in the stateless `contracts/interest_rate_model` crate and is called by `lending_pool` on every borrow/repay to compute the current borrow APR and supply APR.

The model must be purely computational (no storage writes) and operate entirely in `i128` fixed-point arithmetic with 7 decimal places (Stellar convention: `1_000_000_0` = 1.0).

Parameters:

| Symbol | Default (7-decimal) | Meaning |
|---|---|---|
| `base_rate` | `200_000` (2 %) | Floor borrow APR |
| `multiplier` | `1_000_000_0` (10 %) | Rate per utilisation unit below kink |
| `jump_multiplier` | `10_000_000_0` (100 %) | Rate per utilisation unit above kink |
| `kink` | `8_000_000_0` (80 %) | Utilisation threshold |

---

## Acceptance Criteria

- [ ] `contracts/interest_rate_model/src/lib.rs` exposes a Soroban contract with two public functions:
  - `borrow_rate(total_deposits: i128, total_borrows: i128) -> i128`
  - `supply_rate(total_deposits: i128, total_borrows: i128, reserve_factor: i128) -> i128`
- [ ] Both functions accept and return values in 7-decimal fixed-point.
- [ ] `borrow_rate` implements the two-segment jump-rate formula exactly as documented in `docs/ARCHITECTURE.md §2.3`.
- [ ] `supply_rate` = `borrow_rate × utilisation × (1 − reserve_factor)` in fixed-point.
- [ ] All arithmetic uses `checked_mul` / `checked_div`; the contract panics with a descriptive message on overflow or division by zero.
- [ ] `total_deposits == 0` returns `base_rate` for `borrow_rate` and `0` for `supply_rate` (no division by zero).
- [ ] Unit tests cover:
  - [ ] Zero utilisation
  - [ ] Utilisation exactly at kink (80 %)
  - [ ] Utilisation above kink (95 %)
  - [ ] Maximum utilisation (100 %)
  - [ ] `supply_rate` with a non-zero `reserve_factor`
- [ ] `cargo test -p interest_rate_model` passes with no warnings.
- [ ] `cargo clippy -p interest_rate_model -- -D warnings` is clean.

---

## Review Expectations

- Keep the implementation within **one Wave cycle**.
- Add `Closes #1` in your PR description.
- Do not add storage or admin functions — this contract is intentionally stateless.
- Doc-comment every public function with parameter units and return units.

---

**Activity Tags:** `rust-contract` `enhancement` `drips-wave`
