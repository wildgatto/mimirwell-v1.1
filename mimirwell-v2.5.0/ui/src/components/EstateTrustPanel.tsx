import React, { useEffect, useState } from 'react';
import { api } from '../api';

interface TrustModelRow {
  trust_name: string;
  trust_type: string;
  initial_principal: string;
  annual_distribution_pct: number;
  projected_10yr_value: string;
  projected_annual_distribution: string;
}

interface BeneficiaryMapRow {
  account_name: string;
  tax_bucket: string;
  beneficiary: string;
  estimated_value: string;
}

interface EstateTrustSummary {
  total_gross_estate: string;
  federal_exemption: string;
  taxable_estate: string;
  estimated_estate_tax: string;
  trust_models: TrustModelRow[];
  beneficiary_map: BeneficiaryMapRow[];
}

function fmtCurrency(val: string | number): string {
  const n = Number(val) || 0;
  return n.toLocaleString('en-US', { style: 'currency', currency: 'USD', maximumFractionDigits: 0 });
}

export const EstateTrustPanel: React.FC = () => {
  const [data, setData] = useState<EstateTrustSummary | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const load = async () => {
    setLoading(true);
    setError(null);
    try {
      const res = await api.getEstateTrustProjections();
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

  if (loading && !data) return <div className="card"><p className="muted">Loading estate &amp; trust projections...</p></div>;
  if (error) return <div className="card"><p className="negative">Error: {error}</p></div>;
  if (!data) return null;

  return (
    <div className="card" style={{ marginTop: '1rem' }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '0.75rem' }}>
        <div>
          <h3 style={{ margin: 0 }}>Estate &amp; Trust Modeling</h3>
          <p className="muted" style={{ margin: '0.25rem 0 0', fontSize: '0.85rem' }}>
            Federal estate exemption exposure, 10-year trust projections, and account beneficiary mapping.
          </p>
        </div>
        <button className="btn btn-secondary" onClick={load} disabled={loading}>
          {loading ? 'Refreshing...' : 'Refresh'}
        </button>
      </div>

      <div className="kpi-grid" style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(170px, 1fr))', gap: '0.75rem', marginBottom: '1rem' }}>
        <div className="kpi-card">
          <div className="kpi-label">Gross Estate</div>
          <div className="kpi-value">{fmtCurrency(data.total_gross_estate)}</div>
        </div>
        <div className="kpi-card">
          <div className="kpi-label">Federal Exemption</div>
          <div className="kpi-value">{fmtCurrency(data.federal_exemption)}</div>
        </div>
        <div className="kpi-card">
          <div className="kpi-label">Taxable Estate</div>
          <div className="kpi-value">{fmtCurrency(data.taxable_estate)}</div>
        </div>
        <div className="kpi-card">
          <div className="kpi-label">Est. Estate Tax</div>
          <div className={`kpi-value ${Number(data.estimated_estate_tax) > 0 ? 'negative' : 'positive'}`}>
            {fmtCurrency(data.estimated_estate_tax)}
          </div>
        </div>
      </div>

      {data.trust_models.length > 0 && (
        <div style={{ marginBottom: '1rem' }}>
          <h4 style={{ margin: '0 0 0.5rem' }}>Trust Projections (10-Year Horizon)</h4>
          <div className="table-wrap">
            <table className="data-table">
              <thead>
                <tr>
                  <th>Trust Name</th>
                  <th>Type</th>
                  <th style={{ textAlign: 'right' }}>Initial Principal</th>
                  <th style={{ textAlign: 'right' }}>Annual Dist. %</th>
                  <th style={{ textAlign: 'right' }}>Est. Annual Dist.</th>
                  <th style={{ textAlign: 'right' }}>10-Yr Projected Value</th>
                </tr>
              </thead>
              <tbody>
                {data.trust_models.map((t, i) => (
                  <tr key={i}>
                    <td><strong>{t.trust_name}</strong></td>
                    <td>{t.trust_type}</td>
                    <td style={{ textAlign: 'right' }}>{fmtCurrency(t.initial_principal)}</td>
                    <td style={{ textAlign: 'right' }}>{t.annual_distribution_pct.toFixed(1)}%</td>
                    <td style={{ textAlign: 'right' }}>{fmtCurrency(t.projected_annual_distribution)}</td>
                    <td style={{ textAlign: 'right' }}><strong>{fmtCurrency(t.projected_10yr_value)}</strong></td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      )}

      {data.beneficiary_map.length > 0 && (
        <div>
          <h4 style={{ margin: '0 0 0.5rem' }}>Account Beneficiary Map</h4>
          <div className="table-wrap">
            <table className="data-table">
              <thead>
                <tr>
                  <th>Account</th>
                  <th>Tax Bucket</th>
                  <th>Beneficiary</th>
                  <th style={{ textAlign: 'right' }}>Est. Value</th>
                </tr>
              </thead>
              <tbody>
                {data.beneficiary_map.map((b, i) => (
                  <tr key={i}>
                    <td>{b.account_name}</td>
                    <td>{b.tax_bucket}</td>
                    <td>{b.beneficiary}</td>
                    <td style={{ textAlign: 'right' }}>{fmtCurrency(b.estimated_value)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      )}
    </div>
  );
};
