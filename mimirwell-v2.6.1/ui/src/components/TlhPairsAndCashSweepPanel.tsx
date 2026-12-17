import React, { useEffect, useState } from 'react';
import { api, fmtUsd } from '../api';

interface TlhReplacementPair {
  sold_ticker: string;
  replacement_tickers: string[];
  asset_class: string;
  wash_sale_safe_rationale: string;
}

interface CashSweepRecommendation {
  account_name: string;
  idle_cash: string;
  reserve_floor: string;
  sweepable_excess: string;
  target_ticker: string;
}

const QUICK_TICKERS = ['VTI', 'ITOT', 'SCHB', 'VXUS', 'IXUS', 'VOO', 'SPY', 'QQQ', 'BND', 'AGG'];

export function TlhPairsAndCashSweepPanel() {
  const [soldTicker, setSoldTicker] = useState('VTI');
  const [pair, setPair] = useState<TlhReplacementPair | null>(null);
  const [pairMiss, setPairMiss] = useState(false);

  const [reserveFloor, setReserveFloor] = useState('15000');
  const [targetTicker, setTargetTicker] = useState('SGOV');
  const [cashAccounts, setCashAccounts] = useState<Array<[string, string]>>([]);
  const [sweeps, setSweeps] = useState<CashSweepRecommendation[]>([]);

  const lookupPair = async (ticker: string) => {
    const clean = ticker.trim().toUpperCase();
    setSoldTicker(clean);
    if (!clean) {
      setPair(null);
      setPairMiss(false);
      return;
    }
    try {
      const res = await api.getTlhReplacementPairs(clean);
      setPair(res ?? null);
      setPairMiss(!res);
    } catch {
      setPair(null);
      setPairMiss(true);
    }
  };

  const runCashSweep = async (accts = cashAccounts, floor = reserveFloor, target = targetTicker) => {
    try {
      const res = await api.evaluateCashSweepRules(accts, floor || '0', target.trim().toUpperCase() || 'SGOV');
      setSweeps(res ?? []);
    } catch {
      setSweeps([]);
    }
  };

  useEffect(() => {
    lookupPair('VTI');
    api
      .getAccountTree()
      .then((nodes) => {
        const cashList: Array<[string, string]> = nodes
          .filter((n) => !n.has_children && n.account.account_type === 'Asset' && n.account.is_liquid)
          .filter((n) => Number(n.direct_balance) > 0)
          .map((n) => [n.account.name, String(n.direct_balance)]);
        setCashAccounts(cashList);
        runCashSweep(cashList, reserveFloor, targetTicker);
      })
      .catch(() => {});
  }, []);

  return (
    <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(340px, 1fr))', gap: 14, marginTop: 14 }}>
      {/* TLH Replacement Pair Map */}
      <div className="card">
        <h2 style={{ marginTop: 0 }}>IRS-Safe TLH Replacement Pair Map</h2>
        <div style={{ fontSize: 12, color: 'var(--muted)', marginBottom: 10 }}>
          Avoid 30-day wash sales by swapping harvested ETFs into substantially different index-tracked equivalents.
        </div>

        <div className="row" style={{ gap: 6, marginBottom: 8 }}>
          <input
            type="text"
            value={soldTicker}
            onChange={(e) => setSoldTicker(e.target.value.toUpperCase())}
            placeholder="Ticker (e.g. VTI)"
            style={{ width: 110 }}
          />
          <button className="btn btn-primary" onClick={() => lookupPair(soldTicker)}>
            Lookup Pair
          </button>
        </div>

        <div className="row" style={{ gap: 4, flexWrap: 'wrap', marginBottom: 10 }}>
          {QUICK_TICKERS.map((t) => (
            <button
              key={t}
              className={`btn btn-sm ${soldTicker === t ? 'btn-primary' : ''}`}
              onClick={() => lookupPair(t)}
            >
              {t}
            </button>
          ))}
        </div>

        {pair ? (
          <div className="surface-tint" style={{ padding: 10, borderRadius: 6 }}>
            <div className="row" style={{ justifyContent: 'space-between', marginBottom: 6 }}>
              <strong>Sell {pair.sold_ticker} → Buy: {pair.replacement_tickers.join(' / ')}</strong>
              <span className="pill">{pair.asset_class}</span>
            </div>
            <div style={{ fontSize: 12, color: 'var(--muted)' }}>{pair.wash_sale_safe_rationale}</div>
          </div>
        ) : pairMiss ? (
          <div style={{ fontSize: 12, color: 'var(--muted)' }}>
            No pre-mapped TLH replacement pair for <strong>{soldTicker}</strong>.
          </div>
        ) : null}
      </div>

      {/* Checking-Buffer Cash Sweep Rules */}
      <div className="card">
        <h2 style={{ marginTop: 0 }}>Checking-Buffer Cash Sweep Rules</h2>
        <div style={{ fontSize: 12, color: 'var(--muted)', marginBottom: 10 }}>
          Identify idle cash above your reserve floor across Asset/Checking accounts to deploy into T-Bills or index ETFs.
        </div>

        <div className="row" style={{ gap: 8, marginBottom: 10, alignItems: 'flex-end', flexWrap: 'wrap' }}>
          <label style={{ fontSize: 12 }}>
            Reserve Floor ($)
            <input
              type="number"
              value={reserveFloor}
              onChange={(e) => setReserveFloor(e.target.value)}
              style={{ width: 110, display: 'block', marginTop: 2 }}
            />
          </label>
          <label style={{ fontSize: 12 }}>
            Target Ticker
            <input
              type="text"
              value={targetTicker}
              onChange={(e) => setTargetTicker(e.target.value.toUpperCase())}
              style={{ width: 90, display: 'block', marginTop: 2 }}
            />
          </label>
          <button className="btn btn-primary" onClick={() => runCashSweep()}>
            Evaluate Sweep
          </button>
        </div>

        {sweeps.length > 0 ? (
          <table>
            <thead>
              <tr>
                <th>Account</th>
                <th className="num">Idle Cash</th>
                <th className="num">Sweep Excess</th>
                <th>Target</th>
              </tr>
            </thead>
            <tbody>
              {sweeps.map((s, idx) => (
                <tr key={idx}>
                  <td><strong>{s.account_name}</strong></td>
                  <td className="num tabular">{fmtUsd(s.idle_cash)}</td>
                  <td className="num tabular pos">+{fmtUsd(s.sweepable_excess)}</td>
                  <td><span className="badge badge-buy">{s.target_ticker}</span></td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : (
          <div style={{ fontSize: 12, color: 'var(--muted)' }}>
            No cash accounts exceed the {fmtUsd(reserveFloor)} reserve floor.
          </div>
        )}
      </div>
    </div>
  );
}
