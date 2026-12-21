import React, { useEffect, useMemo, useState } from 'react';
import {
  api,
  type AccountTreeNode,
  type CreditCardRoiItem,
  type LotDisposalRecord,
  type RecurringBill,
  type SavingsGoal,
  type SinkingFund,
  type SubscriptionTracker,
  type SweepRuleEvaluation,
  type TlhCandidate,
} from '../../api';
import {
  BulletPaceBar,
  RadialScoreGauge,
  StackedBarChart,
  type StackedBarPoint,
} from '../Charts';
import type { WidgetRenderProps, WidgetSpec } from './types';

function fmtUsd(n: number | string): string {
  const num = Number(n) || 0;
  return new Intl.NumberFormat('en-US', {
    style: 'currency',
    currency: 'USD',
    maximumFractionDigits: Math.abs(num) >= 1000 ? 0 : 2,
  }).format(num);
}

function daysBetween(fromIso: string, toIso: string): number {
  const a = new Date(`${fromIso.slice(0, 10)}T00:00:00Z`).getTime();
  const b = new Date(`${toIso.slice(0, 10)}T00:00:00Z`).getTime();
  if (!Number.isFinite(a) || !Number.isFinite(b)) return 0;
  return Math.round((b - a) / 86400000);
}

function todayIso(): string {
  return new Date().toISOString().slice(0, 10);
}

function monthlyEquivalent(amount: number, cadenceDays: number): number {
  if (!Number.isFinite(amount) || amount <= 0) return 0;
  const days = cadenceDays > 0 ? cadenceDays : 30;
  return (amount * 30.4375) / days;
}

// ---------------------------------------------------------------------------
// 1. TLH & Wash-Sale Radar (tlh_wash_sale_radar)
// ---------------------------------------------------------------------------
function TlhWashSaleRadarWidget({ config, refreshToken, onNavigateHub }: WidgetRenderProps) {
  const [candidates, setCandidates] = useState<TlhCandidate[]>([]);
  const [disposals, setDisposals] = useState<LotDisposalRecord[]>([]);
  const [qsbsSummary, setQsbsSummary] = useState<any>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const minLoss = Math.max(0, Number(config.minLoss) || 0);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    const year = new Date().getFullYear();
    Promise.all([
      api.findTlhOpportunities().catch(() => [] as TlhCandidate[]),
      api.listLotDisposals(year).catch(() => [] as LotDisposalRecord[]),
      api.getQsbsAndWashSaleSummary().catch(() => null),
    ])
      .then(([tlh, disp, qsbs]) => {
        if (!cancelled) {
          setCandidates(tlh ?? []);
          setDisposals(disp ?? []);
          setQsbsSummary(qsbs);
        }
      })
      .catch((e) => {
        if (!cancelled) setError(String(e));
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [refreshToken]);

  const filtered = useMemo(
    () =>
      candidates
        .filter((c) => Math.abs(Number(c.unrealized_loss) || 0) >= minLoss)
        .sort((a, b) => Math.abs(Number(b.unrealized_loss) || 0) - Math.abs(Number(a.unrealized_loss) || 0)),
    [candidates, minLoss],
  );

  const totals = useMemo(() => {
    let harvestable = 0;
    let savings = 0;
    for (const c of filtered) {
      if (!c.wash_sale_conflict) {
        harvestable += Math.abs(Number(c.unrealized_loss) || 0);
        savings += Number(c.est_tax_savings) || 0;
      }
    }
    return { harvestable, savings };
  }, [filtered]);

  const washSaleCountdowns = useMemo(() => {
    const today = todayIso();
    return disposals
      .filter((d) => (Number(d.realized_gain) || 0) < 0 || Number(d.wash_sale_disallowed || 0) > 0)
      .map((d) => {
        const elapsed = daysBetween(d.disposed_date, today);
        const daysLeft = 30 - elapsed;
        return { ...d, daysLeft };
      })
      .filter((d) => d.daysLeft > 0 && d.daysLeft <= 30)
      .sort((a, b) => a.daysLeft - b.daysLeft);
  }, [disposals]);

  if (loading) return <div style={{ color: 'var(--muted)', fontSize: 12 }}>Scanning tax lots...</div>;
  if (error) return <div style={{ color: 'var(--crimson)', fontSize: 12 }}>{error}</div>;

  const qsbsCount = Array.isArray(qsbsSummary?.qsbs_lots)
    ? qsbsSummary.qsbs_lots.length
    : Number(qsbsSummary?.qsbs_count || 0);

  if (filtered.length === 0 && washSaleCountdowns.length === 0) {
    return (
      <div style={{ color: 'var(--muted)', fontSize: 12, padding: '8px 0' }}>
        No tax-loss harvest candidates or active 30-day wash-sale windows detected.
      </div>
    );
  }

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
      <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 8 }}>
        <div style={{ background: 'var(--surface-2)', borderRadius: 8, padding: '8px 10px' }}>
          <div style={{ fontSize: 10, color: 'var(--muted)', textTransform: 'uppercase' }}>Harvestable Loss</div>
          <div style={{ fontSize: 15, fontWeight: 700, color: 'var(--crimson)' }}>{fmtUsd(totals.harvestable)}</div>
        </div>
        <div style={{ background: 'var(--surface-2)', borderRadius: 8, padding: '8px 10px' }}>
          <div style={{ fontSize: 10, color: 'var(--muted)', textTransform: 'uppercase' }}>Est. Tax Savings</div>
          <div style={{ fontSize: 15, fontWeight: 700, color: 'var(--emerald)' }}>{fmtUsd(totals.savings)}</div>
        </div>
      </div>

      {filtered.length > 0 && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
          {filtered.slice(0, 4).map((c) => (
            <button
              key={c.lot_id}
              type="button"
              onClick={() => onNavigateHub?.('portfolio', 'tax-lots')}
              style={{
                display: 'flex',
                justifyContent: 'space-between',
                alignItems: 'center',
                gap: 8,
                padding: '6px 8px',
                borderRadius: 6,
                border: '1px solid var(--border)',
                background: 'var(--surface-2)',
                color: 'inherit',
                cursor: 'pointer',
                textAlign: 'left',
              }}
            >
              <div>
                <div style={{ fontSize: 12, fontWeight: 600 }}>
                  {c.ticker}{' '}
                  <span style={{ fontSize: 10, color: c.wash_sale_conflict ? 'var(--amber)' : 'var(--muted)' }}>
                    {c.wash_sale_conflict ? 'Wash-sale risk' : c.is_long_term ? 'LT' : 'ST'}
                  </span>
                </div>
                <div style={{ fontSize: 10, color: 'var(--muted)' }}>
                  {c.account_name}
                  {c.replacement_etfs?.length ? ` · swap: ${c.replacement_etfs[0]}` : ''}
                </div>
              </div>
              <div style={{ textAlign: 'right' }}>
                <div style={{ fontSize: 12, fontWeight: 600, color: 'var(--crimson)' }}>
                  -{fmtUsd(Math.abs(Number(c.unrealized_loss) || 0))}
                </div>
                <div style={{ fontSize: 10, color: 'var(--emerald)' }}>
                  save {fmtUsd(c.est_tax_savings)}
                </div>
              </div>
            </button>
          ))}
        </div>
      )}

      {washSaleCountdowns.length > 0 && (
        <div style={{ borderTop: '1px solid var(--border)', paddingTop: 8, display: 'flex', flexDirection: 'column', gap: 4 }}>
          <div style={{ fontSize: 10, color: 'var(--amber)', fontWeight: 600, textTransform: 'uppercase' }}>
            Active 30-Day Wash-Sale Timers
          </div>
          {washSaleCountdowns.slice(0, 3).map((d) => (
            <div key={d.id} style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11 }}>
              <span>
                <strong>{d.ticker}</strong> sold {d.disposed_date}
              </span>
              <span style={{ color: 'var(--amber)', fontWeight: 600 }}>{d.daysLeft}d left</span>
            </div>
          ))}
        </div>
      )}

      {qsbsCount > 0 && (
        <div style={{ fontSize: 11, color: 'var(--muted)' }}>
          {qsbsCount} QSBS lot{qsbsCount === 1 ? '' : 's'} tracked for §1202 exclusion.
        </div>
      )}
    </div>
  );
}

// ---------------------------------------------------------------------------
// 2. Tax Bucket & Roth Headroom (tax_bucket_roth_headroom)
// ---------------------------------------------------------------------------
function TaxBucketRothHeadroomWidget({ config, refreshToken, onNavigateHub }: WidgetRenderProps) {
  const [accounts, setAccounts] = useState<AccountTreeNode[]>([]);
  const [headroom, setHeadroom] = useState<number>(0);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const filingStatus = String(config.filingStatus || 'mfj');
  const taxableIncome = Number(config.taxableIncome) || 140000;
  const taxYear = Number(config.taxYear) || new Date().getFullYear();

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    Promise.all([
      api.getAccountTree().catch(() => [] as AccountTreeNode[]),
      api
        .analyzeTaxAlpha({
          filing_status: filingStatus,
          taxable_ordinary_income: taxableIncome,
          ytd_realized_st_gain: 0,
          ytd_realized_lt_gain: 0,
          tlh_harvestable_loss: 0,
          k401_contributed: 0,
          hsa_contributed: 0,
          ira_contributed: 0,
          daf_contributed: 0,
          tax_year: taxYear,
        })
        .catch(() => null),
    ])
      .then(([accts, alpha]) => {
        if (!cancelled) {
          setAccounts(accts ?? []);
          setHeadroom(Number(alpha?.roth_conversion_headroom || 0));
        }
      })
      .catch((e) => {
        if (!cancelled) setError(String(e));
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [filingStatus, taxableIncome, taxYear, refreshToken]);

  const buckets = useMemo(() => {
    let taxable = 0;
    let taxDeferred = 0;
    let taxFree = 0;
    for (const node of accounts) {
      if (node.account.account_type !== 'Asset' || node.has_children) continue;
      const bal = Number(node.direct_balance) || 0;
      if (bal <= 0) continue;
      const b = String(node.account.tax_bucket || '').toLowerCase();
      if (b.includes('roth') || b.includes('tax_free') || b.includes('tax-free') || b.includes('hsa')) {
        taxFree += bal;
      } else if (
        b.includes('deferred') ||
        b.includes('traditional') ||
        b.includes('401') ||
        b.includes('403') ||
        b.includes('ira')
      ) {
        taxDeferred += bal;
      } else {
        taxable += bal;
      }
    }
    return { taxable, taxDeferred, taxFree, total: taxable + taxDeferred + taxFree };
  }, [accounts]);

  if (loading) return <div style={{ color: 'var(--muted)', fontSize: 12 }}>Loading tax buckets...</div>;
  if (error) return <div style={{ color: 'var(--crimson)', fontSize: 12 }}>{error}</div>;

  const data: StackedBarPoint[] =
    buckets.total > 0
      ? [
          {
            label: `${taxYear} Mix`,
            values: {
              taxable: buckets.taxable,
              tax_deferred: buckets.taxDeferred,
              tax_free: buckets.taxFree,
            },
          },
        ]
      : [];

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
      <StackedBarChart
        data={data}
        series={[
          { key: 'taxable', label: 'Taxable', color: '#4f8ef7' },
          { key: 'tax_deferred', label: 'Tax-Deferred', color: '#f59e0b' },
          { key: 'tax_free', label: 'Tax-Free (Roth)', color: '#10b981' },
        ]}
        orientation="horizontal"
        fmtUsd={fmtUsd}
        height={110}
      />

      <button
        type="button"
        onClick={() => onNavigateHub?.('retirement', 'tax')}
        style={{
          display: 'flex',
          justifyContent: 'space-between',
          alignItems: 'center',
          padding: '8px 10px',
          borderRadius: 8,
          border: '1px solid var(--border)',
          background: 'var(--surface-2)',
          color: 'inherit',
          cursor: 'pointer',
        }}
      >
        <div style={{ textAlign: 'left' }}>
          <div style={{ fontSize: 10, color: 'var(--muted)', textTransform: 'uppercase' }}>
            {taxYear} Roth Conversion Headroom
          </div>
          <div style={{ fontSize: 11, color: 'var(--muted)' }}>
            Filing {filingStatus.toUpperCase()} · Est. income {fmtUsd(taxableIncome)}
          </div>
        </div>
        <div style={{ fontSize: 15, fontWeight: 700, color: headroom > 0 ? 'var(--emerald)' : 'var(--muted)' }}>
          {fmtUsd(headroom)}
        </div>
      </button>
    </div>
  );
}

// ---------------------------------------------------------------------------
// 3. Goals & Sinking Fund Rings (goals_sinking_rings)
// ---------------------------------------------------------------------------
function GoalsSinkingRingsWidget({ config, refreshToken, onNavigateHub }: WidgetRenderProps) {
  const [goals, setGoals] = useState<SavingsGoal[]>([]);
  const [funds, setFunds] = useState<SinkingFund[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const maxItems = Math.max(2, Number(config.maxItems) || 6);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    Promise.all([
      api.listGoals().catch(() => [] as SavingsGoal[]),
      api.listSinkingFunds().catch(() => [] as SinkingFund[]),
    ])
      .then(([g, f]) => {
        if (!cancelled) {
          setGoals(g ?? []);
          setFunds(f ?? []);
        }
      })
      .catch((e) => {
        if (!cancelled) setError(String(e));
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [refreshToken]);

  const items = useMemo(() => {
    const goalItems = goals.map((g) => ({
      id: `goal-${g.id}`,
      name: g.name,
      kind: 'Goal',
      pct: Math.max(0, Math.min(100, Number(g.progress_pct) || 0)),
      current: Number(g.current_amount) || 0,
      target: Number(g.target_amount) || 0,
      monthlyGap: Number(g.monthly_needed) || 0,
      eta: g.target_date || '—',
    }));
    const fundItems = funds.map((f) => {
      const cur = Number(f.current_saved) || 0;
      const tgt = Number(f.target_amount) || 0;
      return {
        id: `fund-${f.id}`,
        name: f.name,
        kind: 'Sinking Fund',
        pct: tgt > 0 ? Math.max(0, Math.min(100, (cur / tgt) * 100)) : 0,
        current: cur,
        target: tgt,
        monthlyGap: Number(f.monthly_set_aside) || 0,
        eta: f.target_date || (f.months_remaining > 0 ? `${f.months_remaining} mo` : '—'),
      };
    });
    return [...goalItems, ...fundItems].slice(0, maxItems);
  }, [goals, funds, maxItems]);

  if (loading) return <div style={{ color: 'var(--muted)', fontSize: 12 }}>Loading goals & sinking funds...</div>;
  if (error) return <div style={{ color: 'var(--crimson)', fontSize: 12 }}>{error}</div>;
  if (items.length === 0) {
    return (
      <div style={{ color: 'var(--muted)', fontSize: 12, padding: '8px 0' }}>
        No active savings goals or sinking funds yet.
      </div>
    );
  }

  return (
    <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(150px, 1fr))', gap: 10 }}>
      {items.map((item) => (
        <button
          key={item.id}
          type="button"
          onClick={() => onNavigateHub?.('goals_debt', item.kind === 'Goal' ? 'goals' : 'sinking')}
          style={{
            display: 'flex',
            flexDirection: 'column',
            alignItems: 'center',
            gap: 4,
            padding: 8,
            borderRadius: 8,
            border: '1px solid var(--border)',
            background: 'var(--surface-2)',
            color: 'inherit',
            cursor: 'pointer',
          }}
        >
          <RadialScoreGauge
            score={item.pct}
            label={`${item.pct.toFixed(0)}%`}
            size={92}
          />
          <div style={{ fontSize: 12, fontWeight: 600, textAlign: 'center' }}>{item.name}</div>
          <div style={{ fontSize: 10, color: 'var(--muted)' }}>
            {fmtUsd(item.current)} / {fmtUsd(item.target)}
          </div>
          <div style={{ fontSize: 10, color: 'var(--muted)' }}>
            Gap {fmtUsd(item.monthlyGap)}/mo · ETA {item.eta}
          </div>
        </button>
      ))}
    </div>
  );
}

// ---------------------------------------------------------------------------
// 4. Credit Utilization & Rewards (credit_utilization_rewards)
// ---------------------------------------------------------------------------
function CreditUtilizationRewardsWidget({ refreshToken, onNavigateHub }: WidgetRenderProps) {
  const [rois, setRois] = useState<CreditCardRoiItem[]>([]);
  const [accounts, setAccounts] = useState<AccountTreeNode[]>([]);
  const [sweeps, setSweeps] = useState<SweepRuleEvaluation[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    Promise.all([
      api.evaluateCreditCardRoi().catch(() => [] as CreditCardRoiItem[]),
      api.getAccountTree().catch(() => [] as AccountTreeNode[]),
      api.evaluateSweepRules().catch(() => [] as SweepRuleEvaluation[]),
    ])
      .then(([r, a, s]) => {
        if (!cancelled) {
          setRois(r ?? []);
          setAccounts(a ?? []);
          setSweeps(s ?? []);
        }
      })
      .catch((e) => {
        if (!cancelled) setError(String(e));
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [refreshToken]);

  const cards = useMemo(() => {
    const acctMap = new Map(accounts.map((a) => [a.account.id, a]));
    return rois.map((item) => {
      const acct = acctMap.get(item.profile.account_id);
      const balance = Math.abs(Number(acct?.direct_balance) || 0);
      // Use a conservative $10,000 default line if no explicit credit limit is stored.
      const limit = 10000;
      const pct = Math.min(100, (balance / limit) * 100);
      return { item, balance, limit, pct };
    });
  }, [rois, accounts]);

  const activeSweeps = useMemo(() => sweeps.filter((s) => s.rule.active), [sweeps]);
  const readySweeps = useMemo(() => activeSweeps.filter((s) => s.ready_to_sweep), [activeSweeps]);

  if (loading) return <div style={{ color: 'var(--muted)', fontSize: 12 }}>Loading credit cards...</div>;
  if (error) return <div style={{ color: 'var(--crimson)', fontSize: 12 }}>{error}</div>;
  if (cards.length === 0 && activeSweeps.length === 0) {
    return (
      <div style={{ color: 'var(--muted)', fontSize: 12, padding: '8px 0' }}>
        No credit card profiles or active sweep rules configured.
      </div>
    );
  }

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
      {cards.slice(0, 4).map(({ item, balance, limit, pct }) => (
        <div
          key={item.profile.id}
          onClick={() => onNavigateHub?.('goals_debt', 'credit')}
          style={{ cursor: 'pointer', display: 'flex', flexDirection: 'column', gap: 2 }}
        >
          <BulletPaceBar
            label={`${item.profile.card_name} (${pct.toFixed(0)}%)`}
            actual={balance}
            limit={limit}
            paceFraction={0.3}
            fmtUsd={fmtUsd}
          />
          <div style={{ fontSize: 10, color: 'var(--muted)' }}>
            10% target: {fmtUsd(limit * 0.1)} · 30% cap: {fmtUsd(limit * 0.3)} · Net ROI {fmtUsd(item.net_annual_value)}
          </div>
        </div>
      ))}

      {activeSweeps.length > 0 && (
        <div style={{ borderTop: '1px solid var(--border)', paddingTop: 8, fontSize: 11, color: 'var(--muted)' }}>
          <strong style={{ color: 'var(--text)' }}>{activeSweeps.length}</strong> active sweep rule
          {activeSweeps.length === 1 ? '' : 's'}
          {readySweeps.length > 0 ? (
            <span style={{ color: 'var(--emerald)', marginLeft: 6 }}>
              · {readySweeps.length} ready to execute
            </span>
          ) : (
            <span style={{ marginLeft: 6 }}>· all within threshold</span>
          )}
        </div>
      )}
    </div>
  );
}

// ---------------------------------------------------------------------------
// 5. Subscription Creep Monitor (subscription_creep_monitor)
// ---------------------------------------------------------------------------
function SubscriptionCreepMonitorWidget({
  config,
  recurringBills,
  refreshToken,
  onNavigateHub,
}: WidgetRenderProps) {
  const [subs, setSubs] = useState<SubscriptionTracker[]>([]);
  const [bills, setBills] = useState<RecurringBill[]>(recurringBills ?? []);
  const [priceHikes, setPriceHikes] = useState<[string, string, string][]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const windowDays = Math.max(7, Number(config.windowDays) || 14);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    setError(null);
    Promise.all([
      api.listSubscriptionTrackers().catch(() => [] as SubscriptionTracker[]),
      api.listRecurringBills().catch(() => recurringBills ?? []),
      api.detectSubscriptionPriceHikes().catch(() => [] as [string, string, string][]),
    ])
      .then(([s, b, hikes]) => {
        if (!cancelled) {
          setSubs(s ?? []);
          setBills(b ?? []);
          setPriceHikes(hikes ?? []);
        }
      })
      .catch((e) => {
        if (!cancelled) setError(String(e));
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [refreshToken, recurringBills]);

  const activeSubs = useMemo(
    () => subs.filter((s) => String(s.status || 'active').toLowerCase() !== 'canceled'),
    [subs],
  );
  const expenseBills = useMemo(() => bills.filter((b) => !b.is_income), [bills]);

  const monthlyTotal = useMemo(() => {
    const subSum = activeSubs.reduce(
      (acc, s) => acc + monthlyEquivalent(Number(s.amount) || 0, s.cadence_days),
      0,
    );
    const billSum = expenseBills.reduce(
      (acc, b) => acc + monthlyEquivalent(Math.abs(Number(b.amount) || 0), b.cadence_days),
      0,
    );
    return subSum + billSum;
  }, [activeSubs, expenseBills]);

  const upcoming = useMemo(() => {
    const today = todayIso();
    const fromSubs = activeSubs.map((s) => ({
      id: `sub-${s.id}`,
      name: s.name,
      date: s.next_renewal_date,
      amount: Number(s.amount) || 0,
      days: daysBetween(today, s.next_renewal_date),
    }));
    const fromBills = expenseBills.map((b) => ({
      id: `bill-${b.id}`,
      name: b.description,
      date: b.next_due_date,
      amount: Math.abs(Number(b.amount) || 0),
      days: daysBetween(today, b.next_due_date),
    }));
    return [...fromSubs, ...fromBills]
      .filter((x) => x.days >= 0 && x.days <= windowDays)
      .sort((a, b) => a.days - b.days);
  }, [activeSubs, expenseBills, windowDays]);

  const inlineHikes = useMemo(() => {
    const out: { name: string; oldPrice: string; newPrice: string }[] = [];
    for (const s of activeSubs) {
      const cur = Number(s.amount) || 0;
      const prev = Number(s.last_price) || 0;
      if (prev > 0 && cur > prev) {
        out.push({ name: s.name, oldPrice: fmtUsd(prev), newPrice: fmtUsd(cur) });
      }
    }
    for (const [name, oldP, newP] of priceHikes) {
      if (!out.some((x) => x.name === name)) {
        out.push({ name, oldPrice: fmtUsd(oldP), newPrice: fmtUsd(newP) });
      }
    }
    return out;
  }, [activeSubs, priceHikes]);

  if (loading) return <div style={{ color: 'var(--muted)', fontSize: 12 }}>Scanning subscriptions...</div>;
  if (error) return <div style={{ color: 'var(--crimson)', fontSize: 12 }}>{error}</div>;

  if (activeSubs.length === 0 && expenseBills.length === 0) {
    return (
      <div style={{ color: 'var(--muted)', fontSize: 12, padding: '8px 0' }}>
        No tracked subscriptions or recurring bills yet.
      </div>
    );
  }

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
      <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 8 }}>
        <div style={{ background: 'var(--surface-2)', borderRadius: 8, padding: '8px 10px' }}>
          <div style={{ fontSize: 10, color: 'var(--muted)', textTransform: 'uppercase' }}>Monthly Total</div>
          <div style={{ fontSize: 15, fontWeight: 700 }}>{fmtUsd(monthlyTotal)}</div>
        </div>
        <div style={{ background: 'var(--surface-2)', borderRadius: 8, padding: '8px 10px' }}>
          <div style={{ fontSize: 10, color: 'var(--muted)', textTransform: 'uppercase' }}>Annualized</div>
          <div style={{ fontSize: 15, fontWeight: 700, color: 'var(--accent)' }}>{fmtUsd(monthlyTotal * 12)}</div>
        </div>
      </div>

      {inlineHikes.length > 0 && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
          <div style={{ fontSize: 10, color: 'var(--crimson)', fontWeight: 600, textTransform: 'uppercase' }}>
            Price Increase Flags
          </div>
          {inlineHikes.slice(0, 3).map((h) => (
            <div key={h.name} style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11 }}>
              <span>{h.name}</span>
              <span style={{ color: 'var(--crimson)', fontWeight: 600 }}>
                {h.oldPrice} → {h.newPrice}
              </span>
            </div>
          ))}
        </div>
      )}

      {upcoming.length > 0 && (
        <div style={{ borderTop: '1px solid var(--border)', paddingTop: 8, display: 'flex', flexDirection: 'column', gap: 4 }}>
          <div style={{ fontSize: 10, color: 'var(--muted)', fontWeight: 600, textTransform: 'uppercase' }}>
            Next {windowDays}-Day Renewals
          </div>
          {upcoming.slice(0, 4).map((u) => (
            <button
              key={u.id}
              type="button"
              onClick={() => onNavigateHub?.('cashflow', 'recurring')}
              style={{
                display: 'flex',
                justifyContent: 'space-between',
                fontSize: 11,
                background: 'transparent',
                border: 'none',
                color: 'inherit',
                cursor: 'pointer',
                padding: '2px 0',
                textAlign: 'left',
              }}
            >
              <span>
                {u.name} <span style={{ color: 'var(--muted)' }}>({u.date})</span>
              </span>
              <span style={{ fontWeight: 600 }}>{fmtUsd(u.amount)}</span>
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

// ---------------------------------------------------------------------------
// Exported Phase 3 Widget Specs
// ---------------------------------------------------------------------------
export const PHASE3_WIDGET_SPECS: WidgetSpec[] = [
  {
    type: 'tlh_wash_sale_radar',
    label: 'TLH & Wash-Sale Radar',
    description: 'Harvestable tax-loss candidates, estimated tax savings, and active 30-day wash-sale timers.',
    category: 'portfolio',
    defaultSpan: 1,
    defaultConfig: { minLoss: 0 },
    configSchema: [{ key: 'minLoss', label: 'Min Loss ($)', type: 'number', min: 0, step: 50 }],
    hubTarget: { hub: 'portfolio', tab: 'tax-lots', label: 'Open Tax Lots' },
    render: TlhWashSaleRadarWidget,
  },
  {
    type: 'tax_bucket_roth_headroom',
    label: 'Tax Bucket & Roth Headroom',
    description: 'Taxable / Tax-Deferred / Tax-Free mix plus current-year Roth conversion headroom.',
    category: 'retirement',
    defaultSpan: 1,
    defaultConfig: { filingStatus: 'mfj', taxableIncome: 140000, taxYear: new Date().getFullYear() },
    configSchema: [
      {
        key: 'filingStatus',
        label: 'Filing Status',
        type: 'select',
        options: [
          { value: 'mfj', label: 'MFJ' },
          { value: 'single', label: 'Single' },
          { value: 'hoh', label: 'Head of Household' },
        ],
      },
      { key: 'taxableIncome', label: 'Est. Taxable Income ($)', type: 'number', min: 0, step: 5000 },
      { key: 'taxYear', label: 'Tax Year', type: 'number', min: 2024, max: 2030, step: 1 },
    ],
    hubTarget: { hub: 'retirement', tab: 'tax', label: 'Open Tax Planner' },
    render: TaxBucketRothHeadroomWidget,
  },
  {
    type: 'goals_sinking_rings',
    label: 'Goals & Sinking Fund Rings',
    description: 'Multi-ring progress grid for active goals and sinking funds with monthly gap and ETA.',
    category: 'goals_debt',
    defaultSpan: 2,
    defaultConfig: { maxItems: 6 },
    configSchema: [{ key: 'maxItems', label: 'Max Rings', type: 'number', min: 2, max: 12, step: 1 }],
    hubTarget: { hub: 'goals_debt', tab: 'goals', label: 'Open Goals & Debt' },
    render: GoalsSinkingRingsWidget,
  },
  {
    type: 'credit_utilization_rewards',
    label: 'Credit Utilization & Rewards',
    description: 'Credit card utilization bars with 10%/30% markers, net annual ROI, and active sweep rules.',
    category: 'goals_debt',
    defaultSpan: 1,
    defaultConfig: {},
    configSchema: [],
    hubTarget: { hub: 'goals_debt', tab: 'credit', label: 'Open Credit Cards' },
    render: CreditUtilizationRewardsWidget,
  },
  {
    type: 'subscription_creep_monitor',
    label: 'Subscription Creep Monitor',
    description: 'Monthly/annualized recurring spend, upcoming 14-day renewals, and price-hike flags.',
    category: 'cashflow',
    defaultSpan: 1,
    defaultConfig: { windowDays: 14 },
    configSchema: [{ key: 'windowDays', label: 'Renewal Window (Days)', type: 'number', min: 7, max: 60, step: 7 }],
    hubTarget: { hub: 'cashflow', tab: 'recurring', label: 'Open Recurring' },
    render: SubscriptionCreepMonitorWidget,
  },
];
