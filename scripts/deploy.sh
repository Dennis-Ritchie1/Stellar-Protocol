#!/usr/bin/env bash
# scripts/deploy.sh
# Deploy all Vela Protocol contracts to Stellar testnet in dependency order.
# Usage: ./scripts/deploy.sh [ADMIN_SECRET_KEY]
#
# Prerequisites:
#   - soroban-cli installed (cargo install --locked soroban-cli)
#   - Rust + wasm32-unknown-unknown target
#   - ADMIN_SECRET_KEY env var or passed as $1

set -euo pipefail

NETWORK="testnet"
RPC_URL="https://soroban-testnet.stellar.org"
NETWORK_PASSPHRASE="Test SDF Network ; September 2015"
ADMIN_SECRET="${1:-${ADMIN_SECRET_KEY:?'Set ADMIN_SECRET_KEY env var or pass as $1'}}"

# Derive admin address from secret key
ADMIN=$(soroban keys address "$ADMIN_SECRET" 2>/dev/null || \
  soroban keys generate --network "$NETWORK" admin --overwrite && \
  soroban keys address admin)

echo "==> Admin: $ADMIN"
echo "==> Network: $NETWORK"

# ── Build all contracts ──────────────────────────────────────────────────────
echo "==> Building workspace..."
soroban contract build --workspace

WASM_DIR="target/wasm32-unknown-unknown/release"

# ── Helper: deploy one contract ──────────────────────────────────────────────
deploy() {
  local name="$1"
  local wasm="$WASM_DIR/${name//-/_}.wasm"
  echo "--> Deploying $name..."
  soroban contract deploy \
    --wasm "$wasm" \
    --source "$ADMIN_SECRET" \
    --network "$NETWORK" \
    --rpc-url "$RPC_URL" \
    --network-passphrase "$NETWORK_PASSPHRASE"
}

# ── Helper: invoke an initializer ────────────────────────────────────────────
invoke() {
  local contract_id="$1"; shift
  soroban contract invoke \
    --id "$contract_id" \
    --source "$ADMIN_SECRET" \
    --network "$NETWORK" \
    --rpc-url "$RPC_URL" \
    --network-passphrase "$NETWORK_PASSPHRASE" \
    -- "$@"
}

# ── 1. Interest Rate Model (stateless, no initializer needed) ────────────────
RATE_MODEL_ID=$(deploy "interest-rate-model")
echo "RATE_MODEL_ID=$RATE_MODEL_ID"

# ── 2. Price Oracle ──────────────────────────────────────────────────────────
# Replace REFLECTOR_CONTRACT_ID with the live Reflector address on testnet.
REFLECTOR_ID="${REFLECTOR_CONTRACT_ID:-CDOR6ZVQHZUBHKQNPGNFZGKPNL5YDQITXMANY6PBNQPNBMENDMJQ}"
ORACLE_ID=$(deploy "price-oracle")
invoke "$ORACLE_ID" initialize \
  --admin "$ADMIN" \
  --reflector "$REFLECTOR_ID" \
  --max_age_seconds 60
echo "ORACLE_ID=$ORACLE_ID"

# ── 3. Stablecoin Minter ─────────────────────────────────────────────────────
# VELAUSD_SAC must be a pre-issued Stellar asset contract address.
VELAUSD_SAC="${VELAUSD_SAC_ID:?'Set VELAUSD_SAC_ID env var (velaUSD Stellar Asset Contract)'}"
MINTER_ID=$(deploy "stablecoin-minter")
# lending_pool address not known yet; we'll call set_lending_pool after pool deploy.
invoke "$MINTER_ID" initialize \
  --admin "$ADMIN" \
  --lending_pool "$ADMIN" \
  --velausd_sac "$VELAUSD_SAC"
echo "MINTER_ID=$MINTER_ID"

# ── 4. Lending Pool ──────────────────────────────────────────────────────────
POOL_ID=$(deploy "lending-pool")
invoke "$POOL_ID" initialize \
  --admin "$ADMIN" \
  --oracle "$ORACLE_ID" \
  --minter "$MINTER_ID" \
  --rate_model "$RATE_MODEL_ID" \
  --min_cr 15000000 \
  --liquidation_bonus 500000
echo "POOL_ID=$POOL_ID"

# Wire lending pool into minter now that we have its address.
invoke "$MINTER_ID" set_lending_pool --new_pool "$POOL_ID"

# ── 5. Liquidation Engine ────────────────────────────────────────────────────
LIQUIDATION_ID=$(deploy "liquidation-engine")
invoke "$LIQUIDATION_ID" initialize \
  --admin "$ADMIN" \
  --lending_pool "$POOL_ID" \
  --oracle "$ORACLE_ID"
echo "LIQUIDATION_ID=$LIQUIDATION_ID"

# ── Write .env for frontend and interact.sh ──────────────────────────────────
cat > .env.local <<EOF
NEXT_PUBLIC_NETWORK=testnet
NEXT_PUBLIC_RPC_URL=$RPC_URL
NEXT_PUBLIC_NETWORK_PASSPHRASE=$NETWORK_PASSPHRASE
NEXT_PUBLIC_LENDING_POOL_ID=$POOL_ID
NEXT_PUBLIC_MINTER_ID=$MINTER_ID
NEXT_PUBLIC_ORACLE_ID=$ORACLE_ID
NEXT_PUBLIC_RATE_MODEL_ID=$RATE_MODEL_ID
NEXT_PUBLIC_LIQUIDATION_ID=$LIQUIDATION_ID
NEXT_PUBLIC_VELAUSD_SAC=$VELAUSD_SAC
EOF

echo ""
echo "✅ All contracts deployed. Contract IDs written to .env.local"
cat .env.local
