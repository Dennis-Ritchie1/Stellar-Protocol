import { Contract, SorobanRpc, TransactionBuilder, Networks, BASE_FEE, xdr } from "@stellar/stellar-sdk";

const RPC_URL = process.env.NEXT_PUBLIC_RPC_URL!;
const PASSPHRASE = process.env.NEXT_PUBLIC_NETWORK_PASSPHRASE!;

export const CONTRACT_IDS = {
  lendingPool: process.env.NEXT_PUBLIC_LENDING_POOL_ID!,
  minter: process.env.NEXT_PUBLIC_MINTER_ID!,
  oracle: process.env.NEXT_PUBLIC_ORACLE_ID!,
  liquidation: process.env.NEXT_PUBLIC_LIQUIDATION_ID!,
  velaUsdSac: process.env.NEXT_PUBLIC_VELAUSD_SAC!,
} as const;

export const rpc = new SorobanRpc.Server(RPC_URL);

/** Build a Soroban contract-invoke transaction, simulate, and return the assembled tx XDR. */
export async function buildTx(
  sourceAddress: string,
  contractId: string,
  method: string,
  args: xdr.ScVal[]
): Promise<string> {
  const account = await rpc.getAccount(sourceAddress);
  const contract = new Contract(contractId);

  const tx = new TransactionBuilder(account, {
    fee: BASE_FEE,
    networkPassphrase: PASSPHRASE,
  })
    .addOperation(contract.call(method, ...args))
    .setTimeout(30)
    .build();

  const simResult = await rpc.simulateTransaction(tx);
  if (SorobanRpc.Api.isSimulationError(simResult)) {
    throw new Error(`Simulation failed: ${simResult.error}`);
  }

  return SorobanRpc.assembleTransaction(tx, simResult).build().toXDR();
}

/** Submit a signed transaction XDR and wait for confirmation. */
export async function submitTx(signedXdr: string): Promise<SorobanRpc.Api.GetSuccessfulTransactionResponse> {
  const tx = TransactionBuilder.fromXDR(signedXdr, PASSPHRASE);
  const sendResult = await rpc.sendTransaction(tx);
  if (sendResult.status === "ERROR") throw new Error(sendResult.errorResult?.toXDR());

  // Poll until confirmed
  let response = await rpc.getTransaction(sendResult.hash);
  while (response.status === SorobanRpc.Api.GetTransactionStatus.NOT_FOUND) {
    await new Promise((r) => setTimeout(r, 1500));
    response = await rpc.getTransaction(sendResult.hash);
  }
  if (response.status !== SorobanRpc.Api.GetTransactionStatus.SUCCESS) {
    throw new Error(`Transaction failed: ${response.status}`);
  }
  return response as SorobanRpc.Api.GetSuccessfulTransactionResponse;
}

// ── Typed helpers ────────────────────────────────────────────────────────────

import { nativeToScVal, scValToNative } from "@stellar/stellar-sdk";

/** Deposit `amount` stroops of `assetId` as collateral. Returns signed tx XDR. */
export async function buildDeposit(source: string, assetId: string, amount: bigint): Promise<string> {
  return buildTx(source, CONTRACT_IDS.lendingPool, "deposit", [
    nativeToScVal(assetId, { type: "address" }),
    nativeToScVal(amount, { type: "i128" }),
  ]);
}

/** Borrow `amountUsd` velaUSD (7-decimal). Returns signed tx XDR. */
export async function buildBorrow(source: string, amountUsd: bigint): Promise<string> {
  return buildTx(source, CONTRACT_IDS.lendingPool, "borrow", [
    nativeToScVal(amountUsd, { type: "i128" }),
  ]);
}

/** Repay `amountUsd` velaUSD (7-decimal). Returns signed tx XDR. */
export async function buildRepay(source: string, amountUsd: bigint): Promise<string> {
  return buildTx(source, CONTRACT_IDS.lendingPool, "repay", [
    nativeToScVal(amountUsd, { type: "i128" }),
  ]);
}

/** Read health factor for `account`. Returns number (1e7 = 1.0). */
export async function getHealthFactor(account: string): Promise<number> {
  const result = await rpc.simulateTransaction(
    await buildTx(account, CONTRACT_IDS.lendingPool, "get_health_factor", [
      nativeToScVal(account, { type: "address" }),
    ]).then((xdrStr) => TransactionBuilder.fromXDR(xdrStr, PASSPHRASE))
  );
  if (SorobanRpc.Api.isSimulationError(result)) throw new Error(result.error);
  const val = (result as SorobanRpc.Api.SimulateTransactionSuccessResponse).result?.retval;
  return val ? Number(scValToNative(val)) : 0;
}
