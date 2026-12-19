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

  return (
    <div className="rounded-xl border border-slate-700/80 bg-slate-900/95 p-6 text-slate-100 max-w-2xl mx-auto shadow-xl">
      <div className="flex items-center gap-2.5 mb-4">
        <span className="text-emerald-400 font-semibold text-sm">[DB]</span>
        <h2 className="text-lg font-semibold">Database Setup Wizard</h2>
      </div>

      <div className="flex gap-2 mb-6 text-xs">
        <span className={`px-2.5 py-1 rounded ${step === 1 ? 'bg-emerald-500/20 text-emerald-300 border border-emerald-500/40' : 'bg-slate-800 text-slate-400'}`}>
          1. Choose Engine
        </span>
        <span className={`px-2.5 py-1 rounded ${step === 2 ? 'bg-emerald-500/20 text-emerald-300 border border-emerald-500/40' : 'bg-slate-800 text-slate-400'}`}>
          2. Test Connection
        </span>
        <span className={`px-2.5 py-1 rounded ${step === 3 ? 'bg-emerald-500/20 text-emerald-300 border border-emerald-500/40' : 'bg-slate-800 text-slate-400'}`}>
          3. Ready
        </span>
      </div>

      {step === 1 && (
        <div className="space-y-4">
          <div className="grid grid-cols-2 gap-3">
            <button
              type="button"
              onClick={() => setEngine('sqlite')}
              className={`p-3 rounded-lg border text-left transition ${
                engine === 'sqlite'
                  ? 'border-emerald-500 bg-emerald-500/10'
                  : 'border-slate-700 bg-slate-800/50 hover:border-slate-600'
              }`}
            >
              <div className="font-medium text-sm">Local SQLite</div>
              <div className="text-xs text-slate-400 mt-1">Default, single-file, 100% offline.</div>
            </button>
            <button
              type="button"
              onClick={() => setEngine('postgres')}
              className={`p-3 rounded-lg border text-left transition ${
                engine === 'postgres'
                  ? 'border-emerald-500 bg-emerald-500/10'
                  : 'border-slate-700 bg-slate-800/50 hover:border-slate-600'
              }`}
            >
              <div className="font-medium text-sm">Hosted PostgreSQL</div>
              <div className="text-xs text-slate-400 mt-1">Multi-machine LAN or Cloud with TLS.</div>
            </button>
          </div>

          {engine === 'sqlite' ? (
            <div className="space-y-2">
              <label className="block text-xs text-slate-300">Custom Database Path (optional)</label>
              <input
                type="text"
                value={sqlitePath}
                onChange={(e) => setSqlitePath(e.target.value)}
                placeholder="Leave blank for default app-data path"
                className="w-full px-3 py-2 rounded-lg bg-slate-800 border border-slate-700 text-sm"
              />
              {hasRiskySqlitePath && (
                <div className="flex items-start gap-2 text-xs text-amber-300 bg-amber-500/10 border border-amber-500/30 rounded-lg p-2.5">
                  <span className="font-bold shrink-0">!</span>
                  <span>This path looks like a network share or cloud-sync folder. SQLite WAL files can corrupt on shared filesystems.</span>
                </div>
              )}
            </div>
          ) : (
            <div className="grid grid-cols-2 gap-3 text-sm">
              <div>
                <label className="block text-xs text-slate-300 mb-1">Host / VIP</label>
                <input
                  type="text"
                  value={host}
                  onChange={(e) => setHost(e.target.value)}
                  placeholder="db.example.invalid"
                  className="w-full px-3 py-2 rounded-lg bg-slate-800 border border-slate-700"
                />
              </div>
              <div>
                <label className="block text-xs text-slate-300 mb-1">Port</label>
                <input
                  type="number"
                  value={port}
                  onChange={(e) => setPort(e.target.value)}
                  className="w-full px-3 py-2 rounded-lg bg-slate-800 border border-slate-700"
                />
              </div>
              <div>
                <label className="block text-xs text-slate-300 mb-1">Database</label>
                <input
                  type="text"
                  value={database}
                  onChange={(e) => setDatabase(e.target.value)}
                  className="w-full px-3 py-2 rounded-lg bg-slate-800 border border-slate-700"
                />
              </div>
              <div>
                <label className="block text-xs text-slate-300 mb-1">Username</label>
                <input
                  type="text"
                  value={username}
                  onChange={(e) => setUsername(e.target.value)}
                  className="w-full px-3 py-2 rounded-lg bg-slate-800 border border-slate-700"
                />
              </div>
              <div>
                <label className="block text-xs text-slate-300 mb-1">Password (not saved to config)</label>
                <input
                  type="password"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  className="w-full px-3 py-2 rounded-lg bg-slate-800 border border-slate-700"
                />
              </div>
              <div>
                <label className="block text-xs text-slate-300 mb-1">TLS Mode</label>
                <select
                  value={tlsMode}
                  onChange={(e) => setTlsMode(e.target.value as TlsMode)}
                  className="w-full px-3 py-2 rounded-lg bg-slate-800 border border-slate-700"
                >
                  <option value="verify-full">verify-full (Recommended)</option>
                  <option value="verify-ca">verify-ca</option>
                  <option value="require">require</option>
                </select>
              </div>
              <div>
                <label className="block text-xs text-slate-300 mb-1">Custom CA Cert Path (optional)</label>
                <input
                  type="text"
                  value={caCertPath}
                  onChange={(e) => setCaCertPath(e.target.value)}
                  placeholder="/etc/ssl/certs/ca.pem"
                  className="w-full px-3 py-2 rounded-lg bg-slate-800 border border-slate-700"
                />
              </div>
              <div>
                <label className="block text-xs text-slate-300 mb-1">Connect Timeout (sec)</label>
                <input
                  type="number"
                  value={timeoutSecs}
                  onChange={(e) => setTimeoutSecs(e.target.value)}
                  className="w-full px-3 py-2 rounded-lg bg-slate-800 border border-slate-700"
                />
              </div>
            </div>
          )}

          {error && (
            <div className="text-xs text-rose-300 bg-rose-500/10 border border-rose-500/30 rounded-lg p-2.5">
              {error}
            </div>
          )}

          <div className="flex justify-end gap-2 pt-2">
            {onCancel && (
              <button
                type="button"
                onClick={onCancel}
                className="px-3 py-2 rounded-lg text-xs text-slate-300 hover:bg-slate-800"
              >
                Cancel
              </button>
            )}
            <button
              type="button"
              onClick={() => (engine === 'sqlite' ? saveAndConnect() : setStep(2))}
              disabled={saving || (engine === 'postgres' && !host.trim())}
              className="px-4 py-2 rounded-lg bg-emerald-600 hover:bg-emerald-500 disabled:opacity-50 text-xs font-medium text-white"
            >
              {engine === 'sqlite' ? (saving ? 'Saving...' : 'Save & Continue') : 'Next: Test Connection'}
            </button>
          </div>
        </div>
      )}

      {step === 2 && engine === 'postgres' && (
        <div className="space-y-4">
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={runTest}
              disabled={testing}
              className="inline-flex items-center gap-1.5 px-4 py-2 rounded-lg bg-sky-600 hover:bg-sky-500 disabled:opacity-50 text-xs font-medium text-white"
            >
              {testing ? 'Testing...' : 'Test Connection'}
            </button>
          </div>

          {report && (
            <div className="rounded-lg border border-emerald-500/30 bg-emerald-500/10 p-3 text-xs space-y-1">
              <div className="font-medium text-emerald-300 flex items-center gap-1.5">
                <span>✓</span> Connection verified ({report.latency_ms} ms)
              </div>
              <div>Server: {report.server_version}</div>
              <div>Encoding: {report.encoding} {report.encoding !== 'UTF8' && <span className="text-amber-300">(Warning: UTF8 recommended)</span>}</div>
              <div>TLS Active: {report.tls_active ? 'Yes' : 'No'}</div>
              <div>Temp Table Write Check: {report.can_create_temp_table ? 'Passed' : 'Failed'}</div>
            </div>
          )}

          {error && (
            <div className="text-xs text-rose-300 bg-rose-500/10 border border-rose-500/30 rounded-lg p-2.5">
              {error}
            </div>
          )}

          <div className="flex justify-between pt-2">
            <button
              type="button"
              onClick={() => setStep(1)}
              className="px-3 py-2 rounded-lg text-xs text-slate-300 hover:bg-slate-800"
            >
              Back
            </button>
            <button
              type="button"
              onClick={saveAndConnect}
              disabled={saving}
              className="px-4 py-2 rounded-lg bg-emerald-600 hover:bg-emerald-500 disabled:opacity-50 text-xs font-medium text-white"
            >
              {saving ? 'Connecting...' : 'Save & Initialize Vault'}
            </button>
          </div>
        </div>
      )}

      {step === 3 && (
        <div className="text-sm text-emerald-300 flex items-center gap-2 py-4">
          <span>✓</span>
          Database backend configured and ready.
        </div>
      )}
    </div>
  );
};
