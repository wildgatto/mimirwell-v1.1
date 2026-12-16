import React, { useEffect, useState } from 'react';
import { api } from '../api';

interface EntityWorkspaceRow {
  entity_name: string;
  entity_type: string;
  gross_revenue: string;
  deductible_expenses: string;
  net_profit: string;
  solo_401k_max_employer: string;
}

interface EntityPnlSummary {
  entities: EntityWorkspaceRow[];
  consolidated_net_profit: string;
  total_solo_401k_headroom: string;
}

function fmtCurrency(val: string | number): string {
  const n = Number(val) || 0;
  return n.toLocaleString('en-US', { style: 'currency', currency: 'USD', maximumFractionDigits: 2 });
}

export const EntityPnlPanel: React.FC = () => {
  const [grossRevenue, setGrossRevenue] = useState('120000');
  const [deductibleExpenses, setDeductibleExpenses] = useState('24000');
  const [data, setData] = useState<EntityPnlSummary | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const load = async () => {
    setLoading(true);
    setError(null);
    try {
      const res = await api.getEntityPnlSummary(grossRevenue || '0', deductibleExpenses || '0');
      setData(res);
    } catch (e: any) {
      setError(e?.message || String(e));
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    load();
  }, []);

  return (
    <div className="card" style={{ marginTop: '1rem' }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '0.75rem', flexWrap: 'wrap', gap: '0.5rem' }}>
        <div>
          <h3 style={{ margin: 0 }}>Multi-Entity P&amp;L &amp; Solo 401(k) Headroom</h3>
          <p className="muted" style={{ margin: '0.25rem 0 0', fontSize: '0.85rem' }}>
            Consolidated business &amp; personal net profit with 20% employer Solo 401(k) contribution capacity.
          </p>
        </div>
        <div style={{ display: 'flex', gap: '0.5rem', alignItems: 'center', flexWrap: 'wrap' }}>
          <label style={{ fontSize: '0.8rem' }}>
            Gross Rev ($)
            <input
              type="number"
              value={grossRevenue}
              onChange={(e) => setGrossRevenue(e.target.value)}
              style={{ width: '105px', marginLeft: '0.35rem' }}
            />
          </label>
          <label style={{ fontSize: '0.8rem' }}>
            Expenses ($)
            <input
              type="number"
              value={deductibleExpenses}
              onChange={(e) => setDeductibleExpenses(e.target.value)}
              style={{ width: '105px', marginLeft: '0.35rem' }}
            />
          </label>
          <button className="btn btn-secondary" onClick={load} disabled={loading}>
            {loading ? 'Calculating...' : 'Recalculate'}
          </button>
        </div>
      </div>

      {error && <p className="negative">Error: {error}</p>}

      {data && (
        <>
          <div className="kpi-grid" style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(180px, 1fr))', gap: '0.75rem', marginBottom: '1rem' }}>
            <div className="kpi-card">
              <div className="kpi-label">Consolidated Net Profit</div>
              <div className="kpi-value positive">{fmtCurrency(data.consolidated_net_profit)}</div>
            </div>
            <div className="kpi-card">
              <div className="kpi-label">Solo 401(k) Employer Headroom</div>
              <div className="kpi-value">{fmtCurrency(data.total_solo_401k_headroom)}</div>
            </div>
          </div>

          <div className="table-wrap">
            <table className="data-table">
              <thead>
                <tr>
                  <th>Entity</th>
                  <th>Type</th>
                  <th style={{ textAlign: 'right' }}>Gross Revenue</th>
                  <th style={{ textAlign: 'right' }}>Deductible Expenses</th>
                  <th style={{ textAlign: 'right' }}>Net Profit</th>
                  <th style={{ textAlign: 'right' }}>Solo 401(k) Max</th>
                </tr>
              </thead>
              <tbody>
                {data.entities.map((ent, idx) => (
                  <tr key={idx}>
                    <td><strong>{ent.entity_name}</strong></td>
                    <td>{ent.entity_type}</td>
                    <td style={{ textAlign: 'right' }}>{fmtCurrency(ent.gross_revenue)}</td>
                    <td style={{ textAlign: 'right' }}>{fmtCurrency(ent.deductible_expenses)}</td>
                    <td style={{ textAlign: 'right' }}><strong>{fmtCurrency(ent.net_profit)}</strong></td>
                    <td style={{ textAlign: 'right' }}>{fmtCurrency(ent.solo_401k_max_employer)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </>
      )}
    </div>
  );
};
