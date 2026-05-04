# Vela Protocol

**Decentralized Lending, Borrowing & Algorithmic Stablecoin on Stellar (Soroban)**

Vela Protocol is a fully on-chain, over-collateralized lending and borrowing protocol built natively on the Stellar network using Soroban smart contracts. Users deposit XLM and other Stellar assets as collateral to borrow `velaUSD` — a soft-pegged algorithmic stablecoin whose supply is governed entirely by on-chain collateral ratios, a dynamic interest rate model, and a permissionless liquidation engine. Unlike cross-chain ports of Ethereum DeFi, Vela is designed from the ground up for Soroban's execution model: deterministic fees, native asset semantics, and composable contract-to-contract invocations — delivering capital efficiency and security that legacy EVM bridges cannot match on Stellar.

This repository is an active participant in the **[Stellar Drips Wave](https://drips.network)** open-source funding program. Every merged contribution earns on-chain points redeemable through the Wave. Whether you are a Rust systems engineer, a DeFi protocol designer, or a technical writer, there is a scoped, well-defined issue waiting for you. All work is test-driven, all reviews are thorough, and all contributors are credited on-chain. Browse the [open issues](../../issues), pick a task tagged `drips-wave`, and join us in building the most robust lending primitive on Stellar.

---

## Table of Contents

1. [How It Works](#how-it-works)
2. [The velaUSD Stablecoin](#the-velausd-stablecoin)
3. [Interest Rate Model](#interest-rate-model)
4. [Liquidation Engine](#liquidation-engine)
5. [Architecture](#architecture)
6. [Contract Reference](#contract-reference)
7. [Security Model](#security-model)
8. [Repository Layout](#repository-layout)
9. [Quick Start](#quick-start)
10. [Deploy to Testnet](#deploy-to-testnet)
11. [CLI Interactions](#cli-interactions)
12. [Frontend (dApp)](#frontend-dapp)
13. [Contributing](#contributing)

---

## How It Works

Vela Protocol operates as a collateralized debt position (CDP) system. The lifecycle of a user interaction is:

### 1. Deposit Collateral

A user calls `lending_pool::deposit(asset, amount)`. The lending pool pulls the specified token from the user's account using a Soroban token transfer and records the deposited amount against the user's address in `Persistent` storage. Currently supported collateral is native XLM (via its Stellar Asset Contract), with additional assets configurable by governance.

### 2. Borrow velaUSD

The user calls `lending_pool::borrow(amount_usd)`. Before minting, the pool:

1. Fetches the current USD price of the user's collateral from `price_oracle::get_price`.
2. Computes the **health factor** after the hypothetical borrow:
   ```
   health_factor = (collateral_value_usd × 1e7) / (existing_debt + new_borrow)
   ```
3. Reverts with `"undercollateralised"` if the health factor would fall below the configured minimum collateral ratio (default **150%**, represented as `15_000_000` in 7-decimal fixed-point).
4. If safe, calls `stablecoin_minter::mint(user, amount_usd)` to issue fresh `velaUSD` directly to the user.
5. Records the new debt in `Persistent` storage.

### 3. Accrue Interest

Interest accrues continuously based on pool utilisation. The `interest_rate_model` contract implements a **jump-rate curve**: borrow rates are low at low utilisation and spike sharply above the 80% kink to incentivise repayment and new deposits. The lending pool reads the current borrow rate on every borrow/repay and applies it to outstanding debt.

### 4. Repay

The user calls `lending_pool::repay(amount_usd)`. The pool calls `stablecoin_minter::burn(user, amount_usd)` to destroy the velaUSD, then reduces the user's recorded debt. Partial repayments are supported.

### 5. Redeem Collateral

The user calls `lending_pool::redeem(asset, amount)`. The pool checks that the health factor after withdrawal remains above the minimum collateral ratio, then transfers the collateral back to the user.

---

## The velaUSD Stablecoin

`velaUSD` is Vela Protocol's native algorithmic stablecoin, soft-pegged to 1 USD. It is implemented as a standard **Stellar Asset Contract (SAC)** — meaning it is a first-class Stellar asset, transferable via the Stellar DEX, and compatible with any wallet or application that supports Stellar tokens.

**Key properties:**

- **Backed 1:1 by on-chain collateral.** Every velaUSD in circulation corresponds to at least 1.50 USD worth of locked collateral (at the default 150% minimum collateral ratio). There is no fractional reserve.
- **Supply is protocol-controlled.** Only the `stablecoin_minter` contract can call `mint` or `burn` on the velaUSD SAC. The minter itself only accepts calls from the registered `lending_pool` address, enforced via `require_auth`. No admin key or multisig can mint velaUSD outside of a collateralized borrow.
- **Soft peg via incentives.** If velaUSD trades below $1 on the Stellar DEX, arbitrageurs can buy it cheaply and repay loans at face value, profiting from the discount and reducing supply. If it trades above $1, new borrows become attractive, increasing supply. These forces keep the peg tight without requiring a central stabilizer.
- **7-decimal precision.** All velaUSD amounts use Stellar's native 7-decimal fixed-point convention (`1_000_000_0` = 1.0 velaUSD), consistent with XLM and all other Stellar assets.

---

## Interest Rate Model

Vela uses a **jump-rate interest rate model** — the same design proven by Compound v2 — adapted for Soroban's `i128` fixed-point arithmetic.

**Utilisation ratio:**
```
utilisation = total_borrows / total_deposits
```

**Borrow rate (two-segment):**
```
if utilisation ≤ kink (80%):
    borrow_rate = base_rate + multiplier × utilisation

if utilisation > kink:
    borrow_rate = base_rate + multiplier × kink
                + jump_multiplier × (utilisation − kink)
```

**Supply rate:**
```
supply_rate = borrow_rate × utilisation × (1 − reserve_factor)
```

**Default parameters:**

| Parameter | Value | Meaning |
|---|---|---|
| `base_rate` | 2% | Floor APR regardless of utilisation |
| `multiplier` | 10% | Gradual rate increase below kink |
| `jump_multiplier` | 100% | Steep rate increase above kink |
| `kink` | 80% | Utilisation threshold for the jump |
| `reserve_factor` | 5% | Fraction of interest kept as protocol reserve |

The jump at 80% utilisation is intentional: it strongly incentivises repayment and new deposits before the pool becomes illiquid, protecting depositors.

The `interest_rate_model` contract is **stateless** — it performs pure computation with no storage reads or writes. This makes it cheap to call and easy to replace via governance without migrating any state.

---

## Liquidation Engine

When a borrower's collateral value falls (due to price movement) such that their health factor drops below 1.0, their position becomes **liquidatable**.

**Health factor:**
```
health_factor = (collateral_value_usd × 1e7) / debt_usd

healthy:      health_factor ≥ 1e7  (≥ 1.0)
liquidatable: health_factor < 1e7  (< 1.0)
```

**Liquidation flow:**

Any account (the "liquidator") may call `liquidation_engine::liquidate(borrower, repay_amount_usd)`:

1. The engine asserts `health_factor(borrower) < 1e7`. Healthy positions cannot be touched.
2. The liquidator's `repay_amount_usd` must not exceed **50% of the borrower's total debt** (the close factor). This prevents full liquidations in a single transaction, giving borrowers a chance to self-rescue.
3. The liquidator transfers `repay_amount_usd` of velaUSD to the engine.
4. The engine calls `lending_pool::repay` on behalf of the borrower, reducing their debt.
5. The engine computes collateral to seize:
   ```
   collateral_seized = (repay_amount_usd / collateral_price) × (1 + liquidation_bonus)
   ```
6. The seized collateral (including the 5% bonus) is transferred to the liquidator.

The liquidation bonus (default **5%**) is the liquidator's profit. It creates a direct financial incentive for any market participant to monitor positions and liquidate unhealthy ones, keeping the protocol solvent without requiring a centralized keeper.

---

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│                      Client / dApp                      │
└────────────────────────┬────────────────────────────────┘
                         │ invoke
          ┌──────────────▼──────────────┐
          │       Lending Pool          │  ← entry point for deposit/borrow/repay/redeem
          └──┬──────────┬───────────────┘
             │          │ cross-contract calls
    ┌────────▼──┐  ┌────▼──────────────┐
    │  Interest │  │  Stablecoin Minter│  ← mints/burns velaUSD
    │Rate Model │  └────────┬──────────┘
    └───────────┘           │
          ┌─────────────────▼──────────┐
          │      Liquidation Engine    │  ← permissionless, incentivised
          └─────────────────┬──────────┘
                            │ reads
                   ┌────────▼────────┐
                   │  Price Oracle   │  ← Reflector adapter
                   └─────────────────┘
```

**Cross-contract call graph:**

```
lending_pool
  ├── → interest_rate_model::borrow_rate()      (read-only, stateless)
  ├── → price_oracle::get_price()               (read-only)
  └── → stablecoin_minter::mint() / burn()      (state-mutating, auth-gated)

liquidation_engine
  ├── → lending_pool::get_health_factor()       (read-only)
  ├── → lending_pool::repay()                   (state-mutating)
  └── → price_oracle::get_price()               (read-only)
```

All cross-contract addresses are injected at `initialize` time (dependency injection), enabling mock substitution in tests without any special test infrastructure.

---

## Contract Reference

### `lending_pool`

The primary entry point. Tracks per-account collateral and debt in `Persistent` storage.

| Function | Auth | Description |
|---|---|---|
| `initialize(admin, oracle, minter, rate_model, min_cr, liquidation_bonus)` | admin | One-time setup |
| `deposit(asset, amount)` | invoker | Pull collateral from caller; record balance |
| `borrow(amount_usd)` | invoker | Check CR; mint velaUSD to caller |
| `repay(amount_usd)` | invoker | Burn velaUSD from caller; reduce debt |
| `redeem(asset, amount)` | invoker | Return collateral if CR remains safe |
| `get_health_factor(account)` | none | Returns `(collateral_usd × 1e7) / debt_usd`; `i128::MAX` if no debt |

### `stablecoin_minter`

Controls the velaUSD SAC. No external account can mint or burn velaUSD directly.

| Function | Auth | Description |
|---|---|---|
| `initialize(admin, lending_pool, velausd_sac)` | admin | One-time setup |
| `mint(to, amount)` | lending_pool only | Issue velaUSD |
| `burn(from, amount)` | lending_pool only | Destroy velaUSD |
| `total_supply()` | none | Current circulating supply |
| `set_lending_pool(new_pool)` | admin | Update authorized caller |

### `interest_rate_model`

Stateless. No storage. Pure computation.

| Function | Auth | Description |
|---|---|---|
| `borrow_rate(total_deposits, total_borrows)` | none | Jump-rate borrow APR (7-decimal) |
| `supply_rate(total_deposits, total_borrows, reserve_factor)` | none | Supply APR (7-decimal) |

### `price_oracle`

Thin adapter over [Reflector](https://reflector.network), the canonical on-chain price feed on Stellar.

| Function | Auth | Description |
|---|---|---|
| `initialize(admin, reflector, max_age_seconds)` | admin | One-time setup |
| `get_price(asset)` | none | 7-decimal USD price; panics if stale |
| `set_reflector(new_reflector)` | admin | Update upstream oracle |
| `set_max_age(seconds)` | admin | Update staleness threshold |

### `liquidation_engine`

Permissionless. Any account may call `liquidate`.

| Function | Auth | Description |
|---|---|---|
| `initialize(admin, lending_pool, oracle)` | admin | One-time setup |
| `liquidate(liquidator, borrower, repay_amount_usd)` | liquidator | Repay debt; seize collateral + 5% bonus |
| `set_lending_pool(new_pool)` | admin | Update lending pool address |

---

## Security Model

**Re-entrancy** — Not possible. Soroban's execution model is single-threaded and deterministic. Each contract invocation completes fully before any other can begin. No re-entrancy guards are needed or used.

**Integer overflow** — All arithmetic on `i128` uses `checked_mul` / `checked_div`. The contract panics with a descriptive message on overflow rather than silently wrapping. This is enforced by `overflow-checks = true` in the release profile.

**Oracle manipulation** — `price_oracle` enforces a configurable maximum price age (default 60 seconds). Any transaction that reads a price older than this threshold reverts with `"price stale"`. This prevents flash-loan-style oracle manipulation using stale data.

**Unauthorized minting** — `stablecoin_minter::mint` and `burn` call `lending_pool.require_auth()`. The Soroban auth framework ensures this check cannot be bypassed — if the lending pool contract did not authorize the call (either as the transaction invoker or via `authorize_as_current_contract`), the transaction reverts unconditionally.

**Collateral ratio floor** — The `min_cr` parameter cannot be set below 110% by governance. This is enforced in `initialize` and any future governance setter, preventing systemic under-collateralization even if governance is compromised.

**Admin key rotation** — The `admin` address is stored in `Instance` storage. Rotation requires the current admin to sign. Governance can transition to a multisig or DAO address at any time by calling `set_admin` with the current admin's authorization.

**Close factor** — Liquidations are capped at 50% of a borrower's debt per transaction. This prevents predatory full-liquidations of positions that are only slightly underwater, giving borrowers time to add collateral or self-liquidate.

---

## Repository Layout

```
contracts/
  lending_pool/           ← 🔲 stub (issue #4)
  stablecoin_minter/      ← ✅ complete
  interest_rate_model/    ← ✅ complete
  price_oracle/           ← ✅ complete
  liquidation_engine/     ← 🔲 stub (issue #5)
docs/
  ARCHITECTURE.md         ← detailed contract design & formulas
scripts/
  deploy.sh               ← deploy all contracts to testnet
  interact.sh             ← example deposit/borrow/repay flow
frontend/
  app/
    layout.tsx
    page.tsx              ← dashboard: health factor, deposit, borrow, repay
    globals.css
  lib/
    contracts.ts          ← buildTx / submitTx / typed helpers
    wallet.ts             ← StellarWalletsKit (Freighter / xBull)
  package.json
  next.config.js
.github/
  ISSUE_TEMPLATE/
    bug_report.yml
    drips_wave_task.yml
  issues/                 ← 5 ready-to-publish Drips Wave issues
CONTRIBUTING.md
Cargo.toml                ← workspace root
```

---

## Quick Start

```bash
# Prerequisites: Rust stable + wasm32 target + soroban-cli
rustup target add wasm32-unknown-unknown
cargo install --locked soroban-cli

# Build and test
cargo build --workspace
cargo test --workspace
soroban contract build --workspace
```

---

## Deploy to Testnet

```bash
# Required
export ADMIN_SECRET_KEY="S..."       # Stellar secret key for the deployer account
export VELAUSD_SAC_ID="C..."         # Pre-issued velaUSD Stellar Asset Contract address

# Optional (has a default testnet Reflector address)
export REFLECTOR_CONTRACT_ID="C..."

./scripts/deploy.sh
# All contract IDs are written to .env.local automatically
```

`deploy.sh` deploys contracts in dependency order, calls `initialize` on each with the correct cross-contract addresses, and wires the lending pool address into the stablecoin minter after both are deployed.

---

## CLI Interactions

```bash
export USER_SECRET_KEY="S..."    # account to interact with
source .env.local
./scripts/interact.sh
# Executes: deposit 100 XLM → borrow 50 velaUSD → check health factor → repay 25 velaUSD
```

---

## Frontend (dApp)

A Next.js 14 dApp with Freighter / xBull wallet connect, a live health factor display, and deposit / borrow / repay forms.

```bash
cd frontend
npm install
cp ../.env.local .env.local   # populated by deploy.sh
npm run dev
# Open http://localhost:3000
```

**Stack:** Next.js 14 · `@stellar/stellar-sdk` · `@creit-tech/stellar-wallets-kit`

The frontend communicates with contracts entirely through the Soroban RPC — no backend server. `lib/contracts.ts` handles transaction building, simulation, assembly, and submission. `lib/wallet.ts` wraps `StellarWalletsKit` for wallet-agnostic signing.

---

## Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md) for the Drips Wave sprint workflow, PR standards, and point tiers. Ready-to-claim issues are in [`.github/issues/`](./.github/issues/) and will be published to the GitHub Issues tab.

**Implementation status:**

| Contract | Status | Points available |
|---|---|---|
| `interest_rate_model` | ✅ Complete | — |
| `price_oracle` | ✅ Complete | — |
| `stablecoin_minter` | ✅ Complete | — |
| `lending_pool` | 🔲 Open | 200 pts |
| `liquidation_engine` | 🔲 Open | 200 pts |

---

## License

Apache-2.0
