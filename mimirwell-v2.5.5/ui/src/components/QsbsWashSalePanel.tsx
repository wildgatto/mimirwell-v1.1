import React, { useEffect, useState } from 'react';
import { api, fmtUsd } from '../api';

export const QsbsWashSalePanel: React.FC = () => {
  const [data, setData] = useState<any>(null);

  useEffect(() => {
    api.getQsbsAndWashSaleSummary().then(setData).catch(() => {});
  }, []);

  if (!data) return null;

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
      <div className="card">
        <h2 style={{ margin: '0 0 8px 0' }}>Cross-Account Wash Sale Tracker</h2>
        {data.cross_account_wash_risks.length === 0 ? (
          <div style={{ fontSize: 12, color: 'var(--muted)' }}>
            No cross-account wash-sale risks detected between taxable and tax-sheltered accounts.
          </div>
        ) : (
          <table>
            <thead>
              <tr>
                <th>Ticker</th>
                <th>Taxable Account</th>
                <th>Sheltered Account</th>
                <th className="right">Unrealized Loss</th>
              </tr>
            </thead>
            <tbody>
              {data.cross_account_wash_risks.map((r: any, i: number) => (
                <tr key={i}>
                  <td><b>{r.ticker}</b></td>
                  <td>{r.taxable_account}</td>
                  <td>{r.sheltered_account}</td>
                  <td className="right tabular neg">-{fmtUsd(r.unrealized_loss)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>

      <div className="card">
        <h2 style={{ margin: '0 0 8px 0' }}>Qualified Small Business Stock (QSBS / Sec. 1202) Tracker</h2>
        {data.qsbs_positions.length === 0 ? (
          <div style={{ fontSize: 12, color: 'var(--muted)' }}>
            No Private Equity / QSBS positions detected. Add a position with asset class Private Equity or QSBS to track Sec. 1202 exclusion.
          </div>
        ) : (
          <table>
            <thead>
              <tr>
                <th>Ticker</th>
                <th>Account</th>
                <th className="right">Market Value</th>
                <th className="right">Est. Sec. 1202 Exclusion</th>
                <th>Status</th>
              </tr>
            </thead>
            <tbody>
              {data.qsbs_positions.map((q: any, i: number) => (
                <tr key={i}>
                  <td><b>{q.ticker}</b></td>
                  <td>{q.account_name}</td>
                  <td className="right tabular">{fmtUsd(q.market_value)}</td>
                  <td className="right tabular pos">{fmtUsd(q.potential_sec1202_exclusion)}</td>
                  <td><span className="badge badge-hold">{q.status}</span></td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
};
