import React, { useEffect, useState } from 'react';
import { api, AiConfig, AiTestResult } from '../api';

const PROVIDER_DEFAULTS: Record<string, { base_url: string; model: string; needsKey: boolean }> = {
  ollama: { base_url: 'http://localhost:11434', model: 'qwen3:8b', needsKey: false },
  openai: { base_url: 'https://api.openai.com', model: 'gpt-4o-mini', needsKey: true },
  anthropic: { base_url: 'https://api.anthropic.com', model: 'claude-sonnet-4-5', needsKey: true },
  gemini: { base_url: 'https://generativelanguage.googleapis.com', model: 'gemini-2.5-flash', needsKey: true },
};

const EMPTY_CFG: AiConfig = {
  enabled: false,
  provider: 'ollama',
  base_url: 'http://localhost:11434',
  model: 'qwen3:8b',
  api_key: '',
  timeout_secs: 45,
  allow_auto_create_accounts: false,
};

export const AiSettingsPanel: React.FC<{ notify: (msg: string) => void }> = ({ notify }) => {
  const [cfg, setCfg] = useState<AiConfig>(EMPTY_CFG);
  const [savedJson, setSavedJson] = useState<string>(JSON.stringify(EMPTY_CFG));
  const [models, setModels] = useState<string[]>([]);
  const [testing, setTesting] = useState(false);
  const [fetchingModels, setFetchingModels] = useState(false);
  const [saving, setSaving] = useState(false);
  const [testResult, setTestResult] = useState<AiTestResult | null>(null);

  useEffect(() => {
    api
      .getAiConfig()
      .then((loaded) => {
        setCfg(loaded);
        setSavedJson(JSON.stringify(loaded));
      })
      .catch((e) => {
        notify(`Could not load saved AI settings: ${e}`);
      });
  }, [notify]);

  const isDirty = JSON.stringify(cfg) !== savedJson;

  const persistConfig = async (nextCfg: AiConfig, silent = false) => {
    await api.saveAiConfig(nextCfg);
    const verified = await api.getAiConfig();
    setCfg(verified);
    setSavedJson(JSON.stringify(verified));
    if (!silent) {
      notify('AI configuration saved to vault.');
    }
    return verified;
  };

  const handleProviderChange = (provider: string) => {
    const def = PROVIDER_DEFAULTS[provider] ?? PROVIDER_DEFAULTS.ollama;
    setCfg((prev) => ({
      ...prev,
      provider,
      base_url: def.base_url,
      model: def.model,
    }));
    setModels([]);
    setTestResult(null);
  };

  const handleSave = async () => {
    setSaving(true);
    try {
      await persistConfig(cfg, false);
    } catch (e) {
      notify(`Failed to save AI config: ${e}`);
    } finally {
      setSaving(false);
    }
  };

  const handleFetchModels = async () => {
    setFetchingModels(true);
    try {
      const list = await api.listAiModels(cfg);
      setModels(list);
      if (list.length > 0 && !list.includes(cfg.model)) {
        setCfg((prev) => ({ ...prev, model: list[0] }));
      }
      notify(`Loaded ${list.length} model(s) from ${cfg.provider}.`);
    } catch (e) {
      notify(`Could not fetch models: ${e}`);
    } finally {
      setFetchingModels(false);
    }
  };

  const handleTest = async () => {
    setTesting(true);
    setTestResult(null);
    try {
      const saved = await persistConfig(cfg, true);
      const res = await api.testAiConnection(saved);
      setTestResult(res);
      notify(
        res.ok
          ? `AI connection OK (${res.latency_ms} ms) — settings saved.`
          : `AI test failed (${res.error}) — settings saved.`
      );
    } catch (e) {
      setTestResult({ ok: false, latency_ms: 0, reply: '', error: `${e}` });
      notify(`AI test error: ${e}`);
    } finally {
      setTesting(false);
    }
  };

  const needsKey = PROVIDER_DEFAULTS[cfg.provider]?.needsKey ?? true;

  return (
    <div className="card" style={{ marginBottom: 16 }}>
      <div className="header-row" style={{ marginBottom: 10 }}>
        <div>
          <h2 style={{ margin: 0 }}>AI Provider &amp; Smart Categorization Settings</h2>
          <div style={{ fontSize: 12, color: 'var(--muted)', marginTop: 2 }}>
            Shared configuration for Smart Categorization (QFX import &amp; existing accounts), Stock Thesis, Receipt Extraction, and Wealth Assistant. 100% optional — offline heuristics are used when disabled.
          </div>
        </div>
        <div style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
          {isDirty && <span className="badge badge-watch">Unsaved Changes</span>}
          <span className={`badge ${cfg.enabled ? 'badge-strong' : ''}`}>
            {cfg.enabled ? `Enabled (${cfg.provider})` : 'Offline Only'}
          </span>
        </div>
      </div>

      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(220px, 1fr))', gap: 10, marginBottom: 12 }}>
        <label style={{ display: 'flex', flexDirection: 'column', gap: 4, fontSize: 12 }}>
          <span>Provider</span>
          <select value={cfg.provider} onChange={(e) => handleProviderChange(e.target.value)}>
            <option value="ollama">Ollama (Local / LAN)</option>
            <option value="openai">OpenAI-Compatible (OpenAI / OpenRouter / LM Studio)</option>
            <option value="anthropic">Anthropic Claude</option>
            <option value="gemini">Google Gemini</option>
          </select>
        </label>

        <label style={{ display: 'flex', flexDirection: 'column', gap: 4, fontSize: 12 }}>
          <span>Base URL</span>
          <input
            value={cfg.base_url}
            onChange={(e) => setCfg({ ...cfg, base_url: e.target.value })}
            placeholder="http://localhost:11434"
          />
        </label>

        <label style={{ display: 'flex', flexDirection: 'column', gap: 4, fontSize: 12 }}>
          <span>Model</span>
          <div style={{ display: 'flex', gap: 6 }}>
            <input
              list="mimirwell-ai-models"
              value={cfg.model}
              onChange={(e) => setCfg({ ...cfg, model: e.target.value })}
              placeholder="qwen3:8b"
              style={{ flex: 1 }}
            />
            <datalist id="mimirwell-ai-models">
              {models.map((m) => <option key={m} value={m} />)}
            </datalist>
            <button className="btn btn-sm" disabled={fetchingModels} onClick={handleFetchModels}>
              {fetchingModels ? '...' : 'Fetch'}
            </button>
          </div>
        </label>

        <label style={{ display: 'flex', flexDirection: 'column', gap: 4, fontSize: 12 }}>
          <span>API Key {needsKey ? '(Required)' : '(Optional for local Ollama)'}</span>
          <input
            type="password"
            value={cfg.api_key}
            onChange={(e) => setCfg({ ...cfg, api_key: e.target.value })}
            placeholder={needsKey ? 'sk-...' : 'Leave blank for local Ollama'}
          />
        </label>

        <label style={{ display: 'flex', flexDirection: 'column', gap: 4, fontSize: 12 }}>
          <span>Timeout (seconds)</span>
          <input
            type="number"
            min={5}
            max={300}
            value={cfg.timeout_secs}
            onChange={(e) => setCfg({ ...cfg, timeout_secs: Math.max(5, Number(e.target.value) || 45) })}
          />
        </label>
      </div>

      <div style={{ display: 'flex', gap: 18, flexWrap: 'wrap', alignItems: 'center', marginBottom: 12, fontSize: 13 }}>
        <label style={{ display: 'flex', gap: 6, alignItems: 'center', cursor: 'pointer' }}>
          <input
            type="checkbox"
            checked={cfg.enabled}
            onChange={(e) => setCfg({ ...cfg, enabled: e.target.checked })}
          />
          Enable AI Provider
        </label>

        <label style={{ display: 'flex', gap: 6, alignItems: 'center', cursor: 'pointer' }}>
          <input
            type="checkbox"
            checked={cfg.allow_auto_create_accounts}
            onChange={(e) => setCfg({ ...cfg, allow_auto_create_accounts: e.target.checked })}
          />
          Allow AI to propose &amp; auto-create new categories/accounts
        </label>
      </div>

      <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap', alignItems: 'center' }}>
        <button className="btn btn-primary" disabled={saving} onClick={handleSave}>
          {saving ? 'Saving...' : 'Save AI Settings'}
        </button>
        <button className="btn" disabled={testing} onClick={handleTest}>
          {testing ? 'Testing...' : 'Save & Test Connection'}
        </button>
        {testResult && (
          <span
            className={`badge ${testResult.ok ? 'badge-strong' : 'badge-watch'}`}
            style={{ fontSize: 12 }}
          >
            {testResult.ok
              ? `Connected (${testResult.latency_ms} ms): ${testResult.reply || 'OK'}`
              : `Failed (${testResult.latency_ms} ms): ${testResult.error}`}
          </span>
        )}
      </div>
    </div>
  );
};
