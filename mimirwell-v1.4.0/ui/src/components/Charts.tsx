import React, { useState } from 'react';
import { YearlyProjection, TickerPricePoint } from '../api';

export interface DonutSlice {
  label: string;
  value: number;
  color?: string;
}

const PALETTE = [
  '#10b981', '#38bdf8', '#f59e0b', '#a78bfa', '#f43f5e',
  '#14b8a6', '#eab308', '#ec4899', '#6366f1', '#84cc16',
];

export const DonutChart: React.FC<{
  slices: DonutSlice[];
  centerLabel: string;
  centerValue: string;
  fmtUsd: (v: number) => string;
}> = ({ slices, centerLabel, centerValue, fmtUsd }) => {
  const [hoverIdx, setHoverIdx] = useState<number | null>(null);
  const clean = slices.filter((s) => s.value > 0);
  const total = clean.reduce((acc, s) => acc + s.value, 0);
  if (total <= 0) {
    return <div style={{ fontSize: 12, color: 'var(--muted)' }}>No positive data to chart yet.</div>;
  }

  const r = 56;
  const c = 2 * Math.PI * r;
  let offset = 0;

  return (
    <div style={{ display: 'flex', gap: 18, alignItems: 'center', flexWrap: 'wrap' }}>
      <svg viewBox="0 0 156 156" style={{ width: 156, height: 156, flexShrink: 0 }}>
        {clean.map((s, idx) => {
          const frac = s.value / total;
          const dash = Math.max(0, frac * c);
          const strokeColor = s.color ?? PALETTE[idx % PALETTE.length];
          const curOffset = offset;
          offset += dash;
          return (
            <circle
              key={s.label}
              cx="78"
              cy="78"
              r={r}
              fill="none"
              stroke={strokeColor}
              strokeWidth={hoverIdx === idx ? 22 : 18}
              strokeDasharray={`${dash} ${c - dash}`}
              strokeDashoffset={-curOffset}
              transform="rotate(-90 78 78)"
              style={{ cursor: 'pointer', transition: 'stroke-width 0.12s' }}
              onMouseEnter={() => setHoverIdx(idx)}
              onMouseLeave={() => setHoverIdx(null)}
            >
              <title>{`${s.label}: ${fmtUsd(s.value)} (${(frac * 100).toFixed(1)}%)`}</title>
            </circle>
          );
        })}
        <text x="78" y="73" textAnchor="middle" fill="var(--muted)" fontSize="10">
          {hoverIdx !== null && clean[hoverIdx] ? clean[hoverIdx].label.slice(0, 14) : centerLabel}
        </text>
        <text x="78" y="90" textAnchor="middle" fill="currentColor" fontSize="13" fontWeight="700">
          {hoverIdx !== null && clean[hoverIdx]
            ? `${((clean[hoverIdx].value / total) * 100).toFixed(1)}%`
            : centerValue}
        </text>
      </svg>
      <div style={{ display: 'flex', flexDirection: 'column', gap: 5, flex: 1, minWidth: 160 }}>
        {clean.slice(0, 8).map((s, idx) => {
          const pct = ((s.value / total) * 100).toFixed(1);
          const color = s.color ?? PALETTE[idx % PALETTE.length];
          return (
            <div
              key={s.label}
              onMouseEnter={() => setHoverIdx(idx)}
              onMouseLeave={() => setHoverIdx(null)}
              style={{
                display: 'flex',
                justifyContent: 'space-between',
                alignItems: 'center',
                fontSize: 12,
                padding: '2px 6px',
                borderRadius: 4,
                background: hoverIdx === idx ? 'rgba(56, 189, 248, 0.10)' : 'transparent',
                cursor: 'default',
              }}
            >
              <span style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
                <span style={{ width: 9, height: 9, borderRadius: 2, background: color, display: 'inline-block' }} />
                <span>{s.label}</span>
              </span>
              <span className="tabular" style={{ color: 'var(--muted)' }}>
                {fmtUsd(s.value)} ({pct}%)
              </span>
            </div>
          );
        })}
      </div>
    </div>
  );
};

export const MonteCarloConeChart: React.FC<{
  projections: YearlyProjection[];
  fmtUsd: (v: number) => string;
}> = ({ projections, fmtUsd }) => {
  const [hoverIdx, setHoverIdx] = useState<number | null>(null);
  if (!projections || projections.length < 2) {
    return <div style={{ fontSize: 12, color: 'var(--muted)' }}>Run simulation to generate trajectory.</div>;
  }

  const W = 760;
  const H = 205;
  const padL = 62;
  const padR = 16;
  const padT = 16;
  const padB = 28;
  const plotW = W - padL - padR;
  const plotH = H - padT - padB;

  const maxV = Math.max(1, ...projections.map((p) => p.p90_balance));
  const xOf = (i: number) => padL + (i / (projections.length - 1)) * plotW;
  const yOf = (v: number) => padT + plotH - (Math.max(0, v) / maxV) * plotH;

  const p90Pts = projections.map((p, i) => `${xOf(i).toFixed(1)},${yOf(p.p90_balance).toFixed(1)}`);
  const p50Pts = projections.map((p, i) => `${xOf(i).toFixed(1)},${yOf(p.p50_balance).toFixed(1)}`);
  const p10Pts = projections.map((p, i) => `${xOf(i).toFixed(1)},${yOf(p.p10_balance).toFixed(1)}`);
  const p10Rev = [...projections].reverse().map((p, idx) => {
    const i = projections.length - 1 - idx;
    return `${xOf(i).toFixed(1)},${yOf(p.p10_balance).toFixed(1)}`;
  });
  const conePoly = [...p90Pts, ...p10Rev].join(' ');

  const hovered = hoverIdx !== null ? projections[hoverIdx] : projections[projections.length - 1];

  return (
    <div>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', fontSize: 12, marginBottom: 6, flexWrap: 'wrap', gap: 8 }}>
        <div>
          <b>{hovered.year}</b> (Ages {hovered.spouse_a_age}/{hovered.spouse_b_age}) —{' '}
          <span style={{ color: '#3b82f6' }}>P90: {fmtUsd(hovered.p90_balance)}</span> ·{' '}
          <span style={{ color: '#10b981' }}>P50: {fmtUsd(hovered.p50_balance)}</span> ·{' '}
          <span style={{ color: '#f59e0b' }}>P10: {fmtUsd(hovered.p10_balance)}</span>
          {(hovered.est_rmd ?? 0) > 0 && (
            <span style={{ color: 'var(--muted)' }}> · Est. RMD: {fmtUsd(hovered.est_rmd ?? 0)}</span>
          )}
        </div>
      </div>
      <svg viewBox={`0 0 ${W} ${H}`} style={{ width: '100%', height: H, display: 'block' }}>
        {[0, 0.25, 0.5, 0.75, 1].map((frac) => {
          const y = padT + plotH * (1 - frac);
          const val = maxV * frac;
          return (
            <g key={frac}>
              <line x1={padL} y1={y} x2={W - padR} y2={y} stroke="var(--border)" strokeDasharray="3 3" />
              <text x={padL - 6} y={y + 4} textAnchor="end" fontSize="10" fill="var(--muted)">
                {val >= 1_000_000 ? `$${(val / 1_000_000).toFixed(1)}M` : `$${Math.round(val / 1000)}k`}
              </text>
            </g>
          );
        })}
        <polygon points={conePoly} fill="rgba(56, 189, 248, 0.14)" />
        <polyline fill="none" stroke="#3b82f6" strokeWidth="1.8" strokeDasharray="4 3" points={p90Pts.join(' ')} />
        <polyline fill="none" stroke="#10b981" strokeWidth="2.5" points={p50Pts.join(' ')} />
        <polyline fill="none" stroke="#f59e0b" strokeWidth="2" points={p10Pts.join(' ')} />
        {projections.map((p, i) => (
          <g key={p.year} onMouseEnter={() => setHoverIdx(i)} onMouseLeave={() => setHoverIdx(null)}>
            <rect x={xOf(i) - 8} y={padT} width={16} height={plotH} fill="transparent" style={{ cursor: 'crosshair' }} />
            {(i === 0 || i === projections.length - 1 || i === hoverIdx || i % 8 === 0) && (
              <text x={xOf(i)} y={H - 8} textAnchor="middle" fontSize="10" fill="var(--muted)">
                {p.year}
              </text>
            )}
            {hoverIdx === i && (
              <circle cx={xOf(i)} cy={yOf(p.p50_balance)} r="4" fill="#10b981" stroke="var(--surface)" strokeWidth="1.5" />
            )}
          </g>
        ))}
      </svg>
    </div>
  );
};

export const TickerHistorySparkline: React.FC<{
  symbol: string;
  points: TickerPricePoint[];
  fmtUsd: (v: string | number) => string;
}> = ({ symbol, points, fmtUsd }) => {
  const ordered = [...points].reverse();
  if (ordered.length < 2) {
    return <div style={{ fontSize: 12, color: 'var(--muted)' }}>Not enough price history points for {symbol} yet (refresh quotes over multiple days).</div>;
  }
  const vals = ordered.map((p) => Number(p.price) || 0);
  const minV = Math.min(...vals);
  const maxV = Math.max(...vals);
  const span = Math.max(0.01, maxV - minV);
  const W = 440;
  const H = 90;
  const pts = ordered
    .map((p, i) => {
      const x = 10 + (i / (ordered.length - 1)) * (W - 20);
      const y = H - 18 - (((Number(p.price) || 0) - minV) / span) * (H - 30);
      return `${x.toFixed(1)},${y.toFixed(1)}`;
    })
    .join(' ');
  const up = vals[vals.length - 1] >= vals[0];
  return (
    <div>
      <div style={{ fontSize: 12, marginBottom: 4 }}>
        <b>{symbol}</b> Price History ({ordered.length} points): Low {fmtUsd(minV)} → High {fmtUsd(maxV)}
      </div>
      <svg viewBox={`0 0 ${W} ${H}`} style={{ width: '100%', height: H, display: 'block' }}>
        <polyline fill="none" stroke={up ? '#10b981' : '#ef4444'} strokeWidth="2" points={pts} />
        <text x="10" y={H - 4} fontSize="10" fill="var(--muted)">{ordered[0].as_of_date}</text>
        <text x={W - 10} y={H - 4} textAnchor="end" fontSize="10" fill="var(--muted)">{ordered[ordered.length - 1].as_of_date}</text>
      </svg>
    </div>
  );
};
