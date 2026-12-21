import type React from 'react';
import type {
  AccountInvestmentRollup,
  CashflowForecastPoint,
  CommandCenterSummary,
  DashboardWidgetRecord,
  RecurringBill,
  SpendingWatchlistStatus,
} from '../../api';

export type WidgetCategory =
  | 'cashflow'
  | 'portfolio'
  | 'retirement'
  | 'goals_debt'
  | 'property_biz'
  | 'ops_notes';

export const WIDGET_CATEGORY_LABELS: Record<WidgetCategory, string> = {
  cashflow: 'Cash & Flow',
  portfolio: 'Portfolio',
  retirement: 'Retirement & Tax',
  goals_debt: 'Goals & Debt',
  property_biz: 'Property & Biz',
  ops_notes: 'Ops & Notes',
};

export interface ConfigFieldSchema {
  key: string;
  label: string;
  type: 'select' | 'number' | 'boolean' | 'text';
  options?: { value: string | number; label: string }[];
  min?: number;
  max?: number;
  step?: number;
  placeholder?: string;
}

export interface WidgetRenderProps {
  widget: DashboardWidgetRecord;
  config: Record<string, any>;
  summary: CommandCenterSummary;
  recurringBills: RecurringBill[];
  spendingWatchlists: SpendingWatchlistStatus[];
  forecastPts: CashflowForecastPoint[];
  rollups: AccountInvestmentRollup[];
  refreshToken: number;
  notify: (msg: string) => void;
  onNavigateHub?: (hub: string, tab?: string) => void;
}

export interface WidgetSpec {
  type: string;
  label: string;
  description: string;
  category: WidgetCategory;
  defaultSpan: 1 | 2;
  defaultConfig: Record<string, any>;
  configSchema: ConfigFieldSchema[];
  hubTarget?: { hub: string; tab?: string; label: string };
  render: React.ComponentType<WidgetRenderProps>;
}
