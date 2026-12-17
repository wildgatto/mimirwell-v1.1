import React, { useEffect, useState } from 'react';
import { api, fmtUsd, PortfolioXRayResult } from '../api';

interface UnderlyingOverlapRow {
  underlying_ticker: string;
  effective_exposure_value: string;
  effective_weight_pct: number;
  contributing_etfs: string[];
}

interface EtfFeeDragRow {
  ticker: string;
  market_value: string;
  expense_ratio_bps: number;
  annual_fee_dollars: string;
  twenty_year_drag_dollars: string;
}

interface EtfOverlapAndFeeReport {
  total_portfolio_value: string;
  weighted_avg_expense_ratio_bps: number;
  total_annual_fee_dollars: string;
  total_twenty_year_fee_drag: string;
  top_underlying_overlaps: UnderlyingOverlapRow[];
  fee_drag_breakdown: EtfFeeDragRow[];
}

export function PortfolioXRayPanel() {
  const [xray, setXray] = useState<PortfolioXRayResult | null>(null);
  const [etfReport, setEtfReport] = useState<EtfOverlapAndFeeReport | null>(null);
  const [error, setError] = useState<string | null>(null);

  const load = () => {
    api
      .getPortfolioXray()
      .then((d) => {
        setXray(d);
        setError(null);
        const inputs = (d.holdings ?? []).map((h) => ({
          ticker: h.symbol,
          market_value: String(h.market_value),
        }));
        if (inputs.length > 0) {
          api.analyzeEtfOverlapAndFees(inputs).then(setEtfReport).catch(() => setEtfReport(null));
        } else {
          setEtfReport(null);
        }
      })
      .catch((e) => setError(String(e)));
  };

  useEffect(() => {
    load();
  }, []);

  if (error) {
    return (
      <div className="card" style={{ marginTop: 16 }}>
        <div style={{ color: 'var(--red, #ef4444)', fontSize: 13 }}>X-Ray error: {error}</div>
      </div>
    );
  }
  if (!xray) return null;

  return (
    <div className="card" style={{ marginTop: 16 }}>
      <div className="row" style={{ justifyContent: 'space-between', marginBottom: 12 }}>
        <div>
          <h2 style={{ margin: 0 }}>Portfolio X-Ray Heatmap &amp; Tax-Smart Rebalance Cart</h2>
          <div style={{ fontSize: 12, color: 'var(--muted)' }}>
            Holdings sized by market value and colored by unrealized gain/loss; rebalance orders use your configured Allocation Targets.
          </div>
        </div>
        <button onClick={load} className="btn btn-sm">Refresh X-Ray</button>
      </div>

      <div style={{ display: 'flex', flexWrap: 'wrap', gap: 6, marginBottom: 14 }}>
        {xray.holdings.length === 0 ? (
          <div className="muted" style={{ fontSize: 12.5, padding: '6px 0' }}>
            No holdings mapped yet. Add positions or sync from your brokerage ledger, then click <b>Refresh X-Ray</b>.
          </div>
        ) : xray.holdings.slice(0, 18).map((h, i) => {
          const isPos = h.gain_pct >= 0;
          const basisPct = Math.max(8, Math.min(34, h.weight_pct * 2.2));
          return (
            <div
              key={`${h.symbol}-${i}`}
              className="surface-tint"
              style={{
                flex: `1 1 ${basisPct}%`,
                minWidth: 115,
                padding: 8,
                borderRadius: 6,
                borderLeft: `3px solid ${isPos ? 'var(--teal)' : 'var(--red, #ef4444)'}`,
              }}
            >
              <div className="row" style={{ justifyContent: 'space-between', fontWeight: 700, fontSize: 12.5 }}>
                <span>{h.symbol}</span>
                <span className={`tabular ${isPos ? 'pos' : 'neg'}`}>
                  {isPos ? '+' : ''}{h.gain_pct.toFixed(1)}%
                </span>
              </div>
              <div className="tabular" style={{ fontSize: 11.5, color: 'var(--muted)', marginTop: 2 }}>
                {fmtUsd(h.market_value)} · {h.weight_pct.toFixed(1)}%
              </div>
              <div style={{ fontSize: 10.5, color: 'var(--muted)' }}>{h.tax_bucket}</div>
            </div>
          );
        })}
      </div>

      {xray.rebalance_orders.length > 0 && (
        <div style={{ marginBottom: 14 }}>
          <div style={{ fontSize: 12.5, fontWeight: 600, marginBottom: 6 }}>
            Tax-Smart Rebalance Cart (Total Value: {fmtUsd(xray.total_value)})
          </div>
          <table>
            <thead>
              <tr>
                <th>Action</th>
                <th>Asset Class</th>
                <th>Target Bucket</th>
                <th className="num">Amount</th>
                <th>Rationale</th>
              </tr>
            </thead>
            <tbody>
              {xray.rebalance_orders.map((o, idx) => (
                <tr key={idx}>
                  <td>
                    <span className={`badge ${o.action === 'BUY' ? 'badge-buy' : 'badge-sell'}`}>
                      {o.action}
                    </span>
                  </td>
                  <td><strong>{o.asset_class}</strong></td>
                  <td>{o.tax_bucket}</td>
                  <td className="num tabular">{fmtUsd(o.amount)}</td>
                  <td style={{ fontSize: 11.5, color: 'var(--muted)' }}>{o.rationale}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {etfReport && (
        <div style={{ marginTop: 14, paddingTop: 12, borderTop: '1px solid var(--border)' }}>
          <div className="row" style={{ justifyContent: 'space-between', marginBottom: 8 }}>
            <strong style={{ fontSize: 13 }}>ETF Look-Through Overlap &amp; 20-Year Fee Drag Analyzer</strong>
            <div className="row" style={{ gap: 12, fontSize: 12 }}>
              <span>Weighted ER: <strong>{etfReport.weighted_avg_expense_ratio_bps.toFixed(1)} bps</strong></span>
              <span>Annual Fee: <strong>{fmtUsd(etfReport.total_annual_fee_dollars)}</strong></span>
              <span style={{ color: 'var(--danger)' }}>20-Yr Drag: <strong>{fmtUsd(etfReport.total_twenty_year_fee_drag)}</strong></span>
            </div>
          </div>

          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(280px, 1fr))', gap: 12 }}>
            {etfReport.top_underlying_overlaps.length > 0 && (
              <div>
                <div style={{ fontSize: 12, fontWeight: 600, marginBottom: 4 }}>Top Underlying Single-Stock Overlap</div>
                <table>
                  <thead>
                    <tr>
                      <th>Underlying</th>
                      <th className="num">Effective $</th>
                      <th className="num">Weight</th>
                      <th>Sources</th>
                    </tr>
                  </thead>
                  <tbody>
                    {etfReport.top_underlying_overlaps.slice(0, 8).map((u) => (
                      <tr key={u.underlying_ticker}>
                        <td><strong>{u.underlying_ticker}</strong></td>
                        <td className="num tabular">{fmtUsd(u.effective_exposure_value)}</td>
                        <td className="num tabular">{u.effective_weight_pct.toFixed(2)}%</td>
                        <td style={{ fontSize: 11, color: 'var(--muted)' }}>{u.contributing_etfs.join(', ')}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}

            {etfReport.fee_drag_breakdown.length > 0 && (
              <div>
                <div style={{ fontSize: 12, fontWeight: 600, marginBottom: 4 }}>Expense-Ratio Fee Drag Breakdown</div>
                <table>
                  <thead>
                    <tr>
                      <th>Ticker</th>
                      <th className="num">ER (bps)</th>
                      <th className="num">Annual</th>
                      <th className="num">20-Yr Drag</th>
                    </tr>
                  </thead>
                  <tbody>
                    {etfReport.fee_drag_breakdown.slice(0, 8).map((f) => (
                      <tr key={f.ticker}>
                        <td><strong>{f.ticker}</strong></td>
                        <td className="num tabular">{f.expense_ratio_bps.toFixed(1)}</td>
                        <td className="num tabular">{fmtUsd(f.annual_fee_dollars)}</td>
                        <td className="num tabular">{fmtUsd(f.twenty_year_drag_dollars)}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
