import React from 'react';
import { describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/react';
import {
  BulletPaceBar,
  CalendarHeatmapChart,
  DivergingBarChart,
  StackedBarChart,
  TreemapChart,
} from '../Charts';

const fmtUsd = (n: number) => `$${Math.round(n).toLocaleString('en-US')}`;

describe('TreemapChart', () => {
  it('renders empty state when tiles are empty', () => {
    render(<TreemapChart tiles={[]} fmtUsd={fmtUsd} />);
    expect(screen.getByText('No treemap values yet.')).toBeTruthy();
  });

  it('renders tiles, updates footer on hover, and fires onTileClick', () => {
    const onTileClick = vi.fn();
    const { container } = render(
      <TreemapChart
        tiles={[
          { id: '1', label: 'VTI', group: 'Taxable', value: 10000, deltaPct: 12.5, subtitle: 'US Total' },
          { id: '2', label: 'BND', group: 'IRA', value: 5000, deltaPct: -2.1, subtitle: 'Bonds' },
        ]}
        fmtUsd={fmtUsd}
        onTileClick={onTileClick}
      />,
    );
    const tileGroup = container.querySelector('g[style*="pointer"]');
    expect(tileGroup).toBeTruthy();
    fireEvent.mouseEnter(tileGroup!);
    expect(screen.getAllByText('VTI').length).toBeGreaterThanOrEqual(2);
    expect(screen.getByText(/\+12\.5%/)).toBeTruthy();
    fireEvent.click(tileGroup!);
    expect(onTileClick).toHaveBeenCalledWith(expect.objectContaining({ id: '1', label: 'VTI' }));
  });
});

describe('CalendarHeatmapChart', () => {
  it('renders empty state when days are empty', () => {
    render(<CalendarHeatmapChart days={[]} fmtUsd={fmtUsd} />);
    expect(screen.getByText('No daily spending data yet.')).toBeTruthy();
  });

  it('renders grid, shows hovered date tooltip, and fires onDayClick', () => {
    const onDayClick = vi.fn();
    const { container } = render(
      <CalendarHeatmapChart
        days={[
          { date: '2026-12-20', amount: 145, count: 3 },
          { date: '2026-12-19', amount: 40, count: 1 },
        ]}
        range="3M"
        fmtUsd={fmtUsd}
        onDayClick={onDayClick}
      />,
    );
    const rects = container.querySelectorAll('svg rect');
    expect(rects.length).toBeGreaterThanOrEqual(91);
    const lastRect = rects[rects.length - 1];
    fireEvent.mouseEnter(lastRect);
    expect(screen.getByText('2026-12-20')).toBeTruthy();
    fireEvent.click(lastRect);
    expect(onDayClick).toHaveBeenCalledWith(expect.objectContaining({ date: '2026-12-20', amount: 145 }));
  });
});

describe('DivergingBarChart', () => {
  it('renders empty state when items are empty', () => {
    render(<DivergingBarChart items={[]} fmtUsd={fmtUsd} />);
    expect(screen.getByText('No allocation drift data yet.')).toBeTruthy();
  });

  it('renders overweight/underweight labels and fires onBarClick', () => {
    const onBarClick = vi.fn();
    render(
      <DivergingBarChart
        items={[
          { label: 'US Equity', driftPct: 4.2, rebalanceUsd: -4200 },
          { label: 'Bonds', driftPct: -4.2, rebalanceUsd: 4200 },
        ]}
        fmtUsd={fmtUsd}
        onBarClick={onBarClick}
      />,
    );
    const label = screen.getByText('US Equity');
    expect(label).toBeTruthy();
    expect(screen.getByText(/Sell \$4,200/)).toBeTruthy();
    expect(screen.getByText(/Buy \$4,200/)).toBeTruthy();
    fireEvent.click(label.parentElement!);
    expect(onBarClick).toHaveBeenCalledWith(expect.objectContaining({ label: 'US Equity' }));
  });
});

describe('BulletPaceBar', () => {
  it('renders label, spend ratio, and pace marker SVG line', () => {
    const { container } = render(
      <BulletPaceBar label="Dining" actual={320} limit={400} paceFraction={0.5} fmtUsd={fmtUsd} />,
    );
    expect(screen.getByText('Dining')).toBeTruthy();
    expect(screen.getByText('$320 / $400 (80%)')).toBeTruthy();
    const line = container.querySelector('svg line');
    expect(line).toBeTruthy();
    expect(line!.getAttribute('x1')).toBe('160');
  });
});

describe('StackedBarChart', () => {
  it('renders empty state when data is empty', () => {
    render(<StackedBarChart data={[]} series={[]} fmtUsd={fmtUsd} />);
    expect(screen.getByText('No stacked series data yet.')).toBeTruthy();
  });

  it('toggles legend series and shows hover breakdown', () => {
    const { container } = render(
      <StackedBarChart
        data={[
          { label: 'Jan', values: { received: 120, projected: 0 } },
          { label: 'Feb', values: { received: 0, projected: 180 } },
        ]}
        series={[
          { key: 'received', label: 'Received', color: '#10b981' },
          { key: 'projected', label: 'Projected', color: '#38bdf8' },
        ]}
        fmtUsd={fmtUsd}
      />,
    );
    const firstBarGroup = container.querySelector('svg g');
    expect(firstBarGroup).toBeTruthy();
    fireEvent.mouseEnter(firstBarGroup!);
    expect(screen.getByText(/Received: \$120/)).toBeTruthy();

    fireEvent.click(screen.getByRole('button', { name: /Projected/ }));
    expect(screen.getByText(/Received: \$120/)).toBeTruthy();
  });
});
