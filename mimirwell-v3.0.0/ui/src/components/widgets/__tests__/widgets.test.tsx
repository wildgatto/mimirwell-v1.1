import React from 'react';
import { describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/react';
import type { DashboardWidgetRecord } from '../../../api';
import {
  WidgetCatalogDrawer,
  filterWidgetCatalog,
  getAllWidgetSpecs,
  getWidgetSpec,
  parseWidgetConfig,
  reorderWidgets,
} from '../index';

function makeWidget(id: string, type: string, sort_order: number): DashboardWidgetRecord {
  return {
    id,
    dashboard_id: 'dash-1',
    widget_type: type,
    title: id,
    col_span: 1,
    sort_order,
    config_json: '{}',
  };
}

describe('Widget Registry & Config Merging', () => {
  it('registers all 10 legacy widgets and all 6 phase 1 widgets', () => {
    const legacy = [
      'net_worth_trend',
      'account_mix',
      'cashflow_forecast',
      'monthly_income_expense',
      'top_spending_categories',
      'pinned_watchlists',
      'upcoming_bills',
      'holdings_rollup',
      'action_inbox',
      'custom_notes',
    ];
    for (const id of legacy) {
      expect(getWidgetSpec(id), `legacy widget ${id} missing`).toBeDefined();
    }

    expect(getWidgetSpec('cashflow_sankey')?.defaultSpan).toBe(2);
    expect(getWidgetSpec('monte_carlo_fan')?.defaultSpan).toBe(2);
    expect(getWidgetSpec('debt_payoff_race')?.defaultSpan).toBe(2);
    expect(getWidgetSpec('irs_irmaa_meter')?.defaultSpan).toBe(2);
    expect(getWidgetSpec('fi_swr_dial')?.defaultSpan).toBe(1);
    expect(getWidgetSpec('watchlist_sparklines')?.defaultSpan).toBe(1);

    // Phase 2 widgets
    expect(getWidgetSpec('holdings_treemap')?.defaultSpan).toBe(2);
    expect(getWidgetSpec('spending_heatmap')?.defaultSpan).toBe(2);
    expect(getWidgetSpec('allocation_drift')?.defaultSpan).toBe(1);
    expect(getWidgetSpec('budget_pace_burndown')?.defaultSpan).toBe(1);
    expect(getWidgetSpec('dividend_calendar')?.defaultSpan).toBe(2);

    // Phase 3 widgets
    expect(getWidgetSpec('tlh_wash_sale_radar')?.defaultSpan).toBe(1);
    expect(getWidgetSpec('tax_bucket_roth_headroom')?.defaultSpan).toBe(1);
    expect(getWidgetSpec('goals_sinking_rings')?.defaultSpan).toBe(2);
    expect(getWidgetSpec('credit_utilization_rewards')?.defaultSpan).toBe(1);
    expect(getWidgetSpec('subscription_creep_monitor')?.defaultSpan).toBe(1);

    // Phase 4 widgets
    expect(getWidgetSpec('cash_runway_curve')?.defaultSpan).toBe(2);
    expect(getWidgetSpec('property_equity_pulse')?.defaultSpan).toBe(2);
    expect(getWidgetSpec('business_pnl_aging')?.defaultSpan).toBe(2);
    expect(getWidgetSpec('wealth_ops_freshness')?.defaultSpan).toBe(1);

    expect(getAllWidgetSpecs().length).toBe(30);
  });

  it('merges partial config_json over defaults and recovers from invalid JSON', () => {
    const defaults = { days: 30, period: '3M' };
    expect(parseWidgetConfig('{"days":60}', defaults)).toEqual({ days: 60, period: '3M' });
    expect(parseWidgetConfig('not-json', defaults)).toEqual(defaults);
    expect(parseWidgetConfig('[1,2,3]', defaults)).toEqual(defaults);
    expect(parseWidgetConfig(null, defaults)).toEqual(defaults);
    expect(parseWidgetConfig('', defaults)).toEqual(defaults);
  });
});

describe('Drag-and-drop sort_order calculation', () => {
  it('moves an item forward and reassigns sequential sort_order', () => {
    const items = [makeWidget('a', 'net_worth_trend', 0), makeWidget('b', 'account_mix', 1), makeWidget('c', 'fi_swr_dial', 2)];
    const moved = reorderWidgets(items, 0, 2);
    expect(moved.map((w) => w.id)).toEqual(['b', 'c', 'a']);
    expect(moved.map((w) => w.sort_order)).toEqual([0, 1, 2]);
  });

  it('moves an item backward without mutating input array', () => {
    const items = [makeWidget('a', 'net_worth_trend', 0), makeWidget('b', 'account_mix', 1), makeWidget('c', 'fi_swr_dial', 2)];
    const moved = reorderWidgets(items, 2, 0);
    expect(moved.map((w) => w.id)).toEqual(['c', 'a', 'b']);
    expect(moved.map((w) => w.sort_order)).toEqual([0, 1, 2]);
    expect(items.map((w) => w.id)).toEqual(['a', 'b', 'c']);
  });

  it('handles out-of-bounds indices safely', () => {
    const items = [makeWidget('a', 'net_worth_trend', 0), makeWidget('b', 'account_mix', 1)];
    const moved = reorderWidgets(items, -1, 5);
    expect(moved.map((w) => w.id)).toEqual(['a', 'b']);
    expect(moved.map((w) => w.sort_order)).toEqual([0, 1]);
  });
});

describe('WidgetCatalogDrawer filtering & actions', () => {
  it('filters catalog by category and search query', () => {
    const specs = getAllWidgetSpecs();
    const retirement = filterWidgetCatalog(specs, '', 'retirement');
    expect(retirement.map((s) => s.type)).toEqual(
      expect.arrayContaining(['monte_carlo_fan', 'irs_irmaa_meter']),
    );
    const byQuery = filterWidgetCatalog(specs, 'sankey', 'all');
    expect(byQuery.map((s) => s.type)).toEqual(['cashflow_sankey']);
  });

  it('shows Added badge and fires onAdd / onRemoveByType', () => {
    const specs = getAllWidgetSpecs();
    const onAdd = vi.fn();
    const onRemoveByType = vi.fn();
    render(
      <WidgetCatalogDrawer
        open={true}
        onClose={() => {}}
        specs={specs}
        activeWidgets={[makeWidget('w1', 'cashflow_sankey', 0)]}
        onAdd={onAdd}
        onRemoveByType={onRemoveByType}
      />,
    );

    expect(screen.getByText('Added')).toBeTruthy();
    const search = screen.getByPlaceholderText('Search widgets...');
    fireEvent.change(search, { target: { value: 'sankey' } });
    fireEvent.click(screen.getByRole('button', { name: 'Remove' }));
    expect(onRemoveByType).toHaveBeenCalledWith('cashflow_sankey');

    fireEvent.change(search, { target: { value: 'fi & swr' } });
    fireEvent.click(screen.getByRole('button', { name: '+ Add' }));
    expect(onAdd).toHaveBeenCalledWith(expect.objectContaining({ type: 'fi_swr_dial', defaultSpan: 1 }));
  });
});
