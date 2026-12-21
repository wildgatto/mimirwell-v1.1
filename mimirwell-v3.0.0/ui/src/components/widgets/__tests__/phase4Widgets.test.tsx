import React from 'react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, screen, waitFor } from '@testing-library/react';
import { api, getBackendStatus } from '../../../api';
import { DASHBOARD_PRESETS } from '../../CustomDashboardPanel';
import { getWidgetSpec } from '../index';
import type { WidgetRenderProps } from '../types';

vi.mock('../../../api', () => ({
  getBackendStatus: vi.fn(),
  api: {
    forecastCashflow: vi.fn(),
    listPropertyAssets: vi.fn(),
    getAccountTree: vi.fn(),
    listPropertyMaintenance: vi.fn(),
    getPropertySummary: vi.fn(),
    listBizInvoices: vi.fn(),
    listBizBills: vi.fn(),
  },
}));

function makeProps(type: string, config: Record<string, any> = {}): WidgetRenderProps {
  return {
    widget: {
      id: `w-${type}`,
      dashboard_id: 'dash-1',
      widget_type: type,
      title: type,
      col_span: 2,
      sort_order: 0,
      config_json: JSON.stringify(config),
    },
    config,
    summary: { unreconciled_count: 3, uncategorized_count: 1 } as any,
    recurringBills: [],
    spendingWatchlists: [],
    forecastPts: [],
    rollups: [],
    refreshToken: 0,
    notify: vi.fn(),
    onNavigateHub: vi.fn(),
  };
}

describe('Phase 4 Widgets & Dashboard Presets', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    (api.forecastCashflow as any).mockResolvedValue([]);
    (api.listPropertyAssets as any).mockResolvedValue([]);
    (api.getAccountTree as any).mockResolvedValue([]);
    (api.listPropertyMaintenance as any).mockResolvedValue([]);
    (api.getPropertySummary as any).mockResolvedValue(null);
    (api.listBizInvoices as any).mockResolvedValue([]);
    (api.listBizBills as any).mockResolvedValue([]);
    (getBackendStatus as any).mockResolvedValue({
      engine: 'postgres',
      display_label: 'PostgreSQL',
      tls_active: false,
      connected: true,
    });
  });

  it('cash_runway_curve renders empty and populated states', async () => {
    const Comp = getWidgetSpec('cash_runway_curve')!.render;
    const { unmount } = render(<Comp {...makeProps('cash_runway_curve')} />);
    await waitFor(() => {
      expect(screen.getByText(/No cashflow forecast data/i)).toBeTruthy();
    });
    unmount();

    (api.forecastCashflow as any).mockResolvedValue([
      { date: '2026-12-21', projected_balance: '5000', delta: '0', note: '' },
      { date: '2026-12-28', projected_balance: '1800', delta: '-3200', note: 'Rent' },
    ]);
    render(<Comp {...makeProps('cash_runway_curve', { days: 60, dangerThreshold: 2500 })} />);
    await waitFor(() => {
      expect(screen.getByText('$1,800')).toBeTruthy();
      expect(screen.getByText(/Open 60d Forecast/i)).toBeTruthy();
    });
  });

  it('property_equity_pulse renders empty and populated states', async () => {
    const Comp = getWidgetSpec('property_equity_pulse')!.render;
    const { unmount } = render(<Comp {...makeProps('property_equity_pulse')} />);
    await waitFor(() => {
      expect(screen.getByText(/No property assets tracked/i)).toBeTruthy();
    });
    unmount();

    (api.listPropertyAssets as any).mockResolvedValue([
      { id: 'p1', name: 'Primary Home', current_value: '500000', loan_account_id: 'l1' },
    ]);
    (api.getAccountTree as any).mockResolvedValue([
      { account: { id: 'l1' }, direct_balance: '-300000', has_children: false },
    ]);
    (api.getPropertySummary as any).mockResolvedValue({
      total_gross_value: '500000',
      total_net_equity: '200000',
      total_annual_carrying_cost: '8500',
    });

    render(<Comp {...makeProps('property_equity_pulse')} />);
    await waitFor(() => {
      expect(screen.getByText('Gross Value')).toBeTruthy();
      expect(screen.getByText('$500,000')).toBeTruthy();
      expect(screen.getByText('$200,000')).toBeTruthy();
    });
  });

  it('business_pnl_aging renders empty and populated states', async () => {
    const Comp = getWidgetSpec('business_pnl_aging')!.render;
    const { unmount } = render(<Comp {...makeProps('business_pnl_aging')} />);
    await waitFor(() => {
      expect(screen.getByText(/No business invoices or AP bills/i)).toBeTruthy();
    });
    unmount();

    (api.listBizInvoices as any).mockResolvedValue([
      { id: 'inv-1', status: 'sent', due_date: '2026-12-30', total: '1200', amount_paid: '0' },
    ]);
    render(<Comp {...makeProps('business_pnl_aging')} />);
    await waitFor(() => {
      expect(screen.getByText('Current')).toBeTruthy();
      expect(screen.getByText(/AR \$1,200/)).toBeTruthy();
    });
  });

  it('wealth_ops_freshness renders live backend status and counts', async () => {
    const Comp = getWidgetSpec('wealth_ops_freshness')!.render;
    render(<Comp {...makeProps('wealth_ops_freshness')} />);
    await waitFor(() => {
      expect(screen.getByText(/DB: PostgreSQL/i)).toBeTruthy();
      expect(screen.getByText(/Unreconciled: 3/i)).toBeTruthy();
      expect(screen.getByText(/Uncategorized: 1/i)).toBeTruthy();
    });
  });

  it('defines all 4 dashboard presets with valid registered widget types', () => {
    expect(DASHBOARD_PRESETS.map((p) => p.name)).toEqual([
      'Executive Overview',
      'Cash Flow & Budgets',
      'Portfolio & Tax Alpha',
      'Retirement & FI Lab',
    ]);
    for (const preset of DASHBOARD_PRESETS) {
      expect(preset.widgetTypes.length).toBeGreaterThanOrEqual(4);
      for (const wt of preset.widgetTypes) {
        expect(getWidgetSpec(wt), `preset ${preset.id} references unknown widget ${wt}`).toBeDefined();
      }
    }
  });
});
