import React from 'react';

export type ThemeId =
  | 'obsidian'
  | 'midnight-emerald'
  | 'nordic-slate'
  | 'ivory-editorial'
  | 'warm-parchment';

export type DensityId = 'cozy' | 'compact';

export interface ThemePreset {
  id: ThemeId;
  name: string;
  mode: 'Dark' | 'Light';
  description: string;
  swatches: [string, string, string, string];
}

export const THEME_PRESETS: ThemePreset[] = [
  {
    id: 'obsidian',
    name: 'Obsidian Terminal',
    mode: 'Dark',
    description: 'Deep navy slate canvas with emerald & sky telemetry highlights.',
    swatches: ['#090d16', '#111827', '#10b981', '#38bdf8'],
  },
  {
    id: 'midnight-emerald',
    name: 'Midnight Emerald',
    mode: 'Dark',
    description: 'Rich pine-black wealth studio with vivid jade and mint contrast.',
    swatches: ['#06110e', '#0c1f1a', '#34d399', '#2dd4bf'],
  },
  {
    id: 'nordic-slate',
    name: 'Nordic Slate',
    mode: 'Dark',
    description: 'Cool cobalt graphite canvas tuned for long evening ledger sessions.',
    swatches: ['#0f172a', '#182238', '#2dd4bf', '#60a5fa'],
  },
  {
    id: 'ivory-editorial',
    name: 'Ivory Editorial',
    mode: 'Light',
    description: 'Crisp institutional daylight paper with high-contrast charcoal ink.',
    swatches: ['#f6f7f9', '#ffffff', '#059669', '#0284c7'],
  },
  {
    id: 'warm-parchment',
    name: 'Warm Parchment',
    mode: 'Light',
    description: 'Gentle warm cream vellum easy on the eyes with espresso typography.',
    swatches: ['#f5efe6', '#fffdf9', '#15803d', '#b45309'],
  },
];

export function ThemeStudioModal({
  open,
  theme,
  density,
  sidebarCollapsed,
  privacyMode,
  onSelectTheme,
  onSelectDensity,
  onToggleSidebarCollapsed,
  onTogglePrivacyMode,
  onClose,
}: {
  open: boolean;
  theme: ThemeId;
  density: DensityId;
  sidebarCollapsed: boolean;
  privacyMode: boolean;
  onSelectTheme: (t: ThemeId) => void;
  onSelectDensity: (d: DensityId) => void;
  onToggleSidebarCollapsed: () => void;
  onTogglePrivacyMode: () => void;
  onClose: () => void;
}) {
  if (!open) return null;

  return (
    <div
      className="modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-label="Theme Studio & Workspace Appearance"
      onClick={onClose}
    >
      <div className="modal-dialog" onClick={(e) => e.stopPropagation()}>
        <div className="row" style={{ justifyContent: 'space-between', marginBottom: 14 }}>
          <div>
            <h2 style={{ margin: 0 }}>Theme Studio &amp; Display Preferences</h2>
            <div style={{ fontSize: 12, color: 'var(--muted)', marginTop: 2 }}>
              Changes preview live and persist locally on this workstation.
            </div>
          </div>
          <button className="btn" onClick={onClose}>Done</button>
        </div>

        <h3>Curated Color Themes</h3>
        <div className="swatch-grid" style={{ marginBottom: 18 }}>
          {THEME_PRESETS.map((p) => (
            <button
              key={p.id}
              type="button"
              className={`theme-card ${theme === p.id ? 'active' : ''}`}
              onClick={() => onSelectTheme(p.id)}
              aria-pressed={theme === p.id}
            >
              <div className="row" style={{ justifyContent: 'space-between', width: '100%' }}>
                <strong style={{ fontSize: 13 }}>{p.name}</strong>
                <span className="badge badge-hold">{p.mode}</span>
              </div>
              <div className="swatch-bar">
                {p.swatches.map((hex, i) => (
                  <span key={i} style={{ flex: 1, background: hex }} />
                ))}
              </div>
              <div style={{ fontSize: 11.5, color: 'var(--muted)', lineHeight: 1.35 }}>
                {p.description}
              </div>
            </button>
          ))}
        </div>

        <h3>Layout Density &amp; Privacy</h3>
        <div className="grid-eq">
          <div className="surface-tint" style={{ padding: 12 }}>
            <div style={{ fontSize: 12, fontWeight: 600, marginBottom: 8 }}>Table &amp; Card Density</div>
            <div className="row">
              <button
                type="button"
                className={`btn ${density === 'cozy' ? 'btn-primary' : ''}`}
                onClick={() => onSelectDensity('cozy')}
                aria-pressed={density === 'cozy'}
              >
                Cozy (Spacious)
              </button>
              <button
                type="button"
                className={`btn ${density === 'compact' ? 'btn-primary' : ''}`}
                onClick={() => onSelectDensity('compact')}
                aria-pressed={density === 'compact'}
              >
                Compact (High Density)
              </button>
            </div>
          </div>

          <div className="surface-tint" style={{ padding: 12 }}>
            <div style={{ fontSize: 12, fontWeight: 600, marginBottom: 8 }}>Navigation &amp; Screen Privacy</div>
            <div className="row">
              <button
                type="button"
                className={`btn ${sidebarCollapsed ? 'btn-primary' : ''}`}
                onClick={onToggleSidebarCollapsed}
                aria-pressed={sidebarCollapsed}
              >
                {sidebarCollapsed ? 'Expand Sidebar' : 'Collapse to Icon Rail'}
              </button>
              <button
                type="button"
                className={`btn ${privacyMode ? 'btn-primary' : ''}`}
                onClick={onTogglePrivacyMode}
                aria-pressed={privacyMode}
              >
                {privacyMode ? 'Privacy Mask: ON' : 'Privacy Mask: OFF'}
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
