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
      className="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full text-xs font-medium border border-slate-700/70 bg-slate-900/70 text-slate-300 hover:bg-slate-800/80 transition-colors"
    >
      <span
        className={`w-1.5 h-1.5 rounded-full ${connected ? 'bg-emerald-400' : 'bg-amber-400'}`}
      />
      <span className="text-slate-400" aria-hidden="true">DB</span>
      <span>{label}</span>
      {isPg && status?.tls_active && (
        <span className="text-emerald-400" aria-label="TLS active" title="TLS active">TLS</span>
      )}
      {status?.warning && (
        <span className="text-amber-400" aria-label="Path warning" title={status.warning}>!</span>
      )}
    </button>
  );
};
