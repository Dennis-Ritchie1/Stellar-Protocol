# Vela Protocol — Architecture

## 1. Design Principles

- **Soroban-native**: no EVM assumptions. All state lives in Soroban's key-value `Env` storage; all cross-contract calls use typed `ContractClient` invocations.
- **Over-collateralised by default**: no position may be opened unless the collateral ratio exceeds the configured minimum (default 150 %).
- **Permissionless liquidations**: any account may liquidate an unhealthy position and receive a configurable bonus (default 5 %).
- **Upgradeable via admin multisig**: each contract stores an `admin` address; governance can replace the WASM hash via `update_current_contract_wasm`.

---

## 2. Contract Inventory

### 2.1 `lending_pool`

**Entry point for all user-facing operations.**

| Function | Auth | Description |
|---|---|---|
| `deposit(asset, amount)` | invoker | Transfer `asset` from caller; record collateral |
| `borrow(amount_usd)` | invoker | Call `stablecoin_minter::mint`; record debt |
| `repay(amount_usd)` | invoker | Call `stablecoin_minter::burn`; reduce debt |
| `redeem(asset, amount)` | invoker | Return collateral if health factor remains ≥ 1 |
| `get_health_factor(account)` | none | `(collateral_usd * 1e7) / debt_usd` |

**Storage keys** (all `Persistent`):

```rust
enum DataKey {
    Collateral(Address),   // i128 — stroops of XLM (or token units)
    Debt(Address),         // i128 — velaUSD units (7 decimals)
    Config,                // PoolConfig { min_cr, liquidation_bonus, oracle, minter }
}
```

**Health factor formula:**

```
health_factor = (collateral_value_usd × 1e7) / debt_usd
```

A position is liquidatable when `health_factor < 1e7` (i.e., < 1.0 in fixed-point).

---

### 2.2 `stablecoin_minter`

**Mints and burns `velaUSD`; the only contract authorised to call the SAC `mint`/`burn` on the stablecoin asset.**

| Function | Auth | Description |
|---|---|---|
| `mint(to, amount)` | lending_pool only | Mint `amount` velaUSD to `to` |
| `burn(from, amount)` | lending_pool only | Burn `amount` velaUSD from `from` |
| `total_supply()` | none | Read current circulating supply |

Auth is enforced via `env.current_contract_address()` check — only the registered `lending_pool` contract address may call `mint`/`burn`.

---

### 2.3 `interest_rate_model`

**Stateless jump-rate curve. No storage writes; pure computation.**

Parameters (stored in `lending_pool` config):

| Symbol | Default | Meaning |
|---|---|---|
| `base_rate` | 2 % | Minimum borrow APR |
| `multiplier` | 10 % | Rate increase per utilisation unit |
| `jump_multiplier` | 100 % | Rate increase above kink |
| `kink` | 80 % | Utilisation threshold for jump |

```
utilisation = total_borrows / total_deposits

if utilisation <= kink:
    borrow_rate = base_rate + multiplier × utilisation
else:
    borrow_rate = base_rate + multiplier × kink
                + jump_multiplier × (utilisation − kink)

supply_rate = borrow_rate × utilisation × (1 − reserve_factor)
```

All arithmetic uses `i128` with 7-decimal fixed-point (Stellar convention).

---

### 2.4 `price_oracle`

**Thin adapter over the [Reflector](https://reflector.network) on-chain oracle.**

| Function | Auth | Description |
|---|---|---|
| `get_price(asset)` | none | Returns `i128` price with 7 decimals |
| `set_reflector(address)` | admin | Update the upstream oracle contract |

The adapter normalises Reflector's price feed to 7-decimal fixed-point so all downstream contracts use a uniform representation.

---

### 2.5 `liquidation_engine`

**Permissionless; callable by any account.**

| Function | Auth | Description |
|---|---|---|
| `liquidate(borrower, repay_amount)` | invoker | Repay debt on behalf of `borrower`; seize collateral + bonus |

**Liquidation flow:**

1. Assert `lending_pool::get_health_factor(borrower) < 1e7`.
2. Caller transfers `repay_amount` velaUSD to this contract.
3. Contract calls `lending_pool::repay` on behalf of borrower.
4. Collateral seized = `repay_amount_usd / collateral_price × (1 + liquidation_bonus)`.
5. Seized collateral transferred to caller.

---

## 3. Cross-Contract Call Graph

```
lending_pool
  ├── → interest_rate_model::borrow_rate()      (read-only)
  ├── → price_oracle::get_price()               (read-only)
  └── → stablecoin_minter::mint() / burn()      (state-mutating, auth-gated)

liquidation_engine
  ├── → lending_pool::get_health_factor()       (read-only)
  ├── → lending_pool::repay()                   (state-mutating)
  └── → price_oracle::get_price()               (read-only)
```

All cross-contract calls pass the callee's `Address` as a constructor argument (dependency injection), enabling mock substitution in tests.

---

## 4. Security Considerations

- **Re-entrancy**: Soroban's single-threaded, deterministic execution model prevents re-entrancy by design. No re-entrancy guards are needed.
- **Integer overflow**: all arithmetic uses `checked_add` / `checked_mul`; panics on overflow rather than wrapping.
- **Oracle manipulation**: `price_oracle` enforces a maximum age on price data (configurable, default 60 s). Stale prices cause the transaction to revert.
- **Admin key rotation**: admin address is stored in `Instance` storage; rotation requires the current admin to sign.
- **Collateral ratio floor**: `min_cr` cannot be set below 110 % by governance to prevent systemic under-collateralisation.

---

## 5. Testing Strategy

Each contract has a `tests/` module compiled with `#[cfg(test)]` using `soroban_sdk::testutils`:

- **Unit tests**: pure function logic (rate curves, health factor math).
- **Integration tests**: multi-contract scenarios using `soroban_sdk::testutils::Env` with registered contract instances.
- **Fuzz targets** (future): `cargo-fuzz` entry points for arithmetic-heavy functions.

CI runs `cargo test --workspace` and `cargo clippy --workspace -- -D warnings` on every PR.
