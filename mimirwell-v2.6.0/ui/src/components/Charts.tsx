import React, { useState } from 'react';
import {
  BenchmarkPoint,
  CashFlowSankey,
  DebtAmortizationPoint,
  MonthlyCashflowBar,
  TickerPricePoint,
  YearlyProjection,
} from '../api';

export interface DonutSlice {
  label: string;
  value: number;
  color?: string;
}

const PALETTE = [
  '#10b981', '#38bdf8', '#f59e0b', '#a78bfa', '#f43f5e',
  '#14b8a6', '#eab308', '#ec4899', '#6366f1', '#84cc16',
];

export function DonutChart({
  slices,
  centerLabel,
  centerValue,
  fmtUsd,
  onSliceClick,
}: {
  slices: DonutSlice[];
  centerLabel?: string;
  centerValue?: string;
  fmtUsd: (n: number) => string;
  onSliceClick?: (slice: DonutSlice) => void;
}) {
  const [hoverIdx, setHoverIdx] = useState<number | null>(null);
  const filtered = slices.filter((s) => s.value > 0);
  const total = filtered.reduce((acc, s) => acc + s.value, 0);

  if (total <= 0) {
    return (
      <div className="empty-state" style={{ padding: 22 }}>
        <p style={{ margin: 0 }}>No chart values yet.</p>
      </div>
    );
  }

  const size = 188;
  const stroke = 26;
  const r = (size - stroke) / 2;
  const cx = size / 2;
  const cy = size / 2;
  const circ = 2 * Math.PI * r;

  let offset = 0;
  const segments = filtered.map((s, idx) => {
    const frac = s.value / total;
    const len = frac * circ;
    const seg = {
      ...s,
      idx,
      frac,
      len,
      offset,
      color: s.color || PALETTE[idx % PALETTE.length],
    };
    offset += len;
    return seg;
  });

  const active = hoverIdx !== null ? segments[hoverIdx] : null;

  return (
    <div style={{ display: 'flex', gap: 18, alignItems: 'center', flexWrap: 'wrap' }}>
      <div style={{ position: 'relative', width: size, height: size, flexShrink: 0 }}>
        <svg width={size} height={size} viewBox={`0 0 ${size} ${size}`} role="img" aria-label={centerLabel || 'Distribution donut chart'}>
          <circle cx={cx} cy={cy} r={r} fill="none" stroke="var(--surface-2)" strokeWidth={stroke} />
          {segments.map((seg) => (
            <circle
              key={seg.label}
              cx={cx}
              cy={cy}
              r={r}
              fill="none"
              stroke={seg.color}
              strokeWidth={hoverIdx === seg.idx ? stroke + 5 : stroke}
              strokeDasharray={`${Math.max(1, seg.len - 1)} ${circ}`}
              strokeDashoffset={-seg.offset}
              transform={`rotate(-90 ${cx} ${cy})`}
              style={{ cursor: 'pointer', transition: 'stroke-width 0.14s ease, opacity 0.14s ease', opacity: hoverIdx === null || hoverIdx === seg.idx ? 1 : 0.45 }}
              onMouseEnter={() => setHoverIdx(seg.idx)}
              onMouseLeave={() => setHoverIdx(null)}
              onClick={() => onSliceClick?.(seg)}
            />
          ))}
        </svg>
        <div style={{ position: 'absolute', inset: 0, display: 'flex', flexDirection: 'column', alignItems: 'center', justifyContent: 'center', pointerEvents: 'none', textAlign: 'center', padding: 14 }}>
          <div style={{ fontSize: 10, textTransform: 'uppercase', letterSpacing: '0.04em', color: 'var(--muted)' }}>
            {active ? active.label : (centerLabel || 'Total')}
          </div>
          <div style={{ fontSize: 14, fontWeight: 700, color: 'var(--text-strong)', marginTop: 2 }} className="tabular">
            {active ? fmtUsd(active.value) : (centerValue || fmtUsd(total))}
          </div>
          {active && (
            <div style={{ fontSize: 11, color: active.color, fontWeight: 600 }}>
              {(active.frac * 100).toFixed(1)}%
            </div>
          )}
        </div>
      </div>

      <div style={{ flex: 1, minWidth: 165, display: 'flex', flexDirection: 'column', gap: 5 }}>
        {segments.slice(0, 8).map((seg) => (
          <div
            key={seg.label}
            onMouseEnter={() => setHoverIdx(seg.idx)}
            onMouseLeave={() => setHoverIdx(null)}
            onClick={() => onSliceClick?.(seg)}
            style={{
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              gap: 8,
              padding: '3px 7px',
              borderRadius: 6,
              background: hoverIdx === seg.idx ? 'var(--sky-soft)' : 'transparent',
              cursor: 'pointer',
              fontSize: 12,
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: 7, minWidth: 0 }}>
              <span style={{ width: 9, height: 9, borderRadius: 2, background: seg.color, flexShrink: 0 }} />
              <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{seg.label}</span>
            </div>
            <div className="tabular" style={{ color: 'var(--muted)', flexShrink: 0 }}>
              {fmtUsd(seg.value)} <span style={{ fontSize: 10.5 }}>({(seg.frac * 100).toFixed(1)}%)</span>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

export function MonthlyCashflowBarChart({
  bars,
  fmtUsd,
}: {
  bars: MonthlyCashflowBar[];
  fmtUsd: (n: number | string) => string;
}) {
  const [hoverIdx, setHoverIdx] = useState<number | null>(null);
  if (!bars || bars.length === 0) {
    return <div className="empty-state"><p style={{ margin: 0 }}>Record income and expense transactions to view monthly trends.</p></div>;
  }
  const W = 720;
  const H = 220;
  const padL = 56;
  const padR = 16;
  const padT = 16;
  const padB = 34;
  const plotW = W - padL - padR;
  const plotH = H - padT - padB;
  const parsed = bars.map((b) => ({
    month: b.month,
    income: Math.max(0, Number(b.income) || 0),
    expense: Math.max(0, Number(b.expense) || 0),
    net: Number(b.net_savings) || 0,
  }));
  const maxVal = Math.max(100, ...parsed.flatMap((p) => [p.income, p.expense]));
  const slotW = plotW / parsed.length;
  const barW = Math.max(4, Math.min(20, slotW * 0.34));
  const yOf = (v: number) => padT + plotH - (v / maxVal) * plotH;
  const hovered = hoverIdx !== null ? parsed[hoverIdx] : parsed[parsed.length - 1];

  return (
    <div>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 6, fontSize: 12, flexWrap: 'wrap', gap: 8 }}>
        <div className="row">
          <span style={{ color: 'var(--emerald)' }}>● Income</span>
          <span style={{ color: 'var(--rose)' }}>● Expenses</span>
          <span style={{ color: 'var(--sky)' }}>● Net Savings</span>
        </div>
        <div className="tabular" style={{ color: 'var(--text)' }}>
          <strong>{hovered.month}</strong> · In <span className="pos">{fmtUsd(hovered.income)}</span> · Out <span className="neg">{fmtUsd(hovered.expense)}</span> · Net{' '}
          <span className={hovered.net >= 0 ? 'pos' : 'neg'}>{fmtUsd(hovered.net)}</span>
        </div>
      </div>
      <svg viewBox={`0 0 ${W} ${H}`} style={{ width: '100%', height: 'auto', display: 'block' }} role="img" aria-label="Monthly Income vs Expense bar chart">
        {[0, 0.5, 1].map((frac) => {
          const val = maxVal * frac;
          const y = yOf(val);
          return (
            <g key={frac}>
              <line x1={padL} y1={y} x2={W - padR} y2={y} stroke="var(--border)" strokeDasharray="3 3" />
              <text x={padL - 6} y={y + 4} textAnchor="end" fontSize="10" fill="var(--muted)">
                ${Math.round(val / 1000)}k
              </text>
            </g>
          );
        })}
        {parsed.map((p, i) => {
          const cx = padL + i * slotW + slotW / 2;
          const yIn = yOf(p.income);
          const yEx = yOf(p.expense);
          return (
            <g key={p.month} onMouseEnter={() => setHoverIdx(i)} onMouseLeave={() => setHoverIdx(null)} style={{ cursor: 'pointer' }}>
              <rect x={padL + i * slotW} y={padT} width={slotW} height={plotH} fill={hoverIdx === i ? 'var(--sky-soft)' : 'transparent'} opacity={0.35} rx={3} />
              <rect x={cx - barW - 1} y={yIn} width={barW} height={Math.max(1, padT + plotH - yIn)} fill="var(--emerald)" rx={2} />
              <rect x={cx + 1} y={yEx} width={barW} height={Math.max(1, padT + plotH - yEx)} fill="var(--rose)" rx={2} />
              {(parsed.length <= 12 || i % 2 === 0) && (
                <text x={cx} y={H - 12} textAnchor="middle" fontSize="10" fill="var(--muted)">
                  {p.month.slice(2)}
                </text>
              )}
            </g>
          );
        })}
      </svg>
    </div>
  );
}

export function SankeyFlowChart({
  sankey,
  fmtUsd,
}: {
  sankey: CashFlowSankey;
  fmtUsd: (n: number | string) => string;
}) {
  const [hoveredId, setHoveredId] = useState<string | null>(null);
  const incomeNodes = sankey.nodes.filter((n) => n.group === 'income');
  const hubNodes = sankey.nodes.filter((n) => n.group === 'hub');
  const rightNodes = sankey.nodes.filter((n) => n.group !== 'income' && n.group !== 'hub');

  if (sankey.nodes.length === 0 || sankey.links.length === 0) {
    return <div className="empty-state"><p style={{ margin: 0 }}>No cash-flow movements in this window.</p></div>;
  }

  const totalFlow = Math.max(
    1,
    parseFloat(sankey.total_income) || 0,
    parseFloat(sankey.total_expenses) || 0,
  );
  const rightYStart = 32;
  const rowGap = 28;
  const W = 760;
  const H = Math.max(260, rightNodes.length * rowGap + 60, incomeNodes.length * 36 + 60);

  const incomePos = new Map(incomeNodes.map((n, i) => [n.id, { x: 18, y: 36 + i * 36 }]));
  const hubPos = new Map(hubNodes.map((n) => [n.id, { x: 320, y: Math.max(115, H / 2 - 14) }]));
  const rightPos = new Map(rightNodes.map((n, i) => [n.id, { x: 525, y: rightYStart + i * rowGap }]));

  const colorOf = (group: string) => {
    if (group === 'income') return 'var(--emerald)';
    if (group === 'savings') return 'var(--sky)';
    if (group === 'hub') return 'var(--sky)';
    if (group === 'deficit') return 'var(--amber)';
    return 'var(--rose)';
  };

  const hoveredNode = hoveredId ? sankey.nodes.find((n) => n.id === hoveredId) : null;

  return (
    <div>
      <div style={{ minHeight: 20, fontSize: 12, marginBottom: 6, color: 'var(--muted)' }}>
        {hoveredNode ? (
          <span>
            <strong style={{ color: 'var(--text-strong)' }}>{hoveredNode.label}</strong> ({hoveredNode.group}) ·{' '}
            <span className="tabular">{fmtUsd(hoveredNode.amount)}</span> ·{' '}
            <span className="tabular">{((Math.abs(parseFloat(hoveredNode.amount) || 0) / totalFlow) * 100).toFixed(1)}%</span> of period flow
          </span>
        ) : (
          <span>Hover any stream or bucket to inspect flow share.</span>
        )}
      </div>
      <svg viewBox={`0 0 ${W} ${H}`} style={{ width: '100%', height: 'auto', display: 'block' }} role="img" aria-label="Cash flow Sankey diagram">
        {sankey.links.map((lk, idx) => {
          const s = incomePos.get(lk.source) || hubPos.get(lk.source);
          const t = hubPos.get(lk.target) || rightPos.get(lk.target);
          if (!s || !t) return null;
          const x1 = s.x + 150;
          const y1 = s.y + 11;
          const x2 = t.x;
          const y2 = t.y + 11;
          const mid = (x1 + x2) / 2;
          const amt = parseFloat(lk.amount) || 0;
          const strokeW = Math.max(2, Math.min(22, (amt / totalFlow) * 28));
          const highlighted = hoveredId === lk.source || hoveredId === lk.target;
          const dimmed = hoveredId !== null && !highlighted;
          const strokeCol = lk.target.startsWith('sav:')
            ? 'var(--sky)'
            : lk.source.startsWith('inc:')
            ? 'var(--emerald)'
            : 'var(--amber)';
          return (
            <path
              key={idx}
              d={`M ${x1} ${y1} C ${mid} ${y1}, ${mid} ${y2}, ${x2} ${y2}`}
              fill="none"
              stroke={strokeCol}
              strokeWidth={highlighted ? strokeW + 2 : strokeW}
              opacity={dimmed ? 0.14 : highlighted ? 0.85 : 0.45}
              style={{ transition: 'opacity 0.14s ease' }}
            />
          );
        })}
        {sankey.nodes.map((n) => {
          const pos = incomePos.get(n.id) || hubPos.get(n.id) || rightPos.get(n.id);
          if (!pos) return null;
          const col = colorOf(n.group);
          const isHov = hoveredId === n.id;
          return (
            <g
              key={n.id}
              onMouseEnter={() => setHoveredId(n.id)}
              onMouseLeave={() => setHoveredId(null)}
              style={{ cursor: 'pointer' }}
            >
              <rect
                x={pos.x}
                y={pos.y}
                width={n.group === 'hub' ? 140 : 190}
                height={22}
                rx={5}
                fill={isHov ? 'var(--surface-2)' : 'var(--surface)'}
                stroke={col}
                strokeWidth={isHov ? 2 : 1.3}
              />
              <text x={pos.x + 7} y={pos.y + 15} fill="var(--text-strong)" fontSize="10.5" fontWeight={isHov ? 700 : 500}>
                {n.label.slice(0, 15)} · {fmtUsd(n.amount)}
              </text>
            </g>
          );
        })}
      </svg>
    </div>
  );
}

export function DebtAmortizationChart({
  schedule,
  fmtUsd,
}: {
  schedule: DebtAmortizationPoint[];
  fmtUsd: (n: number) => string;
}) {
  const [hoverIdx, setHoverIdx] = useState<number | null>(null);
  if (!schedule || schedule.length === 0) return null;
  const W = 680;
  const H = 200;
  const padL = 56;
  const padR = 16;
  const padT = 16;
  const padB = 30;
  const plotW = W - padL - padR;
  const plotH = H - padT - padB;
  const maxBal = Math.max(1, ...schedule.flatMap((p) => [p.snowball_remaining, p.avalanche_remaining]));
  const maxMo = Math.max(1, schedule[schedule.length - 1].month);
  const xOf = (mo: number) => padL + (mo / maxMo) * plotW;
  const yOf = (bal: number) => padT + plotH - (bal / maxBal) * plotH;

  const snowPts = schedule.map((p) => `${xOf(p.month).toFixed(1)},${yOf(p.snowball_remaining).toFixed(1)}`).join(' ');
  const avalPts = schedule.map((p) => `${xOf(p.month).toFixed(1)},${yOf(p.avalanche_remaining).toFixed(1)}`).join(' ');
  const pt = hoverIdx !== null ? schedule[hoverIdx] : schedule[0];

  return (
    <div style={{ marginTop: 12 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 12, marginBottom: 6, flexWrap: 'wrap', gap: 8 }}>
        <div className="row">
          <span style={{ color: 'var(--amber)' }}>━━ Snowball Principal</span>
          <span style={{ color: 'var(--emerald)' }}>━━ Avalanche Principal</span>
        </div>
        <div className="tabular">
          Month <strong>{pt.month}</strong> · Snowball {fmtUsd(pt.snowball_remaining)} · Avalanche {fmtUsd(pt.avalanche_remaining)}
        </div>
      </div>
      <svg
        viewBox={`0 0 ${W} ${H}`}
        style={{ width: '100%', height: 'auto', display: 'block', cursor: 'crosshair' }}
        onMouseLeave={() => setHoverIdx(null)}
        onMouseMove={(e) => {
          const rect = e.currentTarget.getBoundingClientRect();
          const x = ((e.clientX - rect.left) / rect.width) * W;
          const frac = Math.max(0, Math.min(1, (x - padL) / plotW));
          const idx = Math.round(frac * (schedule.length - 1));
          setHoverIdx(idx);
        }}
        role="img"
        aria-label="Debt payoff amortization curves"
      >
        {[0, 0.5, 1].map((f) => {
          const val = maxBal * f;
          const y = yOf(val);
          return (
            <g key={f}>
              <line x1={padL} y1={y} x2={W - padR} y2={y} stroke="var(--border)" strokeDasharray="3 3" />
              <text x={padL - 6} y={y + 4} textAnchor="end" fontSize="10" fill="var(--muted)">{fmtUsd(val)}</text>
            </g>
          );
        })}
        <polyline fill="none" stroke="var(--amber)" strokeWidth="2" strokeDasharray="5 3" points={snowPts} />
        <polyline fill="none" stroke="var(--emerald)" strokeWidth="2.4" points={avalPts} />
        {hoverIdx !== null && (
          <g>
            <line x1={xOf(pt.month)} y1={padT} x2={xOf(pt.month)} y2={H - padB} stroke="var(--muted)" strokeDasharray="2 2" />
            <circle cx={xOf(pt.month)} cy={yOf(pt.snowball_remaining)} r="3.5" fill="var(--amber)" />
            <circle cx={xOf(pt.month)} cy={yOf(pt.avalanche_remaining)} r="4" fill="var(--emerald)" />
          </g>
        )}
        <text x={padL} y={H - 8} fontSize="10" fill="var(--muted)">Month 0</text>
        <text x={W - padR} y={H - 8} textAnchor="end" fontSize="10" fill="var(--muted)">Month {maxMo}</text>
      </svg>
    </div>
  );
}

export function PortfolioBenchmarkChart({
  series,
}: {
  series: BenchmarkPoint[];
}) {
  const [hoverIdx, setHoverIdx] = useState<number | null>(null);
  if (!series || series.length < 2) {
    return (
      <div className="empty-state" style={{ padding: 18 }}>
        <p style={{ margin: 0 }}>Fetch at least 2 daily quote snapshots (via Tickers &amp; Quotes) for Portfolio holdings and SPY to plot cumulative relative performance.</p>
      </div>
    );
  }
  const W = 720;
  const H = 210;
  const padL = 52;
  const padR = 16;
  const padT = 16;
  const padB = 30;
  const plotW = W - padL - padR;
  const plotH = H - padT - padB;
  const vals = series.flatMap((p) => [p.portfolio_pct, p.spy_pct]);
  const minV = Math.min(0, ...vals);
  const maxV = Math.max(1, ...vals);
  const span = Math.max(0.5, maxV - minV);
  const xOf = (i: number) => padL + (i / (series.length - 1)) * plotW;
  const yOf = (v: number) => padT + plotH - ((v - minV) / span) * plotH;

  const portPts = series.map((p, i) => `${xOf(i).toFixed(1)},${yOf(p.portfolio_pct).toFixed(1)}`).join(' ');
  const spyPts = series.map((p, i) => `${xOf(i).toFixed(1)},${yOf(p.spy_pct).toFixed(1)}`).join(' ');
  const pt = hoverIdx !== null ? series[hoverIdx] : series[series.length - 1];

  return (
    <div>
      <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 12, marginBottom: 6, flexWrap: 'wrap', gap: 8 }}>
        <div className="row">
          <span style={{ color: 'var(--emerald)' }}>━━ Portfolio Index</span>
          <span style={{ color: 'var(--sky)' }}>╌╌ SPY Benchmark</span>
        </div>
        <div className="tabular">
          {pt.date} · Portfolio <strong className={pt.portfolio_pct >= 0 ? 'pos' : 'neg'}>{pt.portfolio_pct >= 0 ? '+' : ''}{pt.portfolio_pct.toFixed(1)}%</strong> · SPY{' '}
          <strong className={pt.spy_pct >= 0 ? 'pos' : 'neg'}>{pt.spy_pct >= 0 ? '+' : ''}{pt.spy_pct.toFixed(1)}%</strong>
        </div>
      </div>
      <svg
        viewBox={`0 0 ${W} ${H}`}
        style={{ width: '100%', height: 'auto', display: 'block', cursor: 'crosshair' }}
        onMouseLeave={() => setHoverIdx(null)}
        onMouseMove={(e) => {
          const rect = e.currentTarget.getBoundingClientRect();
          const x = ((e.clientX - rect.left) / rect.width) * W;
          const frac = Math.max(0, Math.min(1, (x - padL) / plotW));
          setHoverIdx(Math.round(frac * (series.length - 1)));
        }}
        role="img"
        aria-label="Portfolio vs SPY benchmark chart"
      >
        <line x1={padL} y1={yOf(0)} x2={W - padR} y2={yOf(0)} stroke="var(--border-strong)" strokeDasharray="3 3" />
        <text x={padL - 6} y={yOf(maxV) + 4} textAnchor="end" fontSize="10" fill="var(--muted)">{maxV.toFixed(1)}%</text>
        <text x={padL - 6} y={yOf(minV)} textAnchor="end" fontSize="10" fill="var(--muted)">{minV.toFixed(1)}%</text>
        <polyline fill="none" stroke="var(--sky)" strokeWidth="2" strokeDasharray="4 3" points={spyPts} />
        <polyline fill="none" stroke="var(--emerald)" strokeWidth="2.4" points={portPts} />
        {hoverIdx !== null && (
          <g>
            <line x1={xOf(hoverIdx)} y1={padT} x2={xOf(hoverIdx)} y2={H - padB} stroke="var(--muted)" strokeDasharray="2 2" />
            <circle cx={xOf(hoverIdx)} cy={yOf(pt.portfolio_pct)} r="4" fill="var(--emerald)" />
            <circle cx={xOf(hoverIdx)} cy={yOf(pt.spy_pct)} r="3.5" fill="var(--sky)" />
          </g>
        )}
        <text x={padL} y={H - 8} fontSize="10" fill="var(--muted)">{series[0].date}</text>
        <text x={W - padR} y={H - 8} textAnchor="end" fontSize="10" fill="var(--muted)">{series[series.length - 1].date}</text>
      </svg>
    </div>
  );
}

export function MonteCarloConeChart({
  projections,
  fmtUsd,
}: {
  projections: YearlyProjection[];
  fmtUsd: (n: number) => string;
}) {
  const [hoverIdx, setHoverIdx] = useState<number | null>(null);
  if (!projections || projections.length < 2) return null;

  const W = 740;
  const H = 250;
  const padL = 74;
  const padR = 22;
  const padT = 18;
  const padB = 34;
  const plotW = W - padL - padR;
  const plotH = H - padT - padB;

  const maxY = Math.max(...projections.map((p) => p.p90_balance), 1);
  const minY = Math.min(...projections.map((p) => p.p10_balance), 0);
  const spanY = Math.max(maxY - minY, 1);

  const xOf = (i: number) => padL + (i / (projections.length - 1)) * plotW;
  const yOf = (v: number) => padT + plotH - ((v - minY) / spanY) * plotH;

  const p90Pts = projections.map((p, i) => `${xOf(i).toFixed(1)},${yOf(p.p90_balance).toFixed(1)}`);
  const p50Pts = projections.map((p, i) => `${xOf(i).toFixed(1)},${yOf(p.p50_balance).toFixed(1)}`);
  const p10Pts = projections.map((p, i) => `${xOf(i).toFixed(1)},${yOf(p.p10_balance).toFixed(1)}`);
  const conePoly = [...p90Pts, ...p10Pts.slice().reverse()].join(' ');

  const hovered = hoverIdx !== null ? projections[hoverIdx] : projections[projections.length - 1];
  const gridTicks = [0, 0.25, 0.5, 0.75, 1];

  return (
    <div>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 6, fontSize: 12, flexWrap: 'wrap', gap: 8 }}>
        <div>
          <strong>Year {hovered.year}</strong> (Ages {hovered.spouse_a_age}/{hovered.spouse_b_age})
        </div>
        <div style={{ display: 'flex', gap: 14, flexWrap: 'wrap' }} className="tabular">
          <span style={{ color: 'var(--sky)' }}>P90: {fmtUsd(hovered.p90_balance)}</span>
          <span style={{ color: 'var(--emerald)' }}>P50: {fmtUsd(hovered.p50_balance)}</span>
          <span style={{ color: 'var(--amber)' }}>P10: {fmtUsd(hovered.p10_balance)}</span>
        </div>
      </div>

      <svg
        viewBox={`0 0 ${W} ${H}`}
        style={{ width: '100%', height: 'auto', display: 'block', cursor: 'crosshair' }}
        onMouseLeave={() => setHoverIdx(null)}
        onMouseMove={(e) => {
          const rect = e.currentTarget.getBoundingClientRect();
          const x = ((e.clientX - rect.left) / rect.width) * W;
          const frac = Math.max(0, Math.min(1, (x - padL) / plotW));
          setHoverIdx(Math.round(frac * (projections.length - 1)));
        }}
        role="img"
        aria-label="Monte Carlo percentile cone chart"
      >
        {gridTicks.map((t) => {
          const val = minY + spanY * t;
          const y = yOf(val);
          return (
            <g key={t}>
              <line x1={padL} y1={y} x2={W - padR} y2={y} stroke="var(--border)" strokeDasharray="3 3" />
              <text x={padL - 8} y={y + 4} textAnchor="end" fontSize="10" fill="var(--muted)">
                ${Math.round(val / 1000).toLocaleString()}k
              </text>
            </g>
          );
        })}

        <polygon points={conePoly} fill="var(--sky-soft)" />
        <polyline fill="none" stroke="var(--sky)" strokeWidth="1.8" strokeDasharray="4 3" points={p90Pts.join(' ')} />
        <polyline fill="none" stroke="var(--emerald)" strokeWidth="2.5" points={p50Pts.join(' ')} />
        <polyline fill="none" stroke="var(--amber)" strokeWidth="2" points={p10Pts.join(' ')} />

        {projections.map((p, i) => (
          <g key={p.year}>
            {hoverIdx === i && (
              <>
                <line x1={xOf(i)} y1={padT} x2={xOf(i)} y2={H - padB} stroke="var(--muted)" strokeDasharray="2 2" />
                <circle cx={xOf(i)} cy={yOf(p.p90_balance)} r="3.5" fill="var(--sky)" />
                <circle cx={xOf(i)} cy={yOf(p.p50_balance)} r="4" fill="var(--emerald)" stroke="var(--surface)" strokeWidth="1.5" />
                <circle cx={xOf(i)} cy={yOf(p.p10_balance)} r="3.5" fill="var(--amber)" />
              </>
            )}
            {(i === 0 || i === projections.length - 1 || i % 5 === 0) && (
              <text x={xOf(i)} y={H - 10} textAnchor="middle" fontSize="10" fill="var(--muted)">
                {p.year}
              </text>
            )}
          </g>
        ))}
      </svg>
    </div>
  );
}

export function RetirementTaxStackChart({
  projections,
  irmaaCliff,
  fmtUsd,
}: {
  projections: YearlyProjection[];
  irmaaCliff: number;
  fmtUsd: (n: number) => string;
}) {
  const [hoverIdx, setHoverIdx] = useState<number | null>(null);
  if (!projections || projections.length === 0) return null;
  const W = 740;
  const H = 210;
  const padL = 62;
  const padR = 16;
  const padT = 18;
  const padB = 30;
  const plotW = W - padL - padR;
  const plotH = H - padT - padB;
  const maxVal = Math.max(irmaaCliff * 1.15, ...projections.map((p) => (p.est_magi ?? 0) + (p.est_rmd ?? 0)), 1);
  const slotW = plotW / projections.length;
  const barW = Math.max(3, slotW * 0.65);
  const yOf = (v: number) => padT + plotH - (v / maxVal) * plotH;
  const hov = hoverIdx !== null ? projections[hoverIdx] : projections[0];

  return (
    <div style={{ marginTop: 14 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 12, marginBottom: 6, flexWrap: 'wrap', gap: 8 }}>
        <div className="row">
          <span style={{ color: 'var(--sky)' }}>■ Est. MAGI</span>
          <span style={{ color: 'var(--amber)' }}>■ Est. RMD</span>
          <span style={{ color: 'var(--rose)' }}>■ Est. Tax</span>
          <span style={{ color: 'var(--crimson)' }}>╌ IRMAA Cliff ({fmtUsd(irmaaCliff)})</span>
        </div>
        <div className="tabular">
          Year <strong>{hov.year}</strong> (Age {hov.spouse_a_age}) · MAGI {fmtUsd(hov.est_magi ?? 0)} · RMD {fmtUsd(hov.est_rmd ?? 0)} · Tax {fmtUsd(hov.est_tax ?? 0)}
        </div>
      </div>
      <svg viewBox={`0 0 ${W} ${H}`} style={{ width: '100%', height: 'auto', display: 'block' }} role="img" aria-label="MAGI RMD and Tax schedule chart">
        <line x1={padL} y1={yOf(irmaaCliff)} x2={W - padR} y2={yOf(irmaaCliff)} stroke="var(--crimson)" strokeDasharray="4 3" strokeWidth="1.5" />
        <text x={padL - 6} y={yOf(irmaaCliff) + 4} textAnchor="end" fontSize="9.5" fill="var(--crimson)">IRMAA</text>
        <text x={padL - 6} y={padT + 8} textAnchor="end" fontSize="10" fill="var(--muted)">{fmtUsd(maxVal)}</text>
        {projections.map((p, i) => {
          const x = padL + i * slotW + (slotW - barW) / 2;
          const magi = Math.max(0, p.est_magi ?? 0);
          const rmd = Math.max(0, p.est_rmd ?? 0);
          const tax = Math.max(0, p.est_tax ?? 0);
          const magiH = (magi / maxVal) * plotH;
          const rmdH = (rmd / maxVal) * plotH;
          const taxH = (tax / maxVal) * plotH;
          const baseY = padT + plotH;
          return (
            <g key={p.year} onMouseEnter={() => setHoverIdx(i)} onMouseLeave={() => setHoverIdx(null)} style={{ cursor: 'pointer' }}>
              <rect x={x} y={baseY - magiH} width={barW} height={Math.max(1, magiH)} fill="var(--sky)" opacity={0.78} />
              <rect x={x} y={baseY - magiH - rmdH} width={barW} height={Math.max(0, rmdH)} fill="var(--amber)" opacity={0.88} />
              <rect x={x} y={baseY - taxH} width={barW} height={Math.max(0, taxH)} fill="var(--rose)" opacity={0.9} />
              {(i === 0 || i === projections.length - 1 || i % 5 === 0) && (
                <text x={x + barW / 2} y={H - 10} textAnchor="middle" fontSize="9.5" fill="var(--muted)">{p.spouse_a_age}</text>
              )}
            </g>
          );
        })}
      </svg>
    </div>
  );
}

export function CohortHeatmapStrip({
  cohorts,
  fmtUsd,
}: {
  cohorts: { start_year: number; survived: boolean; ending_balance: number; min_balance: number; years_depleted?: number | null }[];
  fmtUsd: (n: number) => string;
}) {
  const [hoverIdx, setHoverIdx] = useState<number | null>(null);
  if (!cohorts || cohorts.length === 0) return null;
  const pt = hoverIdx !== null ? cohorts[hoverIdx] : cohorts[0];
  return (
    <div style={{ marginTop: 10 }}>
      <div style={{ fontSize: 12, color: 'var(--muted)', marginBottom: 6 }}>
        {hoverIdx !== null ? (
          <span>
            Cohort <strong style={{ color: 'var(--text-strong)' }}>{pt.start_year}</strong>:{' '}
            <span className={pt.survived ? 'pos' : 'neg'}>{pt.survived ? 'Survived' : `Depleted yr ${pt.years_depleted ?? '?'}`}</span> · End{' '}
            <span className="tabular">{fmtUsd(pt.ending_balance)}</span> · Min <span className="tabular">{fmtUsd(pt.min_balance)}</span>
          </span>
        ) : (
          <span>1928–2025 Historical Rolling 30-Year Cohort Strip (hover a tile to inspect):</span>
        )}
      </div>
      <div style={{ display: 'flex', flexWrap: 'wrap', gap: 3 }}>
        {cohorts.map((c, idx) => (
          <button
            key={c.start_year}
            type="button"
            onMouseEnter={() => setHoverIdx(idx)}
            onMouseLeave={() => setHoverIdx(null)}
            title={`${c.start_year}: ${c.survived ? 'Survived' : 'Depleted'}`}
            style={{
              width: 14,
              height: 16,
              borderRadius: 3,
              border: hoverIdx === idx ? '1px solid var(--text-strong)' : '1px solid transparent',
              background: c.survived ? 'var(--emerald)' : 'var(--crimson)',
              opacity: c.survived ? (hoverIdx === idx ? 1 : 0.78) : 0.92,
              cursor: 'pointer',
              padding: 0,
            }}
          />
        ))}
      </div>
    </div>
  );
}

export function RadialScoreGauge({
  score,
  label,
  size = 96,
}: {
  score: number;
  label: string;
  size?: number;
}) {
  const clamped = Math.max(0, Math.min(100, score));
  const stroke = 10;
  const r = (size - stroke) / 2;
  const circ = 2 * Math.PI * r;
  const dash = (clamped / 100) * circ;
  const col = clamped >= 80 ? 'var(--emerald)' : clamped >= 60 ? 'var(--amber)' : 'var(--crimson)';
  return (
    <div style={{ position: 'relative', width: size, height: size, flexShrink: 0 }}>
      <svg width={size} height={size} viewBox={`0 0 ${size} ${size}`} role="img" aria-label={`${label}: ${clamped} out of 100`}>
        <circle cx={size / 2} cy={size / 2} r={r} fill="none" stroke="var(--surface-2)" strokeWidth={stroke} />
        <circle
          cx={size / 2}
          cy={size / 2}
          r={r}
          fill="none"
          stroke={col}
          strokeWidth={stroke}
          strokeLinecap="round"
          strokeDasharray={`${dash} ${circ}`}
          transform={`rotate(-90 ${size / 2} ${size / 2})`}
          style={{ transition: 'stroke-dasharray 0.35s ease' }}
        />
      </svg>
      <div style={{ position: 'absolute', inset: 0, display: 'flex', flexDirection: 'column', alignItems: 'center', justifyContent: 'center', textAlign: 'center' }}>
        <div className="tabular" style={{ fontSize: 18, fontWeight: 800, color: col }}>{clamped}</div>
        <div style={{ fontSize: 9.5, color: 'var(--muted)', textTransform: 'uppercase' }}>{label}</div>
      </div>
    </div>
  );
}

export function MiniTrendSparkline({
  values,
  color = 'var(--sky)',
}: {
  values: number[];
  color?: string;
}) {
  if (!values || values.length < 2) {
    return <span style={{ color: 'var(--muted)', fontSize: 11 }}>—</span>;
  }
  const W = 88;
  const H = 24;
  const min = Math.min(...values);
  const max = Math.max(...values);
  const span = Math.max(0.01, max - min);
  const pts = values
    .map((v, i) => {
      const x = 2 + (i / (values.length - 1)) * (W - 4);
      const y = H - 3 - ((v - min) / span) * (H - 6);
      return `${x.toFixed(1)},${y.toFixed(1)}`;
    })
    .join(' ');
  return (
    <svg width={W} height={H} viewBox={`0 0 ${W} ${H}`} style={{ display: 'inline-block', verticalAlign: 'middle' }}>
      <polyline fill="none" stroke={color} strokeWidth="1.8" points={pts} />
    </svg>
  );
}

export function TickerHistorySparkline({
  symbol,
  points,
  fmtUsd,
}: {
  symbol: string;
  points: TickerPricePoint[];
  fmtUsd: (n: number | string) => string;
}) {
  const [hoverIdx, setHoverIdx] = useState<number | null>(null);
  if (!points || points.length === 0) {
    return <div style={{ color: 'var(--muted)', fontSize: 12 }}>No stored quote snapshots for {symbol} yet.</div>;
  }

  const ordered = [...points].reverse();
  const prices = ordered.map((p) => Number(p.price) || 0);
  const min = Math.min(...prices);
  const max = Math.max(...prices);
  const span = Math.max(max - min, 0.01);
  const first = prices[0] ?? 0;
  const last = prices[prices.length - 1] ?? 0;
  const up = last >= first;

  const W = 440;
  const H = 96;
  const pad = 10;
  const xOf = (i: number) => (ordered.length === 1 ? W / 2 : pad + (i / (ordered.length - 1)) * (W - pad * 2));
  const yOf = (p: number) => H - pad - ((p - min) / span) * (H - pad * 2);
  const pts = ordered.map((pt, i) => `${xOf(i).toFixed(1)},${yOf(Number(pt.price) || 0).toFixed(1)}`).join(' ');
  const activeIdx = hoverIdx !== null ? hoverIdx : ordered.length - 1;
  const activePt = ordered[activeIdx];

  return (
    <div>
      <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11.5, marginBottom: 4, flexWrap: 'wrap', gap: 6 }}>
        <span>
          <strong>{symbol}</strong> ({ordered.length} snapshots · {activePt.as_of_date})
        </span>
        <span className="tabular" style={{ color: up ? 'var(--emerald)' : 'var(--crimson)' }}>
          Selected: {fmtUsd(activePt.price)} (Range: {fmtUsd(min)} – {fmtUsd(max)})
        </span>
      </div>
      <svg
        viewBox={`0 0 ${W} ${H}`}
        style={{ width: '100%', height: 96, display: 'block', cursor: 'crosshair' }}
        onMouseLeave={() => setHoverIdx(null)}
        onMouseMove={(e) => {
          if (ordered.length < 2) return;
          const rect = e.currentTarget.getBoundingClientRect();
          const x = ((e.clientX - rect.left) / rect.width) * W;
          const frac = Math.max(0, Math.min(1, (x - pad) / (W - pad * 2)));
          setHoverIdx(Math.round(frac * (ordered.length - 1)));
        }}
        role="img"
        aria-label={`${symbol} price history sparkline`}
      >
        <polyline fill="none" stroke={up ? 'var(--emerald)' : 'var(--crimson)'} strokeWidth="2.1" points={pts} />
        <circle cx={xOf(activeIdx)} cy={yOf(Number(activePt.price) || 0)} r="3.5" fill={up ? 'var(--emerald)' : 'var(--crimson)'} />
      </svg>
    </div>
  );
}
