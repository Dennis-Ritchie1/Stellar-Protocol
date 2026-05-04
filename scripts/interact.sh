#!/usr/bin/env bash
# scripts/interact.sh
# Example CLI interactions with deployed Vela Protocol contracts.
# Usage: source .env.local && ./scripts/interact.sh
#
# Requires: soroban-cli, .env.local populated by deploy.sh

set -euo pipefail

# Load contract IDs from .env.local if not already in environment
if [[ -f .env.local ]]; then
  # shellcheck disable=SC1091
  set -o allexport; source .env.local; set +o allexport
fi

: "${NEXT_PUBLIC_LENDING_POOL_ID:?'Run deploy.sh first'}"
: "${NEXT_PUBLIC_ORACLE_ID:?'Run deploy.sh first'}"
: "${USER_SECRET_KEY:?'Set USER_SECRET_KEY env var'}"

NETWORK="testnet"
RPC_URL="${NEXT_PUBLIC_RPC_URL}"
PASSPHRASE="${NEXT_PUBLIC_NETWORK_PASSPHRASE}"
POOL="${NEXT_PUBLIC_LENDING_POOL_ID}"
ORACLE="${NEXT_PUBLIC_ORACLE_ID}"
LIQUIDATION="${NEXT_PUBLIC_LIQUIDATION_ID}"

USER=$(soroban keys address "$USER_SECRET_KEY" 2>/dev/null || echo "$USER_SECRET_KEY")

invoke() {
  local contract="$1"; shift
  soroban contract invoke \
    --id "$contract" \
    --source "$USER_SECRET_KEY" \
    --network "$NETWORK" \
    --rpc-url "$RPC_URL" \
    --network-passphrase "$PASSPHRASE" \
    -- "$@"
}

# ── 1. Deposit 100 XLM as collateral ────────────────────────────────────────
echo "==> Depositing 100 XLM..."
XLM_SAC="CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC"  # testnet native SAC
invoke "$POOL" deposit \
  --asset "$XLM_SAC" \
  --amount 1000000000   # 100 XLM in stroops (7 decimals)

# ── 2. Borrow 50 velaUSD ─────────────────────────────────────────────────────
echo "==> Borrowing 50 velaUSD..."
invoke "$POOL" borrow \
  --amount_usd 500000000   # 50 velaUSD (7 decimals)

# ── 3. Check health factor ───────────────────────────────────────────────────
echo "==> Health factor for $USER:"
invoke "$POOL" get_health_factor --account "$USER"

# ── 4. Get XLM price from oracle ─────────────────────────────────────────────
echo "==> XLM price (7-decimal USD):"
invoke "$ORACLE" get_price --asset "$XLM_SAC"

# ── 5. Repay 25 velaUSD ──────────────────────────────────────────────────────
echo "==> Repaying 25 velaUSD..."
invoke "$POOL" repay \
  --amount_usd 250000000   # 25 velaUSD (7 decimals)

# ── 6. Health factor after repay ─────────────────────────────────────────────
echo "==> Health factor after repay:"
invoke "$POOL" get_health_factor --account "$USER"

echo ""
echo "✅ Interaction complete."
