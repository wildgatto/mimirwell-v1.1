import React, { useState } from 'react';
import type {
  AccountInvestmentRollup,
  CashflowForecastPoint,
  CommandCenterSummary,
  DashboardWidgetRecord,
  RecurringBill,
  SpendingWatchlistStatus,
} from '../../api';
import { getWidgetSpec, parseWidgetConfig } from './registry';
import type { ConfigFieldSchema } from './types';

interface WidgetCardProps {
  widget: DashboardWidgetRecord;
  index: number;
  total: number;
  editMode: boolean;
  summary: CommandCenterSummary;
  recurringBills: RecurringBill[];
  spendingWatchlists: SpendingWatchlistStatus[];
  forecastPts: CashflowForecastPoint[];
  rollups: AccountInvestmentRollup[];
  notify: (msg: string) => void;
  onNavigateHub?: (hub: string, tab?: string) => void;
  onMove: (idx: number, dir: -1 | 1) => void;
  onDragStart: (idx: number) => void;
  onDragOver: (e: React.DragEvent, idx: number) => void;
  onDrop: (idx: number) => void;
  isDragTarget: boolean;
  onToggleSpan: (w: DashboardWidgetRecord) => void;
  onDelete: (w: DashboardWidgetRecord) => void;
  onSaveEdit: (w: DashboardWidgetRecord, title: string, configJson: string) => Promise<void>;
}

export const WidgetCard: React.FC<WidgetCardProps> = ({
  widget,
  index,
  total,
  editMode,
  summary,
  recurringBills,
  spendingWatchlists,
  forecastPts,
  rollups,
  notify,
  onNavigateHub,
  onMove,
  onDragStart,
  onDragOver,
  onDrop,
  isDragTarget,
  onToggleSpan,
  onDelete,
  onSaveEdit,
}) => {
  const spec = getWidgetSpec(widget.widget_type);
  const mergedConfig = parseWidgetConfig(widget.config_json, spec?.defaultConfig ?? {});

  const [refreshToken, setRefreshToken] = useState(0);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [rawMode, setRawMode] = useState(false);
  const [draftTitle, setDraftTitle] = useState(widget.title);
  const [draftConfig, setDraftConfig] = useState<Record<string, any>>(mergedConfig);
  const [draftJson, setDraftJson] = useState(widget.config_json || '{}');

  const openSettings = () => {
    if (settingsOpen) {
      setSettingsOpen(false);
      return;
    }
    setDraftTitle(widget.title);
    setDraftConfig(parseWidgetConfig(widget.config_json, spec?.defaultConfig ?? {}));
    setDraftJson(widget.config_json || '{}');
    setRawMode((spec?.configSchema?.length ?? 0) === 0);
    setSettingsOpen(true);
  };

  const handleSave = async () => {
    const finalJson = rawMode ? draftJson : JSON.stringify(draftConfig);
    await onSaveEdit(widget, draftTitle.trim() || widget.title, finalJson);
    setSettingsOpen(false);
  };

  const renderField = (field: ConfigFieldSchema) => {
    const val = draftConfig[field.key];
    switch (field.type) {
      case 'select':
        return (
          <select
            value={String(val ?? '')}
            onChange={(e) => setDraftConfig((prev) => ({ ...prev, [field.key]: e.target.value }))}
            style={{ fontSize: 12 }}
          >
            {(field.options ?? []).map((opt) => (
              <option key={String(opt.value)} value={String(opt.value)}>
                {opt.label}
              </option>
            ))}
          </select>
        );
      case 'number':
        return (
          <input
            type="number"
            min={field.min}
            max={field.max}
            step={field.step ?? 1}
            value={val ?? ''}
            onChange={(e) => setDraftConfig((prev) => ({ ...prev, [field.key]: Number(e.target.value) }))}
            style={{ fontSize: 12, width: 110 }}
          />
        );
      case 'boolean':
        return (
          <input
            type="checkbox"
            checked={Boolean(val)}
            onChange={(e) => setDraftConfig((prev) => ({ ...prev, [field.key]: e.target.checked }))}
          />
        );
      case 'text':
      default:
        return (
          <input
            type="text"
            value={String(val ?? '')}
            placeholder={field.placeholder}
            onChange={(e) => setDraftConfig((prev) => ({ ...prev, [field.key]: e.target.value }))}
            style={{ fontSize: 12, width: '100%' }}
          />
        );
    }
  };

  const Body = spec?.render;

  return (
    <div
      className="card"
      draggable={editMode}
      onDragStart={() => editMode && onDragStart(index)}
      onDragOver={(e) => editMode && onDragOver(e, index)}
      onDrop={() => editMode && onDrop(index)}
      style={{
        gridColumn: widget.col_span === 2 ? 'span 2' : 'span 1',
        margin: 0,
        minWidth: 0,
        borderColor: isDragTarget ? 'var(--emerald)' : undefined,
        cursor: editMode ? 'grab' : undefined,
      }}
    >
      <div className="header-row" style={{ marginBottom: 8, gap: 6, flexWrap: 'wrap' }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: 6, minWidth: 0 }}>
          {editMode && (
            <span style={{ color: 'var(--muted)', fontSize: 13, userSelect: 'none' }} title="Drag to reorder">
              ⋮⋮
            </span>
          )}
          <h3 style={{ margin: 0, fontSize: 14, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
            {widget.title}
          </h3>
        </div>
        <div style={{ display: 'flex', gap: 4, alignItems: 'center', flexWrap: 'wrap' }}>
          {spec?.hubTarget && onNavigateHub && !editMode && (
            <button
              type="button"
              className="btn btn-sm"
              style={{ fontSize: 10.5, padding: '2px 6px' }}
              onClick={() => onNavigateHub(spec.hubTarget!.hub, spec.hubTarget!.tab)}
              title={spec.hubTarget.label}
            >
              ↗ {spec.hubTarget.label}
            </button>
          )}
          <button
            type="button"
            className="btn btn-sm"
            style={{ fontSize: 11, padding: '2px 6px' }}
            onClick={() => setRefreshToken((n) => n + 1)}
            title="Refresh widget"
          >
            ↻
          </button>
          {editMode && (
            <>
              <button
                type="button"
                className="btn btn-sm"
                disabled={index === 0}
                onClick={() => onMove(index, -1)}
                title="Move up"
              >
                ↑
              </button>
              <button
                type="button"
                className="btn btn-sm"
                disabled={index === total - 1}
                onClick={() => onMove(index, 1)}
                title="Move down"
              >
                ↓
              </button>
              <button
                type="button"
                className="btn btn-sm"
                onClick={() => onToggleSpan(widget)}
                title="Toggle width"
              >
                {widget.col_span === 2 ? '1-col' : '2-col'}
              </button>
              <button type="button" className="btn btn-sm" onClick={openSettings}>
                Edit
              </button>
              <button type="button" className="btn btn-sm" onClick={() => onDelete(widget)} title="Remove widget">
                ✕
              </button>
            </>
          )}
        </div>
      </div>

      {settingsOpen && (
        <div
          style={{
            display: 'flex',
            flexDirection: 'column',
            gap: 8,
            marginBottom: 10,
            padding: 10,
            border: '1px solid var(--border)',
            borderRadius: 6,
            background: 'var(--surface-2)',
            fontSize: 12,
          }}
        >
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 8 }}>
            <label style={{ fontWeight: 600 }}>Title</label>
            <button
              type="button"
              className="btn btn-sm"
              style={{ fontSize: 10.5, padding: '1px 6px' }}
              onClick={() => {
                if (!rawMode) {
                  setDraftJson(JSON.stringify(draftConfig, null, 2));
                } else {
                  setDraftConfig(parseWidgetConfig(draftJson, spec?.defaultConfig ?? {}));
                }
                setRawMode((v) => !v);
              }}
            >
              {rawMode ? 'Form View' : 'Raw JSON'}
            </button>
          </div>
          <input value={draftTitle} onChange={(e) => setDraftTitle(e.target.value)} placeholder="Widget title" />

          {rawMode ? (
            <textarea
              rows={3}
              value={draftJson}
              onChange={(e) => setDraftJson(e.target.value)}
              style={{ fontFamily: 'monospace', fontSize: 11 }}
            />
          ) : (
            (spec?.configSchema ?? []).map((field) => (
              <div key={field.key} style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 8 }}>
                <span>{field.label}</span>
                {renderField(field)}
              </div>
            ))
          )}

          <div style={{ display: 'flex', gap: 6 }}>
            <button type="button" className="btn btn-sm btn-primary" onClick={handleSave}>
              Save
            </button>
            <button type="button" className="btn btn-sm" onClick={() => setSettingsOpen(false)}>
              Cancel
            </button>
          </div>
        </div>
      )}

      {Body ? (
        <Body
          widget={widget}
          config={mergedConfig}
          summary={summary}
          recurringBills={recurringBills}
          spendingWatchlists={spendingWatchlists}
          forecastPts={forecastPts}
          rollups={rollups}
          refreshToken={refreshToken}
          notify={notify}
          onNavigateHub={onNavigateHub}
        />
      ) : (
        <div style={{ fontSize: 12, color: 'var(--muted)' }}>
          Unknown widget type: <code>{widget.widget_type}</code>
        </div>
      )}
    </div>
  );
};
