#!/usr/bin/env bash
set -euo pipefail

# Deploy and wire all 4 stellar-rec contracts on Stellar (testnet, mainnet, or local).
# Usage:
#   NETWORK=testnet SOURCE=rec-admin USDC_ID=<SAC_ID> FEE_VAULT=<ADDR> ./scripts/deploy.sh

NETWORK="${NETWORK:-testnet}"
SOURCE="${SOURCE:-rec-admin}"
USDC_ID="${USDC_ID:?USDC_ID (SEP-41 / SAC token contract ID) is required}"
FEE_VAULT="${FEE_VAULT:-$(stellar keys address "$SOURCE")}"
ADMIN_PK="${ADMIN_PK:-$(stellar keys address "$SOURCE")}"

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WASM_DIR="$ROOT_DIR/target/wasm32-unknown-unknown/release"

"$ROOT_DIR/scripts/build.sh"

deploy_contract() {
  local name="$1"
  local wasm="$WASM_DIR/${name}.wasm"
  stellar contract deploy \
    --wasm "$wasm" \
    --network "$NETWORK" \
    --source "$SOURCE" \
    -- \
    --admin "$ADMIN_PK"
}

echo "Deploying contracts to $NETWORK as $ADMIN_PK..."
REC_TOKEN_ID=$(deploy_contract rec_token)
ORACLE_ID=$(deploy_contract oracle_handler)
MARKETPLACE_ID=$(deploy_contract marketplace)
RETIREMENT_ID=$(deploy_contract retirement)

echo "Wiring cross-contract references..."
stellar contract invoke --id "$REC_TOKEN_ID" --network "$NETWORK" --source "$SOURCE" -- authorize_minter --minter "$ORACLE_ID"
stellar contract invoke --id "$REC_TOKEN_ID" --network "$NETWORK" --source "$SOURCE" -- authorize_burner --burner "$RETIREMENT_ID"

stellar contract invoke --id "$ORACLE_ID" --network "$NETWORK" --source "$SOURCE" -- set_rec_token --addr "$REC_TOKEN_ID"
stellar contract invoke --id "$ORACLE_ID" --network "$NETWORK" --source "$SOURCE" -- set_usdc_token --addr "$USDC_ID"

stellar contract invoke --id "$MARKETPLACE_ID" --network "$NETWORK" --source "$SOURCE" -- set_rec_token --id "$REC_TOKEN_ID"
stellar contract invoke --id "$MARKETPLACE_ID" --network "$NETWORK" --source "$SOURCE" -- set_usdc_token --id "$USDC_ID"
stellar contract invoke --id "$MARKETPLACE_ID" --network "$NETWORK" --source "$SOURCE" -- set_fee_vault --addr "$FEE_VAULT"
stellar contract invoke --id "$MARKETPLACE_ID" --network "$NETWORK" --source "$SOURCE" -- set_oracle_handler --addr "$ORACLE_ID"

stellar contract invoke --id "$RETIREMENT_ID" --network "$NETWORK" --source "$SOURCE" -- set_rec_token --id "$REC_TOKEN_ID"
stellar contract invoke --id "$RETIREMENT_ID" --network "$NETWORK" --source "$SOURCE" -- set_usdc_token --id "$USDC_ID"
stellar contract invoke --id "$RETIREMENT_ID" --network "$NETWORK" --source "$SOURCE" -- set_fee_vault --addr "$FEE_VAULT"

cat <<EOF

Deployment complete ($NETWORK):
  REC_TOKEN_ID=$REC_TOKEN_ID
  ORACLE_ID=$ORACLE_ID
  MARKETPLACE_ID=$MARKETPLACE_ID
  RETIREMENT_ID=$RETIREMENT_ID
EOF
