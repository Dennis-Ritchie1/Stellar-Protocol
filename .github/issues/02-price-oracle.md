# [Wave] Implement Price Oracle Adapter (Reflector)

**Labels:** `drips-wave` `rust-contract` `enhancement`
**Complexity:** Medium — 150 pts

---

## Background / Context

All USD-denominated calculations in Vela Protocol (health factor, liquidation threshold, borrow limits) depend on reliable on-chain asset prices. Rather than building a custom oracle, Vela adapts the [Reflector](https://reflector.network) oracle — the canonical price feed on Stellar — through a thin adapter contract.

The adapter normalises Reflector's output to 7-decimal fixed-point and enforces a maximum price age to protect against stale data attacks. Downstream contracts (`lending_pool`, `liquidation_engine`) call `price_oracle::get_price(asset)` and receive a uniform `i128`.

---

## Acceptance Criteria

- [ ] `contracts/price_oracle/src/lib.rs` exposes a Soroban contract with:
  - `initialize(admin: Address, reflector: Address, max_age_seconds: u64)`
  - `get_price(asset: Address) -> i128` — returns price in 7-decimal fixed-point
  - `set_reflector(new_reflector: Address)` — admin-only
  - `set_max_age(seconds: u64)` — admin-only
- [ ] `get_price` calls the Reflector contract via a cross-contract `ContractClient` invocation.
- [ ] `get_price` reads the price timestamp from Reflector and panics with `"price stale"` if `ledger_timestamp − price_timestamp > max_age_seconds`.
- [ ] `set_reflector` and `set_max_age` require `admin` auth (`env.require_auth(&admin)`).
- [ ] Config is stored in `Instance` storage under a `DataKey::Config` enum variant.
- [ ] Unit tests use a mock Reflector contract (implement a minimal `MockReflector` in the test module) and cover:
  - [ ] Fresh price returned correctly
  - [ ] Stale price causes panic
  - [ ] Unauthorised `set_reflector` call is rejected
- [ ] `cargo test -p price_oracle` passes; `cargo clippy -p price_oracle -- -D warnings` is clean.

---

## Review Expectations

- Complete within **one Wave cycle**.
- Add `Closes #2` in your PR description.
- The `MockReflector` must live inside `#[cfg(test)]` — do not ship test helpers in production code.
- Do not hard-code any asset addresses; all assets are passed as `Address` arguments.

---

**Activity Tags:** `rust-contract` `enhancement` `drips-wave`
