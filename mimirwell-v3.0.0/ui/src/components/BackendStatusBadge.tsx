import React from 'react';

export interface BackendStatusInfo {
  engine: string;
  display_label: string;
  host?: string | null;
  port?: number | null;
  database?: string | null;
  path?: string | null;
  tls_active: boolean;
  connected: boolean;
  is_first_run?: boolean;
  warning?: string | null;
}

interface BackendStatusBadgeProps {
  status: BackendStatusInfo | null;
  onClick?: () => void;
}

export const BackendStatusBadge: React.FC<BackendStatusBadgeProps> = ({ status, onClick }) => {
  const label = status?.display_label || 'Local SQLite';
  const isPg = status?.engine === 'postgres';
  const connected = status?.connected ?? true;

  return (
    <button
      type="button"
      onClick={onClick}
      title={status?.warning || `${label}${isPg ? (status?.tls_active ? ' (TLS active)' : ' (No TLS)') : ''}`}
      style={{
        display: 'inline-flex',
        alignItems: 'center',
        gap: 6,
        padding: '4px 10px',
        borderRadius: 999,
        fontSize: 12,
        fontWeight: 500,
        border: '1px solid var(--border-strong)',
        background: 'var(--surface-2)',
        color: 'var(--text)',
        cursor: onClick ? 'pointer' : 'default',
        whiteSpace: 'nowrap',
      }}
    >
      <span
        style={{
          width: 7,
          height: 7,
          borderRadius: '50%',
          background: connected ? 'var(--emerald)' : 'var(--amber)',
          flexShrink: 0,
        }}
      />
      <span style={{ color: 'var(--muted)' }} aria-hidden="true">DB</span>
      <span>{label}</span>
      {isPg && status?.tls_active && (
        <span style={{ color: 'var(--badge-strong-text)', fontWeight: 600 }} aria-label="TLS active" title="TLS active">
          TLS
        </span>
      )}
      {status?.warning && (
        <span style={{ color: 'var(--badge-warn-text)', fontWeight: 700 }} aria-label="Path warning" title={status.warning}>
          !
        </span>
      )}
    </button>
  );
};
