"use client";

import { useState, useCallback, useEffect } from "react";
import { openWalletModal, signTransaction } from "@/lib/wallet";
import {
  buildDeposit,
  buildBorrow,
  buildRepay,
  getHealthFactor,
  submitTx,
} from "@/lib/contracts";

// XLM native SAC on testnet
const XLM_SAC = "CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC";
const STROOPS = 10_000_000n; // 1 XLM = 10_000_000 stroops (7 decimals)

type Status = { type: "ok" | "err" | "pending"; msg: string } | null;

function useAction(address: string | null) {
  const [status, setStatus] = useState<Status>(null);

  const run = useCallback(
    async (buildFn: () => Promise<string>) => {
      if (!address) return;
      setStatus({ type: "pending", msg: "Awaiting wallet signature…" });
      try {
        const xdr = await buildFn();
        const signed = await signTransaction(xdr, address);
        setStatus({ type: "pending", msg: "Submitting transaction…" });
        await submitTx(signed);
        setStatus({ type: "ok", msg: "Transaction confirmed ✓" });
      } catch (e: unknown) {
        setStatus({ type: "err", msg: e instanceof Error ? e.message : String(e) });
      }
    },
    [address]
  );

  return { status, run };
}

function StatusBadge({ status }: { status: Status }) {
  if (!status) return null;
  return <p className={`status ${status.type}`}>{status.msg}</p>;
}

function HealthDisplay({ value }: { value: number | null }) {
  if (value === null) return <span className="health">—</span>;
  const hf = value / 1e7;
  const cls = hf >= 1.5 ? "safe" : hf >= 1.0 ? "warn" : "danger";
  return <span className={`health ${cls}`}>{hf === Number.MAX_SAFE_INTEGER ? "∞" : hf.toFixed(4)}</span>;
}

export default function Dashboard() {
  const [address, setAddress] = useState<string | null>(null);
  const [healthFactor, setHealthFactor] = useState<number | null>(null);
  const [depositAmt, setDepositAmt] = useState("");
  const [borrowAmt, setBorrowAmt] = useState("");
  const [repayAmt, setRepayAmt] = useState("");

  const deposit = useAction(address);
  const borrow = useAction(address);
  const repay = useAction(address);

  const refreshHealth = useCallback(async () => {
    if (!address) return;
    try {
      const hf = await getHealthFactor(address);
      setHealthFactor(hf);
    } catch {
      // position may not exist yet
    }
  }, [address]);

  useEffect(() => {
    refreshHealth();
  }, [refreshHealth, deposit.status, borrow.status, repay.status]);

  const handleDeposit = () =>
    deposit.run(() =>
      buildDeposit(address!, XLM_SAC, BigInt(Math.round(parseFloat(depositAmt) * 1e7)))
    );

  const handleBorrow = () =>
    borrow.run(() =>
      buildBorrow(address!, BigInt(Math.round(parseFloat(borrowAmt) * 1e7)))
    );

  const handleRepay = () =>
    repay.run(() =>
      buildRepay(address!, BigInt(Math.round(parseFloat(repayAmt) * 1e7)))
    );

  return (
    <>
      {/* Connect bar */}
      <div className="connect-bar">
        {address ? (
          <>
            <span className="address">{address}</span>
            <button className="btn-secondary" onClick={() => setAddress(null)}>
              Disconnect
            </button>
          </>
        ) : (
          <button className="btn-primary" onClick={() => openWalletModal(setAddress)}>
            Connect Wallet
          </button>
        )}
      </div>

      {/* Health factor */}
      <div className="card">
        <h2>Position Health</h2>
        <HealthDisplay value={healthFactor} />
        <p className="stat-label">Health Factor (≥ 1.5 safe · &lt; 1.0 liquidatable)</p>
      </div>

      <div className="grid-2">
        {/* Deposit */}
        <div className="card">
          <h2>Deposit XLM</h2>
          <form onSubmit={(e) => { e.preventDefault(); handleDeposit(); }}>
            <label>Amount (XLM)</label>
            <input
              type="number"
              min="0"
              step="0.1"
              placeholder="100"
              value={depositAmt}
              onChange={(e) => setDepositAmt(e.target.value)}
              disabled={!address}
            />
            <button className="btn-primary" type="submit" disabled={!address || !depositAmt}>
              Deposit
            </button>
          </form>
          <StatusBadge status={deposit.status} />
        </div>

        {/* Borrow */}
        <div className="card">
          <h2>Borrow velaUSD</h2>
          <form onSubmit={(e) => { e.preventDefault(); handleBorrow(); }}>
            <label>Amount (velaUSD)</label>
            <input
              type="number"
              min="0"
              step="0.01"
              placeholder="50"
              value={borrowAmt}
              onChange={(e) => setBorrowAmt(e.target.value)}
              disabled={!address}
            />
            <button className="btn-primary" type="submit" disabled={!address || !borrowAmt}>
              Borrow
            </button>
          </form>
          <StatusBadge status={borrow.status} />
        </div>

        {/* Repay */}
        <div className="card">
          <h2>Repay velaUSD</h2>
          <form onSubmit={(e) => { e.preventDefault(); handleRepay(); }}>
            <label>Amount (velaUSD)</label>
            <input
              type="number"
              min="0"
              step="0.01"
              placeholder="25"
              value={repayAmt}
              onChange={(e) => setRepayAmt(e.target.value)}
              disabled={!address}
            />
            <button className="btn-danger" type="submit" disabled={!address || !repayAmt}>
              Repay
            </button>
          </form>
          <StatusBadge status={repay.status} />
        </div>
      </div>
    </>
  );
}
