import React, { useEffect, useState } from 'react';
import {
  api,
  type AccountInvestmentRollup,
  type CashflowForecastPoint,
  type CommandCenterSummary,
  type DashboardRecord,
  type DashboardWidgetRecord,
  type RecurringBill,
  type SpendingWatchlistStatus,
} from '../api';
import {
  WidgetCard,
  WidgetCatalogDrawer,
  getAllWidgetSpecs,
  reorderWidgets,
  type WidgetSpec,
} from './widgets';

interface Props {
  summary: CommandCenterSummary;
  recurringBills: RecurringBill[];
  spendingWatchlists: SpendingWatchlistStatus[];
  notify: (msg: string) => void;
  onNavigateHub?: (hub: string, tab?: string) => void;
}

export interface DashboardPreset {
  id: string;
  name: string;
  description: string;
  widgetTypes: string[];
}

export const DASHBOARD_PRESETS: DashboardPreset[] = [
  {
    id: 'executive',
    name: 'Executive Overview',
    description: 'Net worth, cash runway, holdings treemap, goals, and system health.',
    widgetTypes: [
      'net_worth_trend',
      'cash_runway_curve',
      'holdings_treemap',
      'goals_sinking_rings',
      'wealth_ops_freshness',
    ],
  },
  {
    id: 'cashflow',
    name: 'Cash Flow & Budgets',
    description: 'Sankey flow, daily spend heatmap, budget pace, and subscription monitor.',
    widgetTypes: [
      'cashflow_sankey',
      'spending_heatmap',
      'budget_pace_burndown',
      'subscription_creep_monitor',
      'cash_runway_curve',
    ],
  },
  {
    id: 'portfolio',
    name: 'Portfolio & Tax Alpha',
    description: 'Holdings treemap, allocation drift, dividends, TLH radar, and watchlists.',
    widgetTypes: [
      'holdings_treemap',
      'allocation_drift',
      'tlh_wash_sale_radar',
      'dividend_calendar',
      'watchlist_sparklines',
    ],
  },
  {
    id: 'retirement',
    name: 'Retirement & FI Lab',
    description: 'Monte Carlo fan, IRS/IRMAA meter, FI dial, tax buckets, and debt race.',
    widgetTypes: [
      'monte_carlo_fan',
      'irs_irmaa_meter',
      'fi_swr_dial',
      'tax_bucket_roth_headroom',
      'debt_payoff_race',
    ],
  },
];

export const CustomDashboardPanel: React.FC<Props> = ({
  summary,
  recurringBills,
  spendingWatchlists,
  notify,
  onNavigateHub,
}) => {
  const [dashboards, setDashboards] = useState<DashboardRecord[]>([]);
  const [activeDashId, setActiveDashId] = useState<string>('');
  const [editMode, setEditMode] = useState(false);
  const [catalogOpen, setCatalogOpen] = useState(false);
  const [newDashName, setNewDashName] = useState('');
  const [forecastPts, setForecastPts] = useState<CashflowForecastPoint[]>([]);
  const [rollups, setRollups] = useState<AccountInvestmentRollup[]>([]);
  const [dragIdx, setDragIdx] = useState<number | null>(null);
  const [dragOverIdx, setDragOverIdx] = useState<number | null>(null);

  const loadDashboards = async (preferredId?: string) => {
    try {
      const list = await api.listDashboards();
      setDashboards(list);
      if (preferredId && list.some((d) => d.id === preferredId)) {
        setActiveDashId(preferredId);
      } else if (!activeDashId || !list.some((d) => d.id === activeDashId)) {
        setActiveDashId(list[0]?.id ?? '');
      }
    } catch (e) {
      notify(`Failed to load dashboards: ${e}`);
    }
  };

  useEffect(() => {
    loadDashboards();
    api.forecastCashflow(90).then(setForecastPts).catch(() => {});
    api.getInvestmentRollups().then(setRollups).catch(() => {});
  }, []);

  const activeDash = dashboards.find((d) => d.id === activeDashId) ?? dashboards[0];
  const allSpecs = getAllWidgetSpecs();

  const handleCreateDashboard = async () => {
    const clean = newDashName.trim();
    if (!clean) return;
    try {
      const id = await api.upsertDashboard(null, clean, false);
      setNewDashName('');
      await loadDashboards(id);
      setEditMode(true);
      notify(`Created dashboard "${clean}".`);
    } catch (e) {
      notify(`Create dashboard failed: ${e}`);
    }
  };

  const handleCreateFromPreset = async (preset: DashboardPreset) => {
    try {
      const id = await api.upsertDashboard(null, preset.name, false);
      const specMap = new Map(allSpecs.map((s) => [s.type, s]));
      let sortOrder = 0;
      for (const wType of preset.widgetTypes) {
        const spec = specMap.get(wType);
        if (!spec) continue;
        await api.upsertDashboardWidget({
          id: '',
          dashboard_id: id,
          widget_type: spec.type,
          title: spec.label,
          col_span: spec.defaultSpan,
          sort_order: sortOrder++,
          config_json: JSON.stringify(spec.defaultConfig ?? {}),
        });
      }
      await loadDashboards(id);
      notify(`Created "${preset.name}" with ${sortOrder} widgets.`);
    } catch (e) {
      notify(`Create preset failed: ${e}`);
    }
  };

  const handleDeleteDashboard = async () => {
    if (!activeDash || dashboards.length <= 1) return;
    try {
      await api.deleteDashboard(activeDash.id);
      await loadDashboards();
      notify(`Deleted dashboard "${activeDash.name}".`);
    } catch (e) {
      notify(`${e}`);
    }
  };

  const handleAddWidget = async (spec: WidgetSpec) => {
    if (!activeDash) return;
    try {
      await api.upsertDashboardWidget({
        id: '',
        dashboard_id: activeDash.id,
        widget_type: spec.type,
        title: spec.label,
        col_span: spec.defaultSpan,
        sort_order: activeDash.widgets.length,
        config_json: JSON.stringify(spec.defaultConfig ?? {}),
      });
      await loadDashboards(activeDash.id);
      notify(`Added "${spec.label}".`);
    } catch (e) {
      notify(`Add widget failed: ${e}`);
    }
  };

  const handleRemoveByType = async (widgetType: string) => {
    if (!activeDash) return;
    const match = activeDash.widgets.find((w) => w.widget_type === widgetType);
    if (!match) return;
    try {
      await api.deleteDashboardWidget(match.id);
      await loadDashboards(activeDash.id);
      notify('Widget removed.');
    } catch (e) {
      notify(`${e}`);
    }
  };

  const persistOrder = async (reordered: DashboardWidgetRecord[]) => {
    if (!activeDash) return;
    try {
      for (const w of reordered) {
        const orig = activeDash.widgets.find((o) => o.id === w.id);
        if (!orig || orig.sort_order !== w.sort_order) {
          await api.upsertDashboardWidget(w);
        }
      }
      await loadDashboards(activeDash.id);
    } catch (e) {
      notify(`Reorder failed: ${e}`);
    }
  };

  const handleMoveWidget = async (idx: number, dir: -1 | 1) => {
    if (!activeDash) return;
    const target = idx + dir;
    if (target < 0 || target >= activeDash.widgets.length) return;
    await persistOrder(reorderWidgets(activeDash.widgets, idx, target));
  };

  const handleDropWidget = async (toIdx: number) => {
    const fromIdx = dragIdx;
    setDragIdx(null);
    setDragOverIdx(null);
    if (!activeDash || fromIdx === null || fromIdx === toIdx) return;
    await persistOrder(reorderWidgets(activeDash.widgets, fromIdx, toIdx));
  };

  const handleToggleSpan = async (w: DashboardWidgetRecord) => {
    try {
      await api.upsertDashboardWidget({ ...w, col_span: w.col_span === 2 ? 1 : 2 });
      await loadDashboards(w.dashboard_id);
    } catch (e) {
      notify(`${e}`);
    }
  };

  const handleDeleteWidget = async (w: DashboardWidgetRecord) => {
    try {
      await api.deleteDashboardWidget(w.id);
      await loadDashboards(w.dashboard_id);
    } catch (e) {
      notify(`${e}`);
    }
  };

  const handleResetWidgets = async () => {
    if (!activeDash) return;
    try {
      await api.resetDashboardWidgets(activeDash.id);
      await loadDashboards(activeDash.id);
      notify('Dashboard reset to 8 default widgets.');
    } catch (e) {
      notify(`${e}`);
    }
  };

  const handleSaveEdit = async (w: DashboardWidgetRecord, title: string, configJson: string) => {
    try {
      await api.upsertDashboardWidget({ ...w, title, config_json: configJson });
      await loadDashboards(w.dashboard_id);
      notify('Widget updated.');
    } catch (e) {
      notify(`${e}`);
    }
  };

  return (
    <div style={{ marginBottom: 18 }}>
      <div className="card" style={{ marginBottom: 12, padding: '10px 14px' }}>
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: 8 }}>
          <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap', alignItems: 'center' }}>
            {dashboards.map((d) => (
              <button
                key={d.id}
                className={`btn btn-sm ${activeDash?.id === d.id ? 'btn-primary' : ''}`}
                onClick={() => setActiveDashId(d.id)}
              >
                {d.name}
              </button>
            ))}
          </div>
          <div style={{ display: 'flex', gap: 6, alignItems: 'center', flexWrap: 'wrap' }}>
            <input
              value={newDashName}
              onChange={(e) => setNewDashName(e.target.value)}
              placeholder="New dashboard name..."
              style={{ width: 170, fontSize: 12 }}
            />
            <button className="btn btn-sm" onClick={handleCreateDashboard}>+ Dashboard</button>
            {activeDash && (
              <button className="btn btn-sm" onClick={() => setCatalogOpen(true)}>
                + Widget Catalog
              </button>
            )}
            <button
              className={`btn btn-sm ${editMode ? 'btn-primary' : ''}`}
              onClick={() => setEditMode((v) => !v)}
            >
              {editMode ? 'Done Customizing' : 'Customize Layout'}
            </button>
          </div>
        </div>

        {editMode && activeDash && (
          <div
            style={{
              marginTop: 10,
              paddingTop: 10,
              borderTop: '1px solid var(--border)',
              display: 'flex',
              gap: 8,
              flexWrap: 'wrap',
              alignItems: 'center',
              fontSize: 12,
            }}
          >
            <button className="btn btn-sm btn-primary" onClick={() => setCatalogOpen(true)}>
              Open Widget Catalog ({allSpecs.length})
            </button>
            <button className="btn btn-sm" onClick={handleResetWidgets}>Reset 8 Defaults</button>
            {dashboards.length > 1 && (
              <button className="btn btn-sm" onClick={handleDeleteDashboard}>Delete Dashboard</button>
            )}
            <span style={{ color: 'var(--muted)', marginLeft: 'auto' }}>
              Drag cards by ⋮⋮ or use ↑/↓ to reorder
            </span>
          </div>
        )}

        {editMode && (
          <div
            style={{
              marginTop: 8,
              paddingTop: 8,
              borderTop: '1px solid var(--border)',
              display: 'flex',
              gap: 6,
              flexWrap: 'wrap',
              alignItems: 'center',
              fontSize: 11,
            }}
          >
            <span style={{ color: 'var(--muted)', fontWeight: 600 }}>1-Click Presets:</span>
            {DASHBOARD_PRESETS.map((preset) => (
              <button
                key={preset.id}
                type="button"
                className="btn btn-sm"
                title={preset.description}
                onClick={() => handleCreateFromPreset(preset)}
              >
                + {preset.name}
              </button>
            ))}
          </div>
        )}
      </div>

      {activeDash && (
        <div
          style={{
            display: 'grid',
            gridTemplateColumns: 'repeat(2, minmax(0, 1fr))',
            gap: 12,
          }}
        >
          {activeDash.widgets.map((w, idx) => (
            <WidgetCard
              key={w.id}
              widget={w}
              index={idx}
              total={activeDash.widgets.length}
              editMode={editMode}
              summary={summary}
              recurringBills={recurringBills}
              spendingWatchlists={spendingWatchlists}
              forecastPts={forecastPts}
              rollups={rollups}
              notify={notify}
              onNavigateHub={onNavigateHub}
              onMove={handleMoveWidget}
              onDragStart={(i) => setDragIdx(i)}
              onDragOver={(e, i) => {
                e.preventDefault();
                setDragOverIdx(i);
              }}
              onDrop={handleDropWidget}
              isDragTarget={dragOverIdx === idx && dragIdx !== idx}
              onToggleSpan={handleToggleSpan}
              onDelete={handleDeleteWidget}
              onSaveEdit={handleSaveEdit}
            />
          ))}
        </div>
      )}

      <WidgetCatalogDrawer
        open={catalogOpen}
        onClose={() => setCatalogOpen(false)}
        specs={allSpecs}
        activeWidgets={activeDash?.widgets ?? []}
        onAdd={handleAddWidget}
        onRemoveByType={handleRemoveByType}
      />
    </div>
  );
};
