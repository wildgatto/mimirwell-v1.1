import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import type { BackendStatusInfo } from './BackendStatusBadge';

export type TlsMode = 'verify-full' | 'verify-ca' | 'require';

export interface DbCheckReport {
  engine: string;
  server_version: string;
  encoding: string;
  tls_active: boolean;
  can_create_temp_table: boolean;
  latency_ms: number;
}

interface DatabaseSetupWizardProps {
  onComplete?: (status: BackendStatusInfo) => void;
  onCancel?: () => void;
}

const RISKY_PATH_MARKERS = ['/mnt/', '/volumes/', '/net/', 'smb://', 'nfs://', 'dropbox', 'onedrive', 'icloud', 'google drive'];

export const DatabaseSetupWizard: React.FC<DatabaseSetupWizardProps> = ({ onComplete, onCancel }) => {
  const [step, setStep] = useState<1 | 2 | 3>(1);
  const [engine, setEngine] = useState<'sqlite' | 'postgres'>('sqlite');
  const [sqlitePath, setSqlitePath] = useState('');
  const [host, setHost] = useState('');
  const [port, setPort] = useState('5432');
  const [database, setDatabase] = useState('mimirwell');
  const [username, setUsername] = useState('mimirwell_app');
  const [password, setPassword] = useState('');
  const [tlsMode, setTlsMode] = useState<TlsMode>('verify-full');
  const [caCertPath, setCaCertPath] = useState('');
  const [timeoutSecs, setTimeoutSecs] = useState('10');
  const [testing, setTesting] = useState(false);
  const [saving, setSaving] = useState(false);
  const [report, setReport] = useState<DbCheckReport | null>(null);
  const [error, setError] = useState<string | null>(null);

  const lowerPath = sqlitePath.toLowerCase();
  const hasRiskySqlitePath =
    engine === 'sqlite' &&
    sqlitePath.trim().length > 0 &&
    RISKY_PATH_MARKERS.some((m) => lowerPath.includes(m));

  const runTest = async () => {
    setError(null);
    setReport(null);
    setTesting(true);
    try {
      const res = await invoke<DbCheckReport>('test_hosted_db_connection', {
        host: host.trim(),
        port: parseInt(port, 10) || 5432,
        database: database.trim(),
        username: username.trim(),
        password,
        tlsMode,
        caCertPath: caCertPath.trim() || null,
        connectTimeoutSecs: parseInt(timeoutSecs, 10) || 10,
      });
      setReport(res);
    } catch (e) {
      setError(typeof e === 'string' ? e : (e as Error)?.message || 'Connection test failed');
    } finally {
      setTesting(false);
    }
  };

  const saveAndConnect = async () => {
    setError(null);
    setSaving(true);
    try {
      const config =
        engine === 'sqlite'
          ? { engine: 'sqlite', path: sqlitePath.trim() || null }
          : {
              engine: 'postgres',
              host: host.trim(),
              port: parseInt(port, 10) || 5432,
              database: database.trim(),
              username: username.trim(),
              tls_mode: tlsMode,
              ca_cert_path: caCertPath.trim() || null,
              connect_timeout_secs: parseInt(timeoutSecs, 10) || 10,
            };
      const status = await invoke<BackendStatusInfo>('configure_backend', {
        config,
        password: engine === 'postgres' ? password : null,
      });
      setStep(3);
      onComplete?.(status);
    } catch (e) {
      setError(typeof e === 'string' ? e : (e as Error)?.message || 'Failed to save database configuration');
    } finally {
      setSaving(false);
    }
  };

  const stepPillStyle = (active: boolean): React.CSSProperties => ({
    padding: '5px 10px',
    borderRadius: 999,
    fontSize: 12,
    fontWeight: active ? 600 : 500,
    background: active ? 'var(--emerald-soft)' : 'var(--surface-2)',
    color: active ? 'var(--badge-strong-text)' : 'var(--muted)',
    border: `1px solid ${active ? 'var(--emerald)' : 'var(--border)'}`,
    whiteSpace: 'nowrap',
  });

  const engineCardStyle = (selected: boolean): React.CSSProperties => ({
    flex: 1,
    padding: '12px 14px',
    borderRadius: 8,
    border: `1px solid ${selected ? 'var(--emerald)' : 'var(--border-strong)'}`,
    background: selected ? 'var(--emerald-soft)' : 'var(--surface-2)',
    color: 'var(--text)',
    textAlign: 'left',
    cursor: 'pointer',
    transition: 'border-color 0.15s, background 0.15s',
  });

  const fieldLabelStyle: React.CSSProperties = {
    display: 'flex',
    flexDirection: 'column',
    gap: 5,
    fontSize: 12,
    color: 'var(--muted)',
    width: '100%',
  };

  const inputStyle: React.CSSProperties = {
    width: '100%',
    boxSizing: 'border-box',
    padding: '8px 10px',
    borderRadius: 6,
    border: '1px solid var(--input-border)',
    background: 'var(--input-bg)',
    color: 'var(--text)',
    fontSize: 13,
  };

  return (
    <div
      style={{
        position: 'fixed',
        inset: 0,
        zIndex: 1200,
        background: 'var(--backdrop)',
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        padding: 20,
      }}
      onClick={onCancel}
    >
      <div
        className="card"
        style={{
          width: 'min(520px, 94vw)',
          maxHeight: '90vh',
          overflowY: 'auto',
          padding: 24,
          background: 'var(--surface)',
          border: '1px solid var(--border-strong)',
          borderRadius: 12,
          boxShadow: 'var(--shadow-modal)',
          color: 'var(--text)',
        }}
        onClick={(e) => e.stopPropagation()}
      >
        <div className="row" style={{ gap: 10, marginBottom: 16, alignItems: 'center' }}>
          <span
            style={{
              fontSize: 11,
              fontWeight: 700,
              padding: '3px 7px',
              borderRadius: 5,
              background: 'var(--emerald-soft)',
              color: 'var(--badge-strong-text)',
              border: '1px solid var(--emerald)',
            }}
          >
            DB
          </span>
          <h2 style={{ margin: 0, fontSize: 18, color: 'var(--text-strong)' }}>Database Setup Wizard</h2>
        </div>

        <div className="row" style={{ gap: 8, marginBottom: 20, flexWrap: 'wrap' }}>
          <span style={stepPillStyle(step === 1)}>1. Choose Engine</span>
          <span style={stepPillStyle(step === 2)}>2. Test Connection</span>
          <span style={stepPillStyle(step === 3)}>3. Ready</span>
        </div>

        {step === 1 && (
          <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 12 }}>
              <button
                type="button"
                onClick={() => setEngine('sqlite')}
                style={engineCardStyle(engine === 'sqlite')}
              >
                <div style={{ fontWeight: 600, fontSize: 13.5, color: 'var(--text-strong)' }}>Local SQLite</div>
                <div style={{ fontSize: 12, color: 'var(--muted)', marginTop: 4 }}>Default, single-file, 100% offline.</div>
              </button>
              <button
                type="button"
                onClick={() => setEngine('postgres')}
                style={engineCardStyle(engine === 'postgres')}
              >
                <div style={{ fontWeight: 600, fontSize: 13.5, color: 'var(--text-strong)' }}>Hosted PostgreSQL</div>
                <div style={{ fontSize: 12, color: 'var(--muted)', marginTop: 4 }}>Multi-machine LAN or Cloud with TLS.</div>
              </button>
            </div>

            {engine === 'sqlite' ? (
              <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
                <label style={fieldLabelStyle}>
                  Custom Database Path (optional)
                  <input
                    type="text"
                    value={sqlitePath}
                    onChange={(e) => setSqlitePath(e.target.value)}
                    placeholder="Leave blank for default app-data path"
                    style={inputStyle}
                  />
                </label>
                {hasRiskySqlitePath && (
                  <div
                    style={{
                      display: 'flex',
                      alignItems: 'flex-start',
                      gap: 8,
                      fontSize: 12,
                      color: 'var(--badge-warn-text)',
                      background: 'var(--amber-soft)',
                      border: '1px solid var(--amber)',
                      borderRadius: 8,
                      padding: '8px 10px',
                    }}
                  >
                    <span style={{ fontWeight: 700, flexShrink: 0 }}>!</span>
                    <span>This path looks like a network share or cloud-sync folder. SQLite WAL files can corrupt on shared filesystems.</span>
                  </div>
                )}
              </div>
            ) : (
              <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 12 }}>
                <label style={fieldLabelStyle}>
                  Host / VIP
                  <input
                    type="text"
                    value={host}
                    onChange={(e) => setHost(e.target.value)}
                    placeholder="db.example.invalid"
                    style={inputStyle}
                  />
                </label>
                <label style={fieldLabelStyle}>
                  Port
                  <input
                    type="number"
                    value={port}
                    onChange={(e) => setPort(e.target.value)}
                    style={inputStyle}
                  />
                </label>
                <label style={fieldLabelStyle}>
                  Database
                  <input
                    type="text"
                    value={database}
                    onChange={(e) => setDatabase(e.target.value)}
                    style={inputStyle}
                  />
                </label>
                <label style={fieldLabelStyle}>
                  Username
                  <input
                    type="text"
                    value={username}
                    onChange={(e) => setUsername(e.target.value)}
                    style={inputStyle}
                  />
                </label>
                <label style={fieldLabelStyle}>
                  Password (not saved to config)
                  <input
                    type="password"
                    value={password}
                    onChange={(e) => setPassword(e.target.value)}
                    style={inputStyle}
                  />
                </label>
                <label style={fieldLabelStyle}>
                  TLS Mode
                  <select
                    value={tlsMode}
                    onChange={(e) => setTlsMode(e.target.value as TlsMode)}
                    style={inputStyle}
                  >
                    <option value="verify-full">verify-full (Recommended)</option>
                    <option value="verify-ca">verify-ca</option>
                    <option value="require">require</option>
                  </select>
                </label>
                <label style={fieldLabelStyle}>
                  Custom CA Cert Path (optional)
                  <input
                    type="text"
                    value={caCertPath}
                    onChange={(e) => setCaCertPath(e.target.value)}
                    placeholder="/etc/ssl/certs/ca.pem"
                    style={inputStyle}
                  />
                </label>
                <label style={fieldLabelStyle}>
                  Connect Timeout (sec)
                  <input
                    type="number"
                    value={timeoutSecs}
                    onChange={(e) => setTimeoutSecs(e.target.value)}
                    style={inputStyle}
                  />
                </label>
              </div>
            )}

            {error && (
              <div
                style={{
                  fontSize: 12,
                  color: 'var(--danger-text)',
                  background: 'var(--crimson-soft)',
                  border: '1px solid var(--crimson)',
                  borderRadius: 8,
                  padding: '8px 10px',
                }}
              >
                {error}
              </div>
            )}

            <div className="row" style={{ justifyContent: 'flex-end', gap: 8, paddingTop: 6 }}>
              {onCancel && (
                <button type="button" onClick={onCancel} className="btn">
                  Cancel
                </button>
              )}
              <button
                type="button"
                onClick={() => (engine === 'sqlite' ? saveAndConnect() : setStep(2))}
                disabled={saving || (engine === 'postgres' && !host.trim())}
                className="btn btn-primary"
              >
                {engine === 'sqlite' ? (saving ? 'Saving...' : 'Save & Continue') : 'Next: Test Connection'}
              </button>
            </div>
          </div>
        )}

        {step === 2 && engine === 'postgres' && (
          <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
            <div className="row" style={{ gap: 8 }}>
              <button
                type="button"
                onClick={runTest}
                disabled={testing}
                className="btn"
                style={{
                  borderColor: 'var(--sky)',
                  background: 'var(--sky-soft)',
                  color: 'var(--badge-buy-text)',
                }}
              >
                {testing ? 'Testing...' : 'Test Connection'}
              </button>
            </div>

            {report && (
              <div
                style={{
                  borderRadius: 8,
                  border: '1px solid var(--emerald)',
                  background: 'var(--emerald-soft)',
                  padding: 12,
                  fontSize: 12.5,
                  display: 'flex',
                  flexDirection: 'column',
                  gap: 4,
                }}
              >
                <div style={{ fontWeight: 600, color: 'var(--badge-strong-text)' }}>
                  ✓ Connection verified ({report.latency_ms} ms)
                </div>
                <div>Server: {report.server_version}</div>
                <div>
                  Encoding: {report.encoding}{' '}
                  {report.encoding !== 'UTF8' && (
                    <span style={{ color: 'var(--badge-warn-text)' }}>(Warning: UTF8 recommended)</span>
                  )}
                </div>
                <div>TLS Active: {report.tls_active ? 'Yes' : 'No'}</div>
                <div>Temp Table Write Check: {report.can_create_temp_table ? 'Passed' : 'Failed'}</div>
              </div>
            )}

            {error && (
              <div
                style={{
                  fontSize: 12,
                  color: 'var(--danger-text)',
                  background: 'var(--crimson-soft)',
                  border: '1px solid var(--crimson)',
                  borderRadius: 8,
                  padding: '8px 10px',
                }}
              >
                {error}
              </div>
            )}

            <div className="row" style={{ justifyContent: 'space-between', paddingTop: 6 }}>
              <button type="button" onClick={() => setStep(1)} className="btn">
                Back
              </button>
              <button
                type="button"
                onClick={saveAndConnect}
                disabled={saving}
                className="btn btn-primary"
              >
                {saving ? 'Connecting...' : 'Save & Initialize Vault'}
              </button>
            </div>
          </div>
        )}

        {step === 3 && (
          <div style={{ fontSize: 14, color: 'var(--badge-strong-text)', padding: '16px 0' }}>
            ✓ Database backend configured and ready.
          </div>
        )}
      </div>
    </div>
  );
};
