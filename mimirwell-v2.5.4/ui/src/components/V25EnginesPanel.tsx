import { useState } from 'react';
import { api } from '../api';

export function SpecIdAnd1099bPanel() {
  const [ticker, setTicker] = useState('VTI');
  const [shares, setShares] = useState('50');
  const [price, setPrice] = useState('280');
  const [recs, setRecs] = useState<any[]>([]);
  const [acctId, setAcctId] = useState('');
  const [csvText, setCsvText] = useState('');
  const [status, setStatus] = useState('');

  const runSpecId = async () => {
    try {
      const res = await api.optimizeTaxLotsSpecId(ticker, shares, price);
      setRecs(res);
      setStatus(`Ranked ${res.length} candidate lots for ${ticker.toUpperCase()}.`);
    } catch (e: any) {
      setStatus(`Error: ${e}`);
    }
  };

  const runImport = async () => {
    if (!acctId.trim() || !csvText.trim()) {
      setStatus('Provide both Account ID and 1099-B CSV text.');
      return;
    }
    try {
      const [openCount, dispCount] = await api.importBrokerage1099bLotsCsv(acctId.trim(), csvText);
      setStatus(`Imported ${openCount} open lots and ${dispCount} disposals.`);
    } catch (e: any) {
      setStatus(`Import error: ${e}`);
    }
  };

  return (
    <div className="card">
      <h2>Tax-Lot SpecID Optimizer & 1099-B Lot Importer</h2>
      <div className="row" style={{ gap: 8, flexWrap: 'wrap', marginBottom: 10 }}>
        <input value={ticker} onChange={(e) => setTicker(e.target.value)} placeholder="Ticker" style={{ width: 90 }} />
        <input value={shares} onChange={(e) => setShares(e.target.value)} placeholder="Shares to sell" style={{ width: 110 }} />
        <input value={price} onChange={(e) => setPrice(e.target.value)} placeholder="Current price" style={{ width: 110 }} />
        <button className="btn btn-primary" onClick={() => void runSpecId()}>Rank SpecID Lots</button>
      </div>
      {recs.length > 0 && (
        <div style={{ overflowX: 'auto', marginBottom: 12 }}>
          <table className="table">
            <thead>
              <tr>
                <th>Lot ID</th>
                <th>Acquired</th>
                <th>Shares</th>
                <th>Term</th>
                <th>Est. Gain/Loss</th>
                <th>Wash Risk</th>
              </tr>
            </thead>
            <tbody>
              {recs.map((r, i) => (
                <tr key={i}>
                  <td>{r.lot_id}</td>
                  <td>{r.acquired_date}</td>
                  <td className="tabular">{r.shares_to_sell}</td>
                  <td>{r.term}</td>
                  <td className="tabular">{r.estimated_gain_loss}</td>
                  <td>{r.wash_sale_risk ? 'Yes' : 'No'}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
      <div style={{ borderTop: '1px solid var(--border)', paddingTop: 10 }}>
        <div style={{ fontSize: 12, fontWeight: 600, marginBottom: 6 }}>Import Fidelity / Schwab 1099-B Cost-Basis CSV</div>
        <div className="row" style={{ gap: 8, marginBottom: 6 }}>
          <input value={acctId} onChange={(e) => setAcctId(e.target.value)} placeholder="Target Account ID" style={{ width: 200 }} />
          <button className="btn" onClick={() => void runImport()}>Import 1099-B CSV</button>
        </div>
        <textarea
          rows={3}
          value={csvText}
          onChange={(e) => setCsvText(e.target.value)}
          placeholder="Paste 1099-B / cost-basis CSV rows here..."
          style={{ width: '100%' }}
        />
      </div>
      {status && <div style={{ fontSize: 12, color: 'var(--muted)', marginTop: 6 }}>{status}</div>}
    </div>
  );
}

export function RebalanceBasketPanel() {
  const [legs, setLegs] = useState<any[]>([]);
  const [status, setStatus] = useState('');

  const generate = async () => {
    try {
      const res = await api.generateRebalanceBasket();
      setLegs(res);
      setStatus(`Generated ${res.length} rebalance order legs.`);
    } catch (e: any) {
      setStatus(`Error: ${e}`);
    }
  };

  return (
    <div className="card">
      <div className="row" style={{ justifyContent: 'space-between', marginBottom: 8 }}>
        <h2 style={{ margin: 0 }}>Multi-Leg Rebalance Basket</h2>
        <button className="btn btn-primary" onClick={() => void generate()}>Generate Rebalance Basket</button>
      </div>
      {legs.length > 0 && (
        <table className="table">
          <thead>
            <tr>
              <th>Action</th>
              <th>Ticker / Class</th>
              <th>Amount</th>
              <th>Bucket</th>
              <th>Wash Check</th>
            </tr>
          </thead>
          <tbody>
            {legs.map((l, i) => (
              <tr key={i}>
                <td>{l.action}</td>
                <td>{l.ticker || l.asset_class}</td>
                <td className="tabular">{l.amount}</td>
                <td>{l.tax_bucket}</td>
                <td>{l.wash_sale_warning || 'Clean'}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {status && <div style={{ fontSize: 12, color: 'var(--muted)', marginTop: 6 }}>{status}</div>}
    </div>
  );
}

export function RothLadderOptimizerPanel() {
  const [filing, setFiling] = useState('mfj');
  const [magi, setMagi] = useState('140000');
  const [cap, setCap] = useState('206700');
  const [ira, setIra] = useState('350000');
  const [years, setYears] = useState('5');
  const [plan, setPlan] = useState<any[]>([]);

  const run = async () => {
    const res = await api.optimizeMultiYearRothLadder(
      filing,
      Number(magi) || 0,
      Number(cap) || 0,
      Number(ira) || 0,
      Number(years) || 5,
    );
    setPlan(res);
  };

  return (
    <div className="card">
      <div className="row" style={{ justifyContent: 'space-between', marginBottom: 8 }}>
        <h2 style={{ margin: 0 }}>Multi-Year Roth Conversion Ladder (IRMAA-Aware)</h2>
        <button className="btn btn-primary" onClick={() => void run()}>Project Ladder</button>
      </div>
      <div className="row" style={{ gap: 8, flexWrap: 'wrap', marginBottom: 10 }}>
        <select value={filing} onChange={(e) => setFiling(e.target.value)}>
          <option value="mfj">MFJ</option>
          <option value="single">Single</option>
        </select>
        <input value={magi} onChange={(e) => setMagi(e.target.value)} placeholder="Base MAGI" style={{ width: 110 }} />
        <input value={cap} onChange={(e) => setCap(e.target.value)} placeholder="Bracket Cap" style={{ width: 110 }} />
        <input value={ira} onChange={(e) => setIra(e.target.value)} placeholder="Trad IRA Bal" style={{ width: 110 }} />
        <input value={years} onChange={(e) => setYears(e.target.value)} placeholder="Years" style={{ width: 70 }} />
      </div>
      {plan.length > 0 && (
        <table className="table">
          <thead>
            <tr>
              <th>Year</th>
              <th>Base MAGI</th>
              <th>Recommended Conv.</th>
              <th>Post-Conv. MAGI</th>
              <th>IRMAA Headroom</th>
            </tr>
          </thead>
          <tbody>
            {plan.map((p) => (
              <tr key={p.year_offset}>
                <td>Year {p.year_offset}</td>
                <td className="tabular">${Number(p.base_magi).toLocaleString()}</td>
                <td className="tabular">${Number(p.recommended_conversion).toLocaleString()}</td>
                <td className="tabular">${Number(p.post_conversion_magi).toLocaleString()}</td>
                <td className="tabular">${Number(p.irmaa_cliff_headroom).toLocaleString()}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}

export function DebtVsInvestPanel() {
  const [name, setName] = useState('Mortgage');
  const [apr, setApr] = useState('6.25');
  const [deductible, setDeductible] = useState(true);
  const [taxRate, setTaxRate] = useState('24');
  const [expReturn, setExpReturn] = useState('8.0');
  const [drag, setDrag] = useState('15');
  const [result, setResult] = useState<any | null>(null);

  const run = async () => {
    const res = await api.compareDebtVsInvest(
      name,
      Number(apr) || 0,
      deductible,
      Number(taxRate) || 0,
      Number(expReturn) || 0,
      Number(drag) || 0,
    );
    setResult(res);
  };

  return (
    <div className="card">
      <div className="row" style={{ justifyContent: 'space-between', marginBottom: 8 }}>
        <h2 style={{ margin: 0 }}>Debt-vs-Invest Marginal Return Allocator</h2>
        <button className="btn btn-primary" onClick={() => void run()}>Compare</button>
      </div>
      <div className="row" style={{ gap: 8, flexWrap: 'wrap', marginBottom: 8 }}>
        <input value={name} onChange={(e) => setName(e.target.value)} placeholder="Debt Name" style={{ width: 120 }} />
        <input value={apr} onChange={(e) => setApr(e.target.value)} placeholder="APR %" style={{ width: 80 }} />
        <label style={{ fontSize: 12, display: 'flex', alignItems: 'center', gap: 4 }}>
          <input type="checkbox" checked={deductible} onChange={(e) => setDeductible(e.target.checked)} />
          Deductible Mortgage
        </label>
        <input value={taxRate} onChange={(e) => setTaxRate(e.target.value)} placeholder="Marginal Tax %" style={{ width: 100 }} />
        <input value={expReturn} onChange={(e) => setExpReturn(e.target.value)} placeholder="Exp Return %" style={{ width: 100 }} />
        <input value={drag} onChange={(e) => setDrag(e.target.value)} placeholder="Cap Gains Drag %" style={{ width: 110 }} />
      </div>
      {result && (
        <div style={{ fontSize: 12.5, padding: 8, borderRadius: 6, background: 'var(--surface-2)' }}>
          <b>{result.recommendation}</b> — Effective Debt APR: {result.effective_debt_apr_pct.toFixed(2)}% vs After-Tax Invest Return: {result.after_tax_invest_return_pct.toFixed(2)}% (Spread: {result.annual_spread_pct.toFixed(2)}%)
        </div>
      )}
    </div>
  );
}

export function SubscriptionPriceHikePanel() {
  const [hikes, setHikes] = useState<[string, string, string][]>([]);
  const [checked, setChecked] = useState(false);
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);

  const scan = async () => {
    setBusy(true);
    setErr(null);
    try {
      const res = await api.detectSubscriptionPriceHikes();
      setHikes(res);
      setChecked(true);
    } catch (e) {
      setErr(String(e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="card">
      <div className="row" style={{ justifyContent: 'space-between', marginBottom: 8 }}>
        <div>
          <h2 style={{ margin: 0 }}>Subscription Creep &amp; Price-Hike Detector</h2>
          <div style={{ fontSize: 12, color: 'var(--muted)' }}>
            Compares active recurring bills and detected subscriptions against latest ledger charges (&gt;5% increase).
          </div>
        </div>
        <button className="btn btn-primary" disabled={busy} onClick={() => void scan()}>
          {busy ? 'Scanning...' : 'Scan Recurring Bills'}
        </button>
      </div>
      {err && <div style={{ fontSize: 12, color: 'var(--rose)', marginBottom: 8 }}>Scan failed: {err}</div>}
      {checked && !err && hikes.length === 0 && (
        <div style={{ fontSize: 12, color: 'var(--muted)' }}>No silent subscription price increases detected (&gt;5% threshold).</div>
      )}
      {hikes.length > 0 && (
        <table className="table">
          <thead>
            <tr>
              <th>Payee</th>
              <th className="num">Previous / Expected</th>
              <th className="num">Current</th>
              <th className="num">Increase</th>
            </tr>
          </thead>
          <tbody>
            {hikes.map(([payee, prev, cur], i) => {
              const p = Number(prev) || 0;
              const c = Number(cur) || 0;
              const pct = p > 0 ? (((c - p) / p) * 100).toFixed(1) : '—';
              return (
                <tr key={i}>
                  <td><strong>{payee}</strong></td>
                  <td className="num tabular">${prev}</td>
                  <td className="num tabular neg">${cur}</td>
                  <td className="num tabular neg">+{pct}%</td>
                </tr>
              );
            })}
          </tbody>
        </table>
      )}
    </div>
  );
}
