# [Wave] Implement Stablecoin Minter (velaUSD)

**Labels:** `drips-wave` `rust-contract` `enhancement`
**Complexity:** High — 200 pts

---

## Background / Context

`velaUSD` is Vela Protocol's soft-pegged algorithmic stablecoin. Its supply is controlled exclusively by the `stablecoin_minter` contract, which wraps the Soroban [Stellar Asset Contract (SAC)](https://developers.stellar.org/docs/tokens/stellar-asset-contract) for the `velaUSD` token. No external account may mint or burn `velaUSD` directly — only the registered `lending_pool` contract address is authorised to call `mint` and `burn`.

This contract is security-critical: a bug here could allow unbacked stablecoin issuance.

---

## Acceptance Criteria

- [ ] `contracts/stablecoin_minter/src/lib.rs` exposes a Soroban contract with:
  - `initialize(admin: Address, lending_pool: Address, velausd_sac: Address)`
  - `mint(to: Address, amount: i128)` — lending_pool-only
  - `burn(from: Address, amount: i128)` — lending_pool-only
  - `total_supply() -> i128` — read-only
  - `set_lending_pool(new_pool: Address)` — admin-only
- [ ] `mint` and `burn` call the SAC token contract via `token::Client`.
- [ ] `mint` and `burn` enforce caller auth: `env.require_auth(&lending_pool_address)`. Any other caller must cause the transaction to revert.
- [ ] `total_supply` reads the SAC's `total_supply()` and returns it.
- [ ] `amount` must be `> 0`; panic with `"amount must be positive"` otherwise.
- [ ] Config stored in `Instance` storage; `lending_pool` address stored separately for efficient auth checks.
- [ ] Unit tests cover:
  - [ ] Successful mint increases total supply
  - [ ] Successful burn decreases total supply
  - [ ] Mint called by non-lending_pool address is rejected
  - [ ] Burn called by non-lending_pool address is rejected
  - [ ] Zero-amount mint/burn is rejected
  - [ ] `set_lending_pool` by non-admin is rejected
- [ ] `cargo test -p stablecoin_minter` passes; `cargo clippy -p stablecoin_minter -- -D warnings` is clean.

---

## Review Expectations

- Complete within **one Wave cycle**.
- Add `Closes #3` in your PR description.
- This is a security-critical contract. The reviewer will pay particular attention to auth checks. Ensure every auth path is covered by a negative test (i.e., a test that asserts the call is rejected).
- Do not add any logic that bypasses the `lending_pool` auth check under any condition.

---

**Activity Tags:** `rust-contract` `enhancement` `security` `drips-wave`
