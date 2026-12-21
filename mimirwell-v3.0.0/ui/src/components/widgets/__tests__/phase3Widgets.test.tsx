import React from 'react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, screen, waitFor } from '@testing-library/react';
import { api } from '../../../api';
import { getWidgetSpec } from '../index';
import type { WidgetRenderProps } from '../types';

vi.mock('../../../api', () => ({
  api: {
    findTlhOpportunities: vi.fn(),
    listLotDisposals: vi.fn(),
    getQsbsAndWashSaleSummary: vi.fn(),
    getAccountTree: vi.fn(),
    analyzeTaxAlpha: vi.fn(),
    listGoals: vi.fn(),
    listSinkingFunds: vi.fn(),
    evaluateCreditCardRoi: vi.fn(),
    evaluateSweepRules: vi.fn(),
    listSubscriptionTrackers: vi.fn(),
    listRecurringBills: vi.fn(),
    detectSubscriptionPriceHikes: vi.fn(),
  },
}));

function makeProps(type: string, config: Record<string, any> = {}): WidgetRenderProps {
  return {
    widget: {
      id: `w-${type}`,
      dashboard_id: 'dash-1',
      widget_type: type,
      title: type,
      col_span: 1,
      sort_order: 0,
      config_json: JSON.stringify(config),
    },
    config,
    summary: {} as any,
    recurringBills: [],
    spendingWatchlists: [],
    forecastPts: [],
    rollups: [],
    refreshToken: 0,
    notify: vi.fn(),
    onNavigateHub: vi.fn(),
  };
}

describe('Phase 3 Widgets', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    (api.findTlhOpportunities as any).mockResolvedValue([]);
    (api.listLotDisposals as any).mockResolvedValue([]);
    (api.getQsbsAndWashSaleSummary as any).mockResolvedValue(null);
    (api.getAccountTree as any).mockResolvedValue([]);
    (api.analyzeTaxAlpha as any).mockResolvedValue({ roth_conversion_headroom: 0 });
    (api.listGoals as any).mockResolvedValue([]);
    (api.listSinkingFunds as any).mockResolvedValue([]);
    (api.evaluateCreditCardRoi as any).mockResolvedValue([]);
    (api.evaluateSweepRules as any).mockResolvedValue([]);
    (api.listSubscriptionTrackers as any).mockResolvedValue([]);
    (api.listRecurringBills as any).mockResolvedValue([]);
    (api.detectSubscriptionPriceHikes as any).mockResolvedValue([]);
  });

  it('tlh_wash_sale_radar renders empty and populated states', async () => {
    const Comp = getWidgetSpec('tlh_wash_sale_radar')!.render;
    const { unmount } = render(<Comp {...makeProps('tlh_wash_sale_radar')} />);
    await waitFor(() => {
      expect(screen.getByText(/No tax-loss harvest candidates/i)).toBeTruthy();
    });
    unmount();

    const recentDate = new Date(Date.now() - 5 * 86400000).toISOString().slice(0, 10);
    (api.findTlhOpportunities as any).mockResolvedValue([
      {
        lot_id: 'lot-1',
        account_id: 'a1',
        account_name: 'Taxable Brokerage',
        ticker: 'VTI',
        acquired_date: '2025-01-10',
        remaining_shares: '10',
        unrealized_loss: '1250',
        est_tax_savings: '300',
        is_long_term: true,
        wash_sale_conflict: false,
        wash_sale_reason: '',
        replacement_etfs: ['ITOT'],
      },
    ]);
    (api.listLotDisposals as any).mockResolvedValue([
      {
        id: 'disp-1',
        account_id: 'a1',
        account_name: 'Taxable Brokerage',
        ticker: 'VXUS',
        disposed_date: recentDate,
        shares: '5',
        proceeds: '250',
        cost_basis: '400',
        realized_gain: '-150',
        is_long_term: false,
      },
    ]);

    render(<Comp {...makeProps('tlh_wash_sale_radar')} />);
    await waitFor(() => {
      expect(screen.getByText('VTI')).toBeTruthy();
      expect(screen.getByText('VXUS')).toBeTruthy();
      expect(screen.getByText(/25d left/)).toBeTruthy();
    });
  });

  it('tax_bucket_roth_headroom renders headroom and tax bucket mix', async () => {
    const Comp = getWidgetSpec('tax_bucket_roth_headroom')!.render;
    (api.getAccountTree as any).mockResolvedValue([
      { account: { id: '1', name: 'Brokerage', account_type: 'Asset', tax_bucket: 'taxable' }, direct_balance: '50000', has_children: false },
      { account: { id: '2', name: '401k', account_type: 'Asset', tax_bucket: 'tax_deferred' }, direct_balance: '150000', has_children: false },
      { account: { id: '3', name: 'Roth IRA', account_type: 'Asset', tax_bucket: 'roth' }, direct_balance: '40000', has_children: false },
    ]);
    (api.analyzeTaxAlpha as any).mockResolvedValue({ roth_conversion_headroom: 22500 });

    render(<Comp {...makeProps('tax_bucket_roth_headroom', { taxYear: 2026 })} />);
    await waitFor(() => {
      expect(screen.getByText(/2026 Roth Conversion Headroom/i)).toBeTruthy();
      expect(screen.getByText('$22,500')).toBeTruthy();
    });
  });

  it('goals_sinking_rings renders empty and populated states', async () => {
    const Comp = getWidgetSpec('goals_sinking_rings')!.render;
    const { unmount } = render(<Comp {...makeProps('goals_sinking_rings')} />);
    await waitFor(() => {
      expect(screen.getByText(/No active savings goals/i)).toBeTruthy();
    });
    unmount();

    (api.listGoals as any).mockResolvedValue([
      {
        id: 'g1',
        name: 'Emergency Fund',
        category: 'Safety',
        target_amount: '20000',
        current_amount: '15000',
        target_date: '2027-06-01',
        priority: 1,
        progress_pct: 75,
        monthly_needed: '500',
      },
    ]);
    (api.listSinkingFunds as any).mockResolvedValue([
      {
        id: 'f1',
        name: 'Car Maintenance',
        target_amount: '2000',
        current_saved: '1000',
        target_date: '2027-03-01',
        monthly_set_aside: '100',
        months_remaining: 10,
        category: 'Auto',
      },
    ]);

    render(<Comp {...makeProps('goals_sinking_rings')} />);
    await waitFor(() => {
      expect(screen.getByText('Emergency Fund')).toBeTruthy();
      expect(screen.getByText('Car Maintenance')).toBeTruthy();
    });
  });

  it('credit_utilization_rewards renders empty and populated states', async () => {
    const Comp = getWidgetSpec('credit_utilization_rewards')!.render;
    const { unmount } = render(<Comp {...makeProps('credit_utilization_rewards')} />);
    await waitFor(() => {
      expect(screen.getByText(/No credit card profiles/i)).toBeTruthy();
    });
    unmount();

    (api.evaluateCreditCardRoi as any).mockResolvedValue([
      {
        profile: { id: 'c1', account_id: 'a-cc', card_name: 'Sapphire Reserve' },
        net_annual_value: '420',
      },
    ]);
    (api.getAccountTree as any).mockResolvedValue([{ account: { id: 'a-cc' }, direct_balance: '-1500', has_children: false }]);
    (api.evaluateSweepRules as any).mockResolvedValue([
      { rule: { id: 's1', active: true }, ready_to_sweep: true },
    ]);

    render(<Comp {...makeProps('credit_utilization_rewards')} />);
    await waitFor(() => {
      expect(screen.getByText(/Sapphire Reserve/i)).toBeTruthy();
      expect(screen.getByText(/1 ready to execute/i)).toBeTruthy();
    });
  });

  it('subscription_creep_monitor renders empty and populated states', async () => {
    const Comp = getWidgetSpec('subscription_creep_monitor')!.render;
    const { unmount } = render(<Comp {...makeProps('subscription_creep_monitor')} />);
    await waitFor(() => {
      expect(screen.getByText(/No tracked subscriptions/i)).toBeTruthy();
    });
    unmount();

    const soon = new Date(Date.now() + 3 * 86400000).toISOString().slice(0, 10);
    (api.listSubscriptionTrackers as any).mockResolvedValue([
      {
        id: 'sub-1',
        name: 'Cloud Storage',
        amount: '12',
        cadence_days: 30,
        next_renewal_date: soon,
        status: 'active',
        cancel_url: '',
        notes: '',
        last_price: '10',
      },
    ]);

    render(<Comp {...makeProps('subscription_creep_monitor')} />);
    await waitFor(() => {
      expect(screen.getByText('Monthly Total')).toBeTruthy();
      expect(screen.getByText('Price Increase Flags')).toBeTruthy();
      expect(screen.getAllByText('Cloud Storage').length).toBeGreaterThanOrEqual(1);
    });
  });
});
