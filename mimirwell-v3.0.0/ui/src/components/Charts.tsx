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

// ---------------------------------------------------------------------------
// Phase 2 Zero-Dependency Pure-SVG Chart Primitives
// ---------------------------------------------------------------------------

export interface TreemapTile {
  id: string;
  label: string;
  group?: string;
  value: number;
  deltaPct?: number;
  subtitle?: string;
}

interface LayoutRect {
  x: number;
  y: number;
  w: number;
  h: number;
  item: TreemapTile;
}

function squarifyLayout(
  items: TreemapTile[],
  x: number,
  y: number,
  w: number,
  h: number,
): LayoutRect[] {
  const positive = items.filter((it) => it.value > 0).sort((a, b) => b.value - a.value);
  if (positive.length === 0 || w <= 0 || h <= 0) return [];
  const total = positive.reduce((s, it) => s + it.value, 0);
  if (total <= 0) return [];

  const result: LayoutRect[] = [];
  let rx = x;
  let ry = y;
  let rw = w;
  let rh = h;
  let remaining = positive;
  let remTotal = total;

  while (remaining.length > 0 && rw > 0.5 && rh > 0.5) {
    const horiz = rw >= rh;
    const side = horiz ? rh : rw;
    const area = rw * rh;

    let row: TreemapTile[] = [];
    let rowSum = 0;
    let bestWorst = Infinity;
    let splitIdx = 1;

    for (let i = 0; i < remaining.length; i++) {
      const nextSum = rowSum + remaining[i].value;
      const rowFrac = nextSum / remTotal;
      const rowThickness = (rowFrac * area) / side;
      let worst = 0;
      for (let j = 0; j <= i; j++) {
        const tileLen = (remaining[j].value / nextSum) * side;
        const ratio = Math.max(tileLen / Math.max(rowThickness, 0.01), rowThickness / Math.max(tileLen, 0.01));
        if (ratio > worst) worst = ratio;
      }
      if (worst <= bestWorst || i === 0) {
        bestWorst = worst;
        rowSum = nextSum;
        splitIdx = i + 1;
      } else {
        break;
      }
    }

    row = remaining.slice(0, splitIdx);
    const rowFrac = rowSum / remTotal;
    if (horiz) {
      const colW = rw * rowFrac;
      let cy = ry;
      for (const item of row) {
        const tileH = rowSum > 0 ? (item.value / rowSum) * rh : 0;
        result.push({ x: rx, y: cy, w: colW, h: tileH, item });
        cy += tileH;
      }
      rx += colW;
      rw -= colW;
    } else {
      const rowH = rh * rowFrac;
      let cx = rx;
      for (const item of row) {
        const tileW = rowSum > 0 ? (item.value / rowSum) * rw : 0;
        result.push({ x: cx, y: ry, w: tileW, h: rowH, item });
        cx += tileW;
      }
      ry += rowH;
      rh -= rowH;
    }

    remaining = remaining.slice(splitIdx);
    remTotal -= rowSum;
  }

  return result;
}

function deltaFill(deltaPct?: number, fallbackIdx = 0): string {
  if (deltaPct === undefined || Number.isNaN(deltaPct)) {
    return PALETTE[fallbackIdx % PALETTE.length];
  }
  if (deltaPct >= 15) return '#059669';
  if (deltaPct >= 5) return '#10b981';
  if (deltaPct >= 0) return '#0d9488';
  if (deltaPct >= -5) return '#b45309';
  if (deltaPct >= -15) return '#e11d48';
  return '#be123c';
}

export function TreemapChart({
  tiles,
  fmtUsd,
  height = 240,
  onTileClick,
}: {
  tiles: TreemapTile[];
  fmtUsd: (n: number) => string;
  height?: number;
  onTileClick?: (tile: TreemapTile) => void;
}) {
  const [hoverId, setHoverId] = useState<string | null>(null);
  const valid = tiles.filter((t) => t.value > 0);
  if (valid.length === 0) {
    return (
      <div className="empty-state" style={{ padding: 20 }}>
        <p style={{ margin: 0 }}>No treemap values yet.</p>
      </div>
    );
  }

  const W = 640;
  const H = height;
  const total = valid.reduce((s, t) => s + t.value, 0);

  const groupMap = new Map<string, TreemapTile[]>();
  for (const t of valid) {
    const g = t.group || 'Holdings';
    const arr = groupMap.get(g) ?? [];
    arr.push(t);
    groupMap.set(g, arr);
  }

  const groupNodes: TreemapTile[] = Array.from(groupMap.entries()).map(([g, items]) => ({
    id: `__group__:${g}`,
    label: g,
    value: items.reduce((s, i) => s + i.value, 0),
  }));

  const groupRects = squarifyLayout(groupNodes, 0, 0, W, H);
  const activeTile = valid.find((t) => t.id === hoverId) ?? null;

  return (
    <div>
      <svg
        viewBox={`0 0 ${W} ${H}`}
        style={{ width: '100%', height, display: 'block', borderRadius: 8, overflow: 'hidden' }}
        role="img"
        aria-label="Holdings treemap chart"
      >
        {groupRects.map((gr, gIdx) => {
          const items = groupMap.get(gr.item.label) ?? [];
          const headerH = gr.h > 44 && gr.w > 64 ? 16 : 0;
          const innerRects = squarifyLayout(
            items,
            gr.x + 1,
            gr.y + headerH + 1,
            Math.max(0, gr.w - 2),
            Math.max(0, gr.h - headerH - 2),
          );
          return (
            <g key={gr.item.id}>
              <rect
                x={gr.x}
                y={gr.y}
                width={Math.max(0, gr.w)}
                height={Math.max(0, gr.h)}
                fill="var(--surface-2)"
                stroke="var(--border)"
                strokeWidth="1"
              />
              {headerH > 0 && (
                <text
                  x={gr.x + 5}
                  y={gr.y + 11.5}
                  fontSize="9.5"
                  fontWeight="700"
                  fill="var(--muted)"
                >
                  {gr.item.label.length > 22 ? `${gr.item.label.slice(0, 21)}…` : gr.item.label}
                </text>
              )}
              {innerRects.map((r, rIdx) => {
                const isHover = hoverId === r.item.id;
                const fill = deltaFill(r.item.deltaPct, gIdx + rIdx);
                const showLabel = r.w > 42 && r.h > 22;
                const showVal = r.w > 54 && r.h > 36;
                return (
                  <g
                    key={r.item.id}
                    style={{ cursor: onTileClick ? 'pointer' : 'default' }}
                    onMouseEnter={() => setHoverId(r.item.id)}
                    onMouseLeave={() => setHoverId(null)}
                    onClick={() => onTileClick?.(r.item)}
                  >
                    <rect
                      x={r.x + 0.5}
                      y={r.y + 0.5}
                      width={Math.max(0, r.w - 1)}
                      height={Math.max(0, r.h - 1)}
                      rx="3"
                      fill={fill}
                      fillOpacity={hoverId === null || isHover ? 0.88 : 0.48}
                      stroke={isHover ? 'var(--text-strong)' : 'rgba(15,23,42,0.55)'}
                      strokeWidth={isHover ? 1.8 : 0.8}
                    />
                    {showLabel && (
                      <text
                        x={r.x + 5}
                        y={r.y + 14}
                        fontSize="10.5"
                        fontWeight="700"
                        fill="#f8fafc"
                        style={{ pointerEvents: 'none' }}
                      >
                        {r.item.label.length > Math.floor(r.w / 6.5)
                          ? `${r.item.label.slice(0, Math.max(2, Math.floor(r.w / 6.5) - 1))}…`
                          : r.item.label}
                      </text>
                    )}
                    {showVal && (
                      <text
                        x={r.x + 5}
                        y={r.y + 27}
                        fontSize="9"
                        fill="rgba(248,250,252,0.88)"
                        style={{ pointerEvents: 'none' }}
                      >
                        {fmtUsd(r.item.value)}
                      </text>
                    )}
                  </g>
                );
              })}
            </g>
          );
        })}
      </svg>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', fontSize: 11.5, marginTop: 6, color: 'var(--muted)', minHeight: 18 }}>
        {activeTile ? (
          <>
            <span>
              <strong style={{ color: 'var(--text-strong)' }}>{activeTile.label}</strong>
              {activeTile.subtitle ? ` · ${activeTile.subtitle}` : ''}
            </span>
            <span className="tabular" style={{ color: 'var(--text-strong)' }}>
              {fmtUsd(activeTile.value)} ({((activeTile.value / total) * 100).toFixed(1)}%)
              {activeTile.deltaPct !== undefined && (
                <span style={{ marginLeft: 6, color: activeTile.deltaPct >= 0 ? 'var(--emerald)' : 'var(--crimson)' }}>
                  {activeTile.deltaPct >= 0 ? '+' : ''}{activeTile.deltaPct.toFixed(1)}%
                </span>
              )}
            </span>
          </>
        ) : (
          <>
            <span>Hover a tile to inspect · Click to drill down</span>
            <span className="tabular">{fmtUsd(total)}</span>
          </>
        )}
      </div>
    </div>
  );
}

export interface CalendarHeatmapDay {
  date: string;
  amount: number;
  count?: number;
}

export function CalendarHeatmapChart({
  days,
  range = '3M',
  fmtUsd,
  onDayClick,
}: {
  days: CalendarHeatmapDay[];
  range?: '3M' | '12M';
  fmtUsd: (n: number) => string;
  onDayClick?: (day: CalendarHeatmapDay) => void;
}) {
  const [hoverDay, setHoverDay] = useState<CalendarHeatmapDay | null>(null);
  if (!days || days.length === 0) {
    return (
      <div className="empty-state" style={{ padding: 20 }}>
        <p style={{ margin: 0 }}>No daily spending data yet.</p>
      </div>
    );
  }

  const totalDays = range === '12M' ? 364 : 91;
  const weeks = Math.ceil(totalDays / 7);
  const byDate = new Map<string, CalendarHeatmapDay>();
  for (const d of days) {
    byDate.set(d.date.slice(0, 10), d);
  }

  const maxAmount = Math.max(...days.map((d) => d.amount), 1);
  const anchor = new Date(
    days.map((d) => d.date.slice(0, 10)).sort().at(-1) || new Date().toISOString().slice(0, 10),
  );
  anchor.setUTCHours(0, 0, 0, 0);

  const cells: { x: number; y: number; date: string; amount: number; count: number; level: number }[] = [];
  const cellSize = range === '12M' ? 10 : 14;
  const gap = range === '12M' ? 2 : 3;

  for (let i = 0; i < weeks * 7; i++) {
    const dt = new Date(anchor.getTime() - (weeks * 7 - 1 - i) * 86_400_000);
    const iso = dt.toISOString().slice(0, 10);
    const entry = byDate.get(iso);
    const amount = entry?.amount ?? 0;
    const count = entry?.count ?? 0;
    const ratio = amount > 0 ? amount / maxAmount : 0;
    const level = amount <= 0 ? 0 : ratio < 0.25 ? 1 : ratio < 0.5 ? 2 : ratio < 0.75 ? 3 : 4;
    const col = Math.floor(i / 7);
    const row = i % 7;
    cells.push({
      x: col * (cellSize + gap),
      y: row * (cellSize + gap),
      date: iso,
      amount,
      count,
      level,
    });
  }

  const levelColors = ['var(--surface-2)', '#065f46', '#059669', '#f59e0b', '#f43f5e'];
  const W = weeks * (cellSize + gap);
  const H = 7 * (cellSize + gap);

  return (
    <div>
      <div style={{ overflowX: 'auto' }}>
        <svg
          viewBox={`0 0 ${W} ${H}`}
          style={{ width: '100%', maxHeight: 140, display: 'block' }}
          role="img"
          aria-label={`Spending calendar heatmap (${range})`}
        >
          {cells.map((c) => {
            const isHover = hoverDay?.date === c.date;
            return (
              <rect
                key={c.date}
                x={c.x}
                y={c.y}
                width={cellSize}
                height={cellSize}
                rx={2.5}
                fill={levelColors[c.level]}
                stroke={isHover ? 'var(--text-strong)' : 'rgba(15,23,42,0.35)'}
                strokeWidth={isHover ? 1.5 : 0.6}
                style={{ cursor: onDayClick ? 'pointer' : 'default' }}
                onMouseEnter={() => setHoverDay({ date: c.date, amount: c.amount, count: c.count })}
                onMouseLeave={() => setHoverDay(null)}
                onClick={() => onDayClick?.({ date: c.date, amount: c.amount, count: c.count })}
              />
            );
          })}
        </svg>
      </div>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', fontSize: 11, color: 'var(--muted)', marginTop: 6, flexWrap: 'wrap', gap: 8 }}>
        <span>
          {hoverDay ? (
            <>
              <strong style={{ color: 'var(--text-strong)' }}>{hoverDay.date}</strong>:{' '}
              <span className="tabular" style={{ color: 'var(--text-strong)' }}>{fmtUsd(hoverDay.amount)}</span>
              {hoverDay.count ? ` (${hoverDay.count} tx)` : ''}
            </>
          ) : (
            'Hover or click a day to inspect transactions'
          )}
        </span>
        <span style={{ display: 'inline-flex', alignItems: 'center', gap: 4 }}>
          <span>Less</span>
          {levelColors.map((col, idx) => (
            <span
              key={idx}
              style={{ width: 9, height: 9, borderRadius: 2, background: col, display: 'inline-block' }}
            />
          ))}
          <span>More</span>
        </span>
      </div>
    </div>
  );
}

export interface DivergingBarItem {
  label: string;
  driftPct: number;
  rebalanceUsd: number;
  actualPct?: number;
  targetPct?: number;
}

export function DivergingBarChart({
  items,
  fmtUsd,
  onBarClick,
}: {
  items: DivergingBarItem[];
  fmtUsd: (n: number) => string;
  onBarClick?: (item: DivergingBarItem) => void;
}) {
  const [hoverIdx, setHoverIdx] = useState<number | null>(null);
  if (!items || items.length === 0) {
    return (
      <div className="empty-state" style={{ padding: 20 }}>
        <p style={{ margin: 0 }}>No allocation drift data yet.</p>
      </div>
    );
  }

  const maxAbs = Math.max(...items.map((it) => Math.abs(it.driftPct)), 1);
  const rowH = 28;
  const W = 440;
  const labelW = 104;
  const rightW = 108;
  const plotW = W - labelW - rightW;
  const centerX = labelW + plotW / 2;
  const H = items.length * rowH + 16;

  return (
    <svg
      viewBox={`0 0 ${W} ${H}`}
      style={{ width: '100%', height: Math.max(H, 60), display: 'block' }}
      role="img"
      aria-label="Allocation drift diverging bar chart"
    >
      <line x1={centerX} y1={4} x2={centerX} y2={H - 8} stroke="var(--border)" strokeWidth="1.2" strokeDasharray="3 2" />
      {items.map((it, idx) => {
        const y = idx * rowH + 8;
        const barW = (Math.abs(it.driftPct) / maxAbs) * (plotW / 2 - 4);
        const over = it.driftPct >= 0;
        const x = over ? centerX : centerX - barW;
        const fill = over ? 'var(--emerald)' : 'var(--crimson)';
        const isHover = hoverIdx === idx;
        const hint = it.rebalanceUsd >= 0 ? `Buy ${fmtUsd(it.rebalanceUsd)}` : `Sell ${fmtUsd(Math.abs(it.rebalanceUsd))}`;

        return (
          <g
            key={it.label}
            style={{ cursor: onBarClick ? 'pointer' : 'default' }}
            onMouseEnter={() => setHoverIdx(idx)}
            onMouseLeave={() => setHoverIdx(null)}
            onClick={() => onBarClick?.(it)}
          >
            <text x={labelW - 6} y={y + 14} textAnchor="end" fontSize="10.5" fill={isHover ? 'var(--text-strong)' : 'var(--muted)'}>
              {it.label.length > 15 ? `${it.label.slice(0, 14)}…` : it.label}
            </text>
            <rect
              x={x}
              y={y + 4}
              width={Math.max(2, barW)}
              height={14}
              rx={3}
              fill={fill}
              fillOpacity={hoverIdx === null || isHover ? 0.9 : 0.45}
            />
            <text
              x={W - rightW + 6}
              y={y + 14}
              fontSize="9.5"
              fontWeight="600"
              fill={over ? 'var(--emerald)' : 'var(--crimson)'}
            >
              {it.driftPct >= 0 ? '+' : ''}{it.driftPct.toFixed(1)}% · {hint}
            </text>
          </g>
        );
      })}
    </svg>
  );
}

export function BulletPaceBar({
  label,
  actual,
  limit,
  paceFraction,
  fmtUsd,
}: {
  label: string;
  actual: number;
  limit: number;
  paceFraction: number;
  fmtUsd: (n: number) => string;
}) {
  const safeLimit = Math.max(limit, 1);
  const clampedPace = Math.max(0, Math.min(1, paceFraction));
  const usedFrac = Math.max(0, Math.min(1.25, actual / safeLimit));
  const barFrac = Math.min(1, usedFrac);
  const overBudget = actual > safeLimit;
  const overPace = usedFrac > clampedPace + 0.05;
  const fill = overBudget ? '#f43f5e' : overPace ? '#f59e0b' : '#10b981';

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 3 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11.5 }}>
        <span style={{ color: 'var(--text-strong)', fontWeight: 500 }}>{label}</span>
        <span className="tabular" style={{ color: overBudget ? 'var(--crimson)' : overPace ? 'var(--amber, #f59e0b)' : 'var(--muted)' }}>
          {fmtUsd(actual)} / {fmtUsd(safeLimit)} ({Math.round(usedFrac * 100)}%)
        </span>
      </div>
      <svg viewBox="0 0 320 14" style={{ width: '100%', height: 14, display: 'block' }} role="img" aria-label={`${label} budget pace bar`}>
        <rect x={0} y={2} width={320} height={10} rx={4} fill="var(--surface-2)" />
        <rect x={240} y={2} width={80} height={10} rx={3} fill="rgba(244,63,94,0.12)" />
        <rect x={0} y={2} width={Math.max(2, barFrac * 320)} height={10} rx={4} fill={fill} />
        <line
          x1={clampedPace * 320}
          y1={0}
          x2={clampedPace * 320}
          y2={14}
          stroke="var(--text-strong)"
          strokeWidth="2"
        />
      </svg>
    </div>
  );
}

export interface StackedBarSeries {
  key: string;
  label: string;
  color?: string;
}

export interface StackedBarPoint {
  label: string;
  values: Record<string, number>;
}

export function StackedBarChart({
  data,
  series,
  orientation = 'vertical',
  fmtUsd,
  height = 200,
}: {
  data: StackedBarPoint[];
  series: StackedBarSeries[];
  orientation?: 'vertical' | 'horizontal';
  fmtUsd: (n: number) => string;
  height?: number;
}) {
  const [hidden, setHidden] = useState<Set<string>>(new Set());
  const [hoverIdx, setHoverIdx] = useState<number | null>(null);

  if (!data || data.length === 0 || !series || series.length === 0) {
    return (
      <div className="empty-state" style={{ padding: 20 }}>
        <p style={{ margin: 0 }}>No stacked series data yet.</p>
      </div>
    );
  }

  const visibleSeries = series
    .map((s, idx) => ({ ...s, color: s.color || PALETTE[idx % PALETTE.length] }))
    .filter((s) => !hidden.has(s.key));

  const totals = data.map((d) =>
    visibleSeries.reduce((s, ser) => s + Math.max(0, d.values[ser.key] ?? 0), 0),
  );
  const maxVal = Math.max(...totals, 1);

  const toggleSeries = (key: string) => {
    setHidden((prev) => {
      const next = new Set(prev);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return next;
    });
  };

  const activePoint = hoverIdx !== null ? data[hoverIdx] : null;
  const W = 560;
  const H = height;
  const padL = 12;
  const padR = 12;
  const padT = 12;
  const padB = 26;

  return (
    <div>
      <div style={{ display: 'flex', gap: 10, flexWrap: 'wrap', marginBottom: 8, fontSize: 11 }}>
        {series.map((s, idx) => {
          const col = s.color || PALETTE[idx % PALETTE.length];
          const off = hidden.has(s.key);
          return (
            <button
              key={s.key}
              type="button"
              onClick={() => toggleSeries(s.key)}
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: 5,
                background: 'none',
                border: '1px solid var(--border)',
                borderRadius: 999,
                padding: '2px 8px',
                cursor: 'pointer',
                color: off ? 'var(--muted)' : 'var(--text-strong)',
                opacity: off ? 0.5 : 1,
                fontSize: 11,
              }}
            >
              <span style={{ width: 8, height: 8, borderRadius: 2, background: col, display: 'inline-block' }} />
              {s.label}
            </button>
          );
        })}
      </div>

      <svg
        viewBox={`0 0 ${W} ${H}`}
        style={{ width: '100%', height, display: 'block' }}
        role="img"
        aria-label="Stacked bar chart"
      >
        {orientation === 'vertical' ? (
          data.map((d, i) => {
            const slotW = (W - padL - padR) / data.length;
            const barW = Math.max(8, slotW * 0.66);
            const x = padL + i * slotW + (slotW - barW) / 2;
            const chartH = H - padT - padB;
            let cursorY = H - padB;
            const isHover = hoverIdx === i;

            return (
              <g
                key={d.label}
                onMouseEnter={() => setHoverIdx(i)}
                onMouseLeave={() => setHoverIdx(null)}
              >
                {visibleSeries.map((ser) => {
                  const v = Math.max(0, d.values[ser.key] ?? 0);
                  const segH = (v / maxVal) * chartH;
                  cursorY -= segH;
                  if (segH <= 0.4) return null;
                  return (
                    <rect
                      key={ser.key}
                      x={x}
                      y={cursorY}
                      width={barW}
                      height={segH}
                      rx={2}
                      fill={ser.color}
                      fillOpacity={hoverIdx === null || isHover ? 0.92 : 0.45}
                    />
                  );
                })}
                <text
                  x={x + barW / 2}
                  y={H - 8}
                  textAnchor="middle"
                  fontSize="9.5"
                  fill={isHover ? 'var(--text-strong)' : 'var(--muted)'}
                >
                  {d.label}
                </text>
              </g>
            );
          })
        ) : (
          data.map((d, i) => {
            const rowH = (H - padT - padB) / data.length;
            const barH = Math.max(8, rowH * 0.64);
            const y = padT + i * rowH + (rowH - barH) / 2;
            let cursorX = 76;
            const plotW = W - cursorX - padR;
            const isHover = hoverIdx === i;

            return (
              <g
                key={d.label}
                onMouseEnter={() => setHoverIdx(i)}
                onMouseLeave={() => setHoverIdx(null)}
              >
                <text x={70} y={y + barH / 2 + 3.5} textAnchor="end" fontSize="9.5" fill={isHover ? 'var(--text-strong)' : 'var(--muted)'}>
                  {d.label}
                </text>
                {visibleSeries.map((ser) => {
                  const v = Math.max(0, d.values[ser.key] ?? 0);
                  const segW = (v / maxVal) * plotW;
                  const rx = cursorX;
                  cursorX += segW;
                  if (segW <= 0.4) return null;
                  return (
                    <rect
                      key={ser.key}
                      x={rx}
                      y={y}
                      width={segW}
                      height={barH}
                      rx={2}
                      fill={ser.color}
                      fillOpacity={hoverIdx === null || isHover ? 0.92 : 0.45}
                    />
                  );
                })}
              </g>
            );
          })
        )}
      </svg>

      {activePoint && (
        <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11, color: 'var(--muted)', marginTop: 4, flexWrap: 'wrap', gap: 6 }}>
          <strong style={{ color: 'var(--text-strong)' }}>{activePoint.label}</strong>
          <span className="tabular" style={{ display: 'inline-flex', gap: 10 }}>
            {visibleSeries.map((ser) => (
              <span key={ser.key}>
                <span style={{ color: ser.color }}>●</span> {ser.label}: {fmtUsd(activePoint.values[ser.key] ?? 0)}
              </span>
            ))}
          </span>
        </div>
      )}
    </div>
  );
}
