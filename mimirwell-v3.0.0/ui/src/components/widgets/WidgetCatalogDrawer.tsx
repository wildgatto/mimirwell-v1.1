import React, { useMemo, useState } from 'react';
import type { DashboardWidgetRecord } from '../../api';
import { filterWidgetCatalog } from './registry';
import { WIDGET_CATEGORY_LABELS, type WidgetCategory, type WidgetSpec } from './types';

interface WidgetCatalogDrawerProps {
  open: boolean;
  onClose: () => void;
  specs: WidgetSpec[];
  activeWidgets: DashboardWidgetRecord[];
  onAdd: (spec: WidgetSpec) => void;
  onRemoveByType: (widgetType: string) => void;
}

export const WidgetCatalogDrawer: React.FC<WidgetCatalogDrawerProps> = ({
  open,
  onClose,
  specs,
  activeWidgets,
  onAdd,
  onRemoveByType,
}) => {
  const [query, setQuery] = useState('');
  const [category, setCategory] = useState<WidgetCategory | 'all'>('all');

  const addedTypes = useMemo(() => new Set(activeWidgets.map((w) => w.widget_type)), [activeWidgets]);
  const filtered = useMemo(
    () => filterWidgetCatalog(specs, query, category),
    [specs, query, category],
  );

  if (!open) return null;

  const categories: (WidgetCategory | 'all')[] = [
    'all',
    'cashflow',
    'portfolio',
    'retirement',
    'goals_debt',
    'property_biz',
    'ops_notes',
  ];

  return (
    <div
      role="dialog"
      aria-label="Widget Catalog"
      style={{
        position: 'fixed',
        inset: 0,
        background: 'rgba(0, 0, 0, 0.45)',
        display: 'flex',
        justifyContent: 'flex-end',
        zIndex: 900,
      }}
      onClick={onClose}
    >
      <div
        className="card"
        style={{
          width: 'min(520px, 95vw)',
          height: '100vh',
          margin: 0,
          borderRadius: 0,
          display: 'flex',
          flexDirection: 'column',
          gap: 10,
          overflow: 'hidden',
        }}
        onClick={(e) => e.stopPropagation()}
      >
        <div className="row" style={{ justifyContent: 'space-between' }}>
          <h3 style={{ margin: 0 }}>Widget Catalog ({filtered.length})</h3>
          <button type="button" className="btn btn-sm" onClick={onClose}>
            ✕ Close
          </button>
        </div>

        <input
          type="search"
          placeholder="Search widgets..."
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          style={{ fontSize: 13 }}
        />

        <div style={{ display: 'flex', gap: 4, flexWrap: 'wrap' }}>
          {categories.map((cat) => (
            <button
              key={cat}
              type="button"
              className={`btn btn-sm ${category === cat ? 'btn-primary' : ''}`}
              style={{ fontSize: 11 }}
              onClick={() => setCategory(cat)}
            >
              {cat === 'all' ? 'All' : WIDGET_CATEGORY_LABELS[cat]}
            </button>
          ))}
        </div>

        <div style={{ overflowY: 'auto', flex: 1, display: 'flex', flexDirection: 'column', gap: 8, paddingRight: 4 }}>
          {filtered.length === 0 ? (
            <div style={{ fontSize: 12, color: 'var(--muted)', padding: 12 }}>
              No widgets match your search.
            </div>
          ) : (
            filtered.map((spec) => {
              const isAdded = addedTypes.has(spec.type);
              return (
                <div
                  key={spec.type}
                  style={{
                    border: '1px solid var(--border)',
                    borderRadius: 8,
                    padding: 10,
                    display: 'flex',
                    justifyContent: 'space-between',
                    alignItems: 'center',
                    gap: 10,
                  }}
                >
                  <div style={{ minWidth: 0 }}>
                    <div style={{ display: 'flex', alignItems: 'center', gap: 6, flexWrap: 'wrap' }}>
                      <strong style={{ fontSize: 13 }}>{spec.label}</strong>
                      <span className="badge" style={{ fontSize: 10 }}>
                        {WIDGET_CATEGORY_LABELS[spec.category]}
                      </span>
                      <span style={{ fontSize: 10.5, color: 'var(--muted)' }}>
                        {spec.defaultSpan === 2 ? 'Full' : 'Half'}
                      </span>
                      {isAdded && (
                        <span className="badge badge-strong" style={{ fontSize: 10 }}>
                          Added
                        </span>
                      )}
                    </div>
                    <div style={{ fontSize: 11.5, color: 'var(--muted)', marginTop: 2 }}>
                      {spec.description}
                    </div>
                  </div>
                  <div style={{ flexShrink: 0 }}>
                    {isAdded ? (
                      <button
                        type="button"
                        className="btn btn-sm"
                        onClick={() => onRemoveByType(spec.type)}
                      >
                        Remove
                      </button>
                    ) : (
                      <button
                        type="button"
                        className="btn btn-sm btn-primary"
                        onClick={() => onAdd(spec)}
                      >
                        + Add
                      </button>
                    )}
                  </div>
                </div>
              );
            })
          )}
        </div>
      </div>
    </div>
  );
};
