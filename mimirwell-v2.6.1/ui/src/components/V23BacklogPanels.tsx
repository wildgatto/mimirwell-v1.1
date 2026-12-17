import React, { useState } from 'react';
import { api, v23Api, fmtUsd } from '../api';

export function EstimatedTaxAndMagiPanel() {
  const [estRes, setEstRes] = useState<any>(null);
  const [magiRes, setMagiRes] = useState<any>(null);
  const [auditRes, setAuditRes] = useState<any>(null);
  const [priorAgi, setPriorAgi] = useState(210000);
  const [priorTax, setPriorTax] = useState(36000);
  const [projTax, setProjTax] = useState(44000);
  const [w2Withholding, setW2Withholding] = useState(28000);
  const [magi, setMagi] = useState(230000);

  const runAll = async () => {
    const taxSummary = await api.getAnnualTaxSummary(2025).catch(() => null);
    const ledgerWages = Number((taxSummary as any)?.w2_wages ?? (taxSummary as any)?.ordinary_income ?? 0);
    const ledgerDivs = Number((taxSummary as any)?.dividends ?? 0);
    const ledgerInt = Number((taxSummary as any)?.interest ?? 0);
    const ledgerCapGains = Number((taxSummary as any)?.net_capital_gains ?? 0);

    const [e, m, a] = await Promise.all([
      v23Api.analyzeEstimatedTax({
        tax_year: 2026,
        filing_status: 'mfj',
        prior_year_agi: priorAgi,
        prior_year_total_tax: priorTax,
        projected_current_tax: projTax,
        ytd_w2_withholding: w2Withholding,
        projected_remaining_w2_withholding: 0,
        q1_paid: 2500,
        q2_paid: 2500,
        q3_paid: 0,
        q4_paid: 0,
      }),
      v23Api.analyzeMagiCliffs({
        magi,
        filing_status: 'mfj',
        household_size: 2,
        covered_beneficiaries: 2,
        aca_benchmark_monthly_premium: 1400,
      }),
      v23Api.auditTaxReturnVsLedger({
        tax_year: 2025,
        filing_status: 'mfj',
        form_1040_wages: 180000,
        form_1040_dividends: 4500,
        form_1040_interest: 1200,
        form_1040_net_cap_gains: -3000,
        form_1040_agi: 182700,
        form_1040_total_tax: 26500,
        ledger_wages: ledgerWages,
        ledger_dividends: ledgerDivs,
        ledger_interest: ledgerInt,
        ledger_net_cap_gains: ledgerCapGains,
        capital_loss_carryforward: 0,
        charitable_carryforward: 0,
        passive_loss_carryforward: 0,
        archive_notes: taxSummary ? 'Live 2025 Ledger Summary' : 'No 2025 Ledger Data',
      }),
    ]);
    setEstRes(e);
    setMagiRes(m);
    setAuditRes(a);
  };

  return (
    <div className="card" style={{ marginTop: 16 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 12 }}>
        <h3 style={{ margin: 0 }}>1040-ES Safe Harbor, IRMAA/ACA Cliffs & 1040 Audit</h3>
        <button className="btn btn-primary btn-sm" onClick={runAll}>Run Tax & MAGI Analysis</button>
      </div>
      <div className="form-grid">
        <label>Prior AGI <input type="number" value={priorAgi} onChange={e => setPriorAgi(+e.target.value)} /></label>
        <label>Prior Tax <input type="number" value={priorTax} onChange={e => setPriorTax(+e.target.value)} /></label>
        <label>Projected Tax <input type="number" value={projTax} onChange={e => setProjTax(+e.target.value)} /></label>
        <label>W-2 Withholding <input type="number" value={w2Withholding} onChange={e => setW2Withholding(+e.target.value)} /></label>
        <label>Projected MAGI <input type="number" value={magi} onChange={e => setMagi(+e.target.value)} /></label>
      </div>
      {estRes && (
        <div className="grid-4" style={{ marginTop: 12 }}>
          <div className="kpi-card"><span>Safe Harbor Target</span><strong className="tabular">{fmtUsd(estRes.required_annual_payment)}</strong></div>
          <div className="kpi-card"><span>Remaining Reserve</span><strong className="tabular">{fmtUsd(estRes.remaining_reserve_needed)}</strong></div>
          <div className="kpi-card"><span>IRMAA Tier / Surcharge</span><strong className="tabular">Tier {magiRes?.current_irmaa_tier} ({fmtUsd(magiRes?.current_irmaa_annual_surcharge)})</strong></div>
          <div className="kpi-card"><span>1040 Audit / Carryfwd</span><strong className="tabular">{auditRes?.overall_status?.toUpperCase()} ({fmtUsd(auditRes?.total_carryforwards)})</strong></div>
        </div>
      )}
    </div>
  );
}

export function AssetLocationAndAltsPanel() {
  const [locRes, setLocRes] = useState<any>(null);
  const [altsRes, setAltsRes] = useState<any>(null);
  const [wheelRes, setWheelRes] = useState<any>(null);

  const runAll = async () => {
    const [holdings, taxLots] = await Promise.all([
      api.listHoldings().catch(() => []),
      api.listTaxLots().catch(() => []),
    ]);
    const liveLocations = (holdings || [])
      .filter((h: any) => Number(h.market_value) > 0)
      .slice(0, 25)
      .map((h: any) => ({
        symbol: h.symbol || 'CASH',
        asset_class: h.asset_class || 'us_equity_index',
        bucket: h.tax_bucket || 'taxable',
        market_value: Number(h.market_value) || 0,
      }));
    const locationInputs = liveLocations.length > 0
      ? liveLocations
      : [{ symbol: 'CASH', asset_class: 'cash', bucket: 'taxable', market_value: 0 }];

    const [l, a, w] = await Promise.all([
      v23Api.optimizeAssetLocation(locationInputs),
      v23Api.analyzeAlternativeAssets([
        { name: 'Growth PE Fund IV', asset_type: 'pe', commitment: 100000, called_capital: 65000, distributions: 20000, current_nav: 78000, k1_status: 'pending' },
      ]),
      v23Api.analyzeOptionsWheelAndYoc(
        [{ symbol: 'AAPL', strategy: 'csp', strike: 200, contracts: 1, dte: 30, premium_collected: 320, status: 'open' }],
        [{ symbol: 'SCHD', shares: 250, avg_cost_basis: 72, current_price: 84, annual_dividend_per_share: 2.85 }]
      ),
    ]);
    setLocRes(l);
    setAltsRes(a);
    setWheelRes(w);
  };

  return (
    <div className="card" style={{ marginTop: 16 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 12 }}>
        <h3 style={{ margin: 0 }}>Asset Location, Private Markets (K-1) & Options Wheel / YoC</h3>
        <button className="btn btn-primary btn-sm" onClick={runAll}>Analyze Portfolio Alpha</button>
      </div>
      {locRes && (
        <div className="grid-4">
          <div className="kpi-card"><span>Location Efficiency</span><strong className="tabular">{locRes.efficiency_score_pct.toFixed(1)}%</strong></div>
          <div className="kpi-card"><span>Est. Tax Drag Saved</span><strong className="tabular">{fmtUsd(locRes.estimated_annual_tax_savings)}/yr</strong></div>
          <div className="kpi-card"><span>Alts TVPI / Unfunded</span><strong className="tabular">{altsRes?.portfolio_tvpi.toFixed(2)}x ({fmtUsd(altsRes?.total_unfunded)})</strong></div>
          <div className="kpi-card"><span>Wheel + Div Income</span><strong className="tabular">{fmtUsd(wheelRes?.combined_income_annualized)}</strong></div>
        </div>
      )}
    </div>
  );
}

export function EnvelopesAndReimbursementsPanel() {
  const [envRes, setEnvRes] = useState<any>(null);
  const [reimbRes, setReimbRes] = useState<any>(null);

  const runAll = async () => {
    const [e, r] = await Promise.all([
      v23Api.computeZeroBasedEnvelopes(9500, [
        { category: 'Housing', rollover_prev: 0, funded_this_month: 3200, spent_this_month: 3200 },
        { category: 'Groceries', rollover_prev: 140, funded_this_month: 900, spent_this_month: 760 },
        { category: 'Travel Sinking', rollover_prev: 1200, funded_this_month: 600, spent_this_month: 0 },
      ]),
      v23Api.summarizeReimbursements([
        { id: '1', description: 'Work Travel', gross_amount: 840, reimbursed_amount: 840, counterparty: 'Employer' },
        { id: '2', description: 'Shared Dinner', gross_amount: 220, reimbursed_amount: 110, counterparty: 'Friends' },
      ]),
    ]);
    setEnvRes(e);
    setReimbRes(r);
  };

  return (
    <div className="card" style={{ marginTop: 16 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 12 }}>
        <h3 style={{ margin: 0 }}>Zero-Based Rollover Envelopes & Reimbursements</h3>
        <button className="btn btn-primary btn-sm" onClick={runAll}>Compute Envelopes & Splits</button>
      </div>
      {envRes && (
        <div className="grid-4">
          <div className="kpi-card"><span>Ready to Assign</span><strong className="tabular">{fmtUsd(envRes.ready_to_assign)}</strong></div>
          <div className="kpi-card"><span>Total Rollover Avail</span><strong className="tabular">{fmtUsd(envRes.total_available_rollover)}</strong></div>
          <div className="kpi-card"><span>Pending Reimb.</span><strong className="tabular">{fmtUsd(reimbRes?.total_pending)}</strong></div>
          <div className="kpi-card"><span>Settled Reimb.</span><strong className="tabular">{fmtUsd(reimbRes?.total_reimbursed)}</strong></div>
        </div>
      )}
    </div>
  );
}

export interface PropertyProFormaDefaults {
  propertyName?: string;
  purchasePrice?: number;
  currentValue?: number;
  landValue?: number;
  capitalImprovements?: number;
  annualOperatingExpenses?: number;
  grossMonthlyRent?: number;
  recoveryPeriodYears?: number;
}

export function PropertyProFormaPanel({ defaults }: { defaults?: PropertyProFormaDefaults } = {}) {
  const [purchasePrice, setPurchasePrice] = useState(String(defaults?.purchasePrice ?? 550000));
  const [landValuePct, setLandValuePct] = useState(
    defaults?.purchasePrice && defaults?.landValue && defaults.purchasePrice > 0
      ? ((defaults.landValue / defaults.purchasePrice) * 100).toFixed(1)
      : '20',
  );
  const [downPaymentPct, setDownPaymentPct] = useState('25');
  const [interestRatePct, setInterestRatePct] = useState('6.5');
  const [loanTermYears, setLoanTermYears] = useState('30');
  const [grossMonthlyRent, setGrossMonthlyRent] = useState(String(defaults?.grossMonthlyRent ?? 4200));
  const [vacancyRatePct, setVacancyRatePct] = useState('5');
  const [annualOpex, setAnnualOpex] = useState(String(defaults?.annualOperatingExpenses ?? 13500));
  const [marginalTaxPct, setMarginalTaxPct] = useState('24');
  const [capexAdded, setCapexAdded] = useState(String(defaults?.capitalImprovements ?? 0));
  const [accumDepr, setAccumDepr] = useState('45000');
  const [projectedSale, setProjectedSale] = useState(String(defaults?.currentValue ?? 680000));
  const [sellingCostPct, setSellingCostPct] = useState('6');
  const [recoveryYears, setRecoveryYears] = useState(String(defaults?.recoveryPeriodYears ?? 27.5));
  const [placedMonth, setPlacedMonth] = useState('1');
  const [res, setRes] = useState<any>(null);
  const [err, setErr] = useState<string | null>(null);

  React.useEffect(() => {
    if (!defaults) return;
    if (defaults.purchasePrice && defaults.purchasePrice > 0) {
      setPurchasePrice(String(defaults.purchasePrice));
      if (defaults.landValue && defaults.landValue > 0) {
        setLandValuePct(((defaults.landValue / defaults.purchasePrice) * 100).toFixed(1));
      }
    }
    if (defaults.currentValue && defaults.currentValue > 0) {
      setProjectedSale(String(defaults.currentValue));
    }
    if (defaults.capitalImprovements !== undefined) {
      setCapexAdded(String(defaults.capitalImprovements));
    }
    if (defaults.annualOperatingExpenses && defaults.annualOperatingExpenses > 0) {
      setAnnualOpex(String(defaults.annualOperatingExpenses));
    }
    if (defaults.grossMonthlyRent && defaults.grossMonthlyRent > 0) {
      setGrossMonthlyRent(String(defaults.grossMonthlyRent));
    }
    if (defaults.recoveryPeriodYears && defaults.recoveryPeriodYears > 0) {
      setRecoveryYears(String(defaults.recoveryPeriodYears));
    }
  }, [
    defaults?.propertyName,
    defaults?.purchasePrice,
    defaults?.currentValue,
    defaults?.landValue,
    defaults?.capitalImprovements,
    defaults?.annualOperatingExpenses,
    defaults?.grossMonthlyRent,
    defaults?.recoveryPeriodYears,
  ]);

  const run = async () => {
    setErr(null);
    try {
      const out = await v23Api.analyzeRealEstateProForma({
        purchase_price: purchasePrice,
        land_value_pct: landValuePct,
        down_payment_pct: downPaymentPct,
        interest_rate_pct: interestRatePct,
        loan_term_years: Number(loanTermYears) || 30,
        gross_monthly_rent: grossMonthlyRent,
        vacancy_rate_pct: vacancyRatePct,
        annual_operating_expenses: annualOpex,
        marginal_tax_rate_pct: marginalTaxPct,
        accumulated_depreciation_for_1031: accumDepr,
        projected_sale_price_for_1031: projectedSale,
        capital_improvements_basis: capexAdded,
        selling_costs_pct: sellingCostPct,
        recovery_period_years: recoveryYears,
        placed_in_service_month: Number(placedMonth) || 1,
        ltcg_rate_pct: '15',
        apply_niit: true,
        boot_received_1031: '0',
      });
      setRes(out);
    } catch (e: any) {
      setErr(String(e));
    }
  };

  return (
    <div className="card" style={{ marginTop: 16 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 12 }}>
        <div>
          <h3 style={{ margin: 0 }}>
            Real Estate Pro Forma — Cap Rate, DSCR, MACRS &amp; 1031{defaults?.propertyName ? ` (${defaults.propertyName})` : ''}
          </h3>
          <div className="muted" style={{ fontSize: 12 }}>
            Pure Decimal engine · IRS mid-month MACRS (27.5 / 39 yr) · Clamped Sec. 1250 recapture · NIIT &amp; selling costs
          </div>
        </div>
        <button className="btn btn-primary btn-sm" onClick={run}>Run Pro Forma</button>
      </div>
      <div className="grid-4" style={{ gap: 8, marginBottom: 12 }}>
        <label className="field"><span>Purchase Price ($)</span><input value={purchasePrice} onChange={(e) => setPurchasePrice(e.target.value)} /></label>
        <label className="field"><span>Land Value (%)</span><input value={landValuePct} onChange={(e) => setLandValuePct(e.target.value)} /></label>
        <label className="field"><span>Down Payment (%)</span><input value={downPaymentPct} onChange={(e) => setDownPaymentPct(e.target.value)} /></label>
        <label className="field"><span>Rate (%) / Term (Yrs)</span>
          <div style={{ display: 'flex', gap: 4 }}>
            <input value={interestRatePct} onChange={(e) => setInterestRatePct(e.target.value)} style={{ width: '50%' }} />
            <input value={loanTermYears} onChange={(e) => setLoanTermYears(e.target.value)} style={{ width: '50%' }} />
          </div>
        </label>
        <label className="field"><span>Monthly Rent ($)</span><input value={grossMonthlyRent} onChange={(e) => setGrossMonthlyRent(e.target.value)} /></label>
        <label className="field"><span>Vacancy (%)</span><input value={vacancyRatePct} onChange={(e) => setVacancyRatePct(e.target.value)} /></label>
        <label className="field"><span>Annual OpEx ($)</span><input value={annualOpex} onChange={(e) => setAnnualOpex(e.target.value)} /></label>
        <label className="field"><span>CapEx Added ($)</span><input value={capexAdded} onChange={(e) => setCapexAdded(e.target.value)} /></label>
        <label className="field"><span>Projected Sale ($)</span><input value={projectedSale} onChange={(e) => setProjectedSale(e.target.value)} /></label>
        <label className="field"><span>Selling Costs (%)</span><input value={sellingCostPct} onChange={(e) => setSellingCostPct(e.target.value)} /></label>
        <label className="field"><span>Accum. Depr. ($)</span><input value={accumDepr} onChange={(e) => setAccumDepr(e.target.value)} /></label>
        <label className="field"><span>Recovery (Yrs) / Month</span>
          <div style={{ display: 'flex', gap: 4 }}>
            <select value={recoveryYears} onChange={(e) => setRecoveryYears(e.target.value)} style={{ width: '55%' }}>
              <option value="27.5">27.5 yr</option>
              <option value="39">39 yr</option>
            </select>
            <input value={placedMonth} onChange={(e) => setPlacedMonth(e.target.value)} title="Month placed in service (1-12)" style={{ width: '45%' }} />
          </div>
        </label>
      </div>
      {err && <div style={{ color: 'var(--danger, #e11d48)', fontSize: 12, marginBottom: 8 }}>{err}</div>}
      {res && (
        <div className="grid-4">
          <div className="kpi-card">
            <span>Cap Rate / DSCR</span>
            <strong className="tabular">
              {Number(res.cap_rate_pct).toFixed(2)}% / {res.dscr == null ? 'N/A (All Cash)' : `${Number(res.dscr).toFixed(2)}x`}
            </strong>
          </div>
          <div className="kpi-card">
            <span>Annual Cash Flow / CoC</span>
            <strong className="tabular">{fmtUsd(res.annual_cash_flow)} ({Number(res.cash_on_cash_return_pct).toFixed(2)}%)</strong>
          </div>
          <div className="kpi-card">
            <span>MACRS (Full / Yr 1)</span>
            <strong className="tabular">{fmtUsd(res.annual_macrs_depreciation)} / {fmtUsd(res.first_year_macrs_depreciation)}</strong>
          </div>
          <div className="kpi-card">
            <span>1031 Tax Deferred (4797)</span>
            <strong className="tabular">{fmtUsd(res.estimated_tax_saved_via_1031)}</strong>
          </div>
        </div>
      )}
    </div>
  );
}

export function SoloBusinessBridgePanel() {
  const [res, setRes] = useState<any>(null);
  const run = async () => {
    setRes(await v23Api.analyzeSoloBusinessBridge({
      net_schedule_c_profit: 160000, age: 44, w2_employee_401k_deferrals_elsewhere: 0,
      contractor_1099_payments: 3200, billable_hours_unbilled: 14, hourly_rate: 225,
    }));
  };
  return (
    <div className="card" style={{ marginTop: 16 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 12 }}>
        <h3 style={{ margin: 0 }}>Solo 401(k) / SEP-IRA Bridge & 1099-NEC Tracker</h3>
        <button className="btn btn-primary btn-sm" onClick={run}>Compute Solo Limits</button>
      </div>
      {res && (
        <div className="grid-4">
          <div className="kpi-card"><span>Solo 401(k) Max</span><strong className="tabular">{fmtUsd(res.solo_401k_total_max)}</strong></div>
          <div className="kpi-card"><span>SEP-IRA Max</span><strong className="tabular">{fmtUsd(res.sep_ira_max)}</strong></div>
          <div className="kpi-card"><span>Unbilled Invoices</span><strong className="tabular">{fmtUsd(res.unbilled_invoice_value)}</strong></div>
          <div className="kpi-card"><span>1099-NEC Required</span><strong>{res.contractor_1099_nec_required ? 'YES (≥ $600)' : 'No'}</strong></div>
        </div>
      )}
    </div>
  );
}

export function ExecutiveWealthMemoPanel() {
  const [res, setRes] = useState<any>(null);
  const run = async () => {
    setRes(await v23Api.generateExecutiveWealthMemo({
      period_label: '2026-12', net_worth: 1280000, liquid_net_worth: 890000,
      monthly_income: 16500, monthly_spending: 9200, savings_rate_pct: 44.2,
      top_spending_category: 'Housing', top_spending_amount: 3200, cash_runway_months: 9.2,
    }));
  };
  return (
    <div className="card" style={{ marginTop: 16 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 12 }}>
        <h3 style={{ margin: 0 }}>Grounded Executive Wealth Memo</h3>
        <button className="btn btn-primary btn-sm" onClick={run}>Generate Monthly Memo</button>
      </div>
      {res && (
        <div className="surface-tint" style={{ padding: 12, borderRadius: 8 }}>
          <strong>{res.title}</strong>
          <p style={{ margin: '6px 0' }}>{res.executive_summary}</p>
        </div>
      )}
    </div>
  );
}

export function CpaClosingBinderPanel() {
  const [res, setRes] = useState<any>(null);
  const run = async () => {
    setRes(await v23Api.buildCpaClosingBinder({
      tax_year: 2026, has_w2_or_income_summary: true, has_1099_div_int: true,
      has_schedule_d_lots: true, has_charitable_receipts: true, has_k1_packages: false,
      unreviewed_transactions_count: 0, vault_documents_count: 8,
    }));
  };
  return (
    <div className="card" style={{ marginTop: 16 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 12 }}>
        <h3 style={{ margin: 0 }}>1-Click CPA Tax-Season Closing Binder</h3>
        <button className="btn btn-primary btn-sm" onClick={run}>Audit Binder Readiness</button>
      </div>
      {res && (
        <div className="grid-4">
          <div className="kpi-card"><span>Readiness Score</span><strong className="tabular">{res.readiness_score_pct.toFixed(0)}%</strong></div>
          <div className="kpi-card"><span>CPA Ready</span><strong>{res.ready_for_cpa ? 'READY ✓' : 'Action Needed'}</strong></div>
        </div>
      )}
    </div>
  );
}
