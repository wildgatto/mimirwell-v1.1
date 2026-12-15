import React, { useEffect, useState } from 'react';
import { api, fmtUsd } from '../api';

interface DividendEntry {
  ticker: string;
  asset_class: string;
  market_value: string;
  yield_pct: number;
  annual_dividend: string;
  frequency: string;
  drip_enabled: boolean;
  est_reinvested_shares: string;
}

interface CorrelationCell {
  asset_a: string;
  asset_b: string;
  correlation: number;
}

interface TlhAlert {
  ticker: string;
  account_name: string;
  unrealized_loss: string;
  est_tax_savings: string;
  wash_sale_risk: boolean;
  suggested_action: string;
}

interface AdvancedData {
  dividend_schedule: DividendEntry[];
  total_annual_dividends: string;
  correlation_assets: string[];
  correlation_matrix: CorrelationCell[];
  tlh_alerts: TlhAlert[];
}

export const AdvancedAnalyticsPanel: React.FC = () => {
  const [data, setData] = useState<AdvancedData | null>(null);
  const [loading, setLoading] = useState(false);

  const load = async () => {
    setLoading(true);
    try {
      const res = await api.getAdvancedPortfolioAnalytics();
      setData(res);
    } catch {
      // ignore
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void load();
  }, []);

  if (loading && !data) {
    return <div className="card">Loading Advanced Portfolio Analytics...</div>;
  }
  if (!data) return null;

  const getCorr = (a: string, b: string) =>
    data.correlation_matrix.find((c) => c.asset_a === a && c.asset_b === b)?.correlation ?? 0;

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
      <div className="card">
        <div className="header-row" style={{ marginBottom: 10 }}>
          <div>
            <h2 style={{ margin: 0 }}>Dividend Reinvestment (DRIP) Tracker</h2>
            <div style={{ fontSize: 12, color: 'var(--muted)' }}>
              Estimated Annual Dividends: <strong className="pos">{fmtUsd(data.total_annual_dividends)}</strong>
            </div>
          </div>
          <button className="btn btn-sm" onClick={load}>Refresh</button>
        </div>
        {data.dividend_schedule.length === 0 ? (
          <div style={{ fontSize: 12, color: 'var(--muted)' }}>No dividend-yielding holdings found.</div>
        ) : (
          <table>
            <thead>
              <tr>
                <th>Ticker</th>
                <th>Class</th>
                <th className="right">Yield</th>
                <th className="right">Annual Div</th>
                <th>Frequency</th>
                <th className="right">Est. DRIP Shares/Yr</th>
              </tr>
            </thead>
            <tbody>
              {data.dividend_schedule.slice(0, 12).map((d) => (
                <tr key={d.ticker}>
                  <td><b>{d.ticker}</b></td>
                  <td>{d.asset_class}</td>
                  <td className="right tabular">{d.yield_pct.toFixed(2)}%</td>
                  <td className="right tabular pos">{fmtUsd(d.annual_dividend)}</td>
                  <td>{d.frequency}</td>
                  <td className="right tabular">{parseFloat(d.est_reinvested_shares).toFixed(4)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>

      {data.correlation_assets.length > 1 && (
        <div className="card">
          <h2 style={{ margin: '0 0 10px 0' }}>Portfolio Correlation Matrix</h2>
          <div style={{ overflowX: 'auto' }}>
            <table>
              <thead>
                <tr>
                  <th>Asset</th>
                  {data.correlation_assets.map((a) => (
                    <th key={a} className="right">{a}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {data.correlation_assets.map((row) => (
                  <tr key={row}>
                    <td><b>{row}</b></td>
                    {data.correlation_assets.map((col) => {
                      const v = getCorr(row, col);
                      return (
                        <td key={col} className="right tabular" style={{ color: v < 0 ? 'var(--mint)' : v > 0.7 ? 'var(--amber)' : 'inherit' }}>
                          {v.toFixed(2)}
                        </td>
                      );
                    })}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      )}

      <div className="card">
        <h2 style={{ margin: '0 0 10px 0' }}>Tax-Loss Harvesting (TLH) Alerts</h2>
        {data.tlh_alerts.length === 0 ? (
          <div style={{ fontSize: 12, color: 'var(--muted)' }}>No taxable holdings with &gt;$500 unrealized loss detected.</div>
        ) : (
          <table>
            <thead>
              <tr>
                <th>Ticker</th>
                <th>Account</th>
                <th className="right">Unrealized Loss</th>
                <th className="right">Est. Tax Savings (24%)</th>
                <th>Suggested Action</th>
              </tr>
            </thead>
            <tbody>
              {data.tlh_alerts.map((t, idx) => (
                <tr key={`${t.ticker}-${idx}`}>
                  <td>
                    <b>{t.ticker}</b>{' '}
                    {t.wash_sale_risk && <span className="badge badge-warn">Wash Risk</span>}
                  </td>
                  <td>{t.account_name}</td>
                  <td className="right tabular neg">-{fmtUsd(t.unrealized_loss)}</td>
                  <td className="right tabular pos">{fmtUsd(t.est_tax_savings)}</td>
                  <td style={{ fontSize: 12 }}>{t.suggested_action}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
};
