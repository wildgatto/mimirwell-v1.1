import React, { useEffect, useState } from 'react';
import {
  api,
  QuoteFetchResult,
  QuoteRefreshReport,
  QuoteSettings,
  TickerPricePoint,
  TickerRecord,
} from '../api';
import { TickerHistorySparkline } from './Charts';

interface Props {
  notify: (msg: string) => void;
  onPricesUpdated: () => void;
}

const ALL_PROVIDERS: { id: string; label: string; kind: 'API' | 'Scraper'; keyHint?: string }[] = [
  { id: 'yahoo', label: 'Yahoo Finance API (Keyless)', kind: 'API' },
  { id: 'stooq', label: 'Stooq CSV API (Keyless)', kind: 'API' },
  { id: 'google_finance', label: 'Google Finance HTML Scraper', kind: 'Scraper' },
  { id: 'marketwatch', label: 'MarketWatch HTML Scraper', kind: 'Scraper' },
  { id: 'yahoo_scrape', label: 'Yahoo Finance HTML Scraper', kind: 'Scraper' },
  { id: 'finnhub', label: 'Finnhub API', kind: 'API', keyHint: 'Requires Finnhub API key' },
  { id: 'twelvedata', label: 'Twelve Data API', kind: 'API', keyHint: 'Requires Twelve Data API key' },
  { id: 'alphavantage', label: 'Alpha Vantage API', kind: 'API', keyHint: 'Requires Alpha Vantage API key' },
];

export const TickerQuotesPanel: React.FC<Props> = ({ notify, onPricesUpdated }) => {
  const [tickers, setTickers] = useState<TickerRecord[]>([]);
  const [priceDrafts, setPriceDrafts] = useState<Record<string, string>>({});
  const [manualFlags, setManualFlags] = useState<Record<string, boolean>>({});
  const [newTicker, setNewTicker] = useState({
    symbol: '',
    name: '',
    exchange: '',
    asset_class: 'US Equity',
    sector: 'Broad Market',
    last_price: '',
    manual_override: true,
  });

  const [settings, setSettings] = useState<QuoteSettings>({
    providers: ['yahoo', 'stooq', 'google_finance', 'marketwatch', 'finnhub', 'twelvedata', 'alphavantage'],
    finnhub_api_key: '',
    alpha_vantage_api_key: '',
    twelve_data_api_key: '',
    enable_scraping: true,
    timeout_secs: 12,
    updated_at: '',
  });
  const [settingsDirty, setSettingsDirty] = useState(false);
  const [savingSettings, setSavingSettings] = useState(false);

  const [testSymbol, setTestSymbol] = useState('VTI');
  const [testExchange, setTestExchange] = useState('');
  const [testResult, setTestResult] = useState<QuoteFetchResult | null>(null);
  const [testingQuote, setTestingQuote] = useState(false);

  const [refreshing, setRefreshing] = useState(false);
  const [respectManual, setRespectManual] = useState(true);
  const [lastReport, setLastReport] = useState<QuoteRefreshReport | null>(null);
  const [histSymbol, setHistSymbol] = useState<string | null>(null);
  const [histPoints, setHistPoints] = useState<TickerPricePoint[]>([]);

  const loadAll = async () => {
    try {
      const [tList, qCfg] = await Promise.all([api.listTickers(), api.getQuoteSettings()]);
      setTickers(tList);
      const drafts: Record<string, string> = {};
      const flags: Record<string, boolean> = {};
      tList.forEach((t) => {
        drafts[t.symbol] = t.last_price;
        flags[t.symbol] = t.manual_override;
      });
      setPriceDrafts(drafts);
      setManualFlags(flags);
      setSettings(qCfg);
      setSettingsDirty(false);
    } catch (e) {
      notify(`Failed to load ticker database: ${e}`);
    }
  };

  useEffect(() => {
    loadAll();
  }, []);

  const toggleProvider = (id: string) => {
    setSettings((prev) => {
      const exists = prev.providers.includes(id);
      const next = exists ? prev.providers.filter((p) => p !== id) : [...prev.providers, id];
      return { ...prev, providers: next };
    });
    setSettingsDirty(true);
  };

  const moveProvider = (id: string, dir: -1 | 1) => {
    setSettings((prev) => {
      const idx = prev.providers.indexOf(id);
      if (idx < 0) return prev;
      const target = idx + dir;
      if (target < 0 || target >= prev.providers.length) return prev;
      const copy = [...prev.providers];
      [copy[idx], copy[target]] = [copy[target], copy[idx]];
      return { ...prev, providers: copy };
    });
    setSettingsDirty(true);
  };

  const handleSaveSettings = async () => {
    setSavingSettings(true);
    try {
      const saved = await api.saveQuoteSettings(settings);
      setSettings(saved);
      setSettingsDirty(false);
      notify('Quote provider settings saved.');
    } catch (e) {
      notify(`Save failed: ${e}`);
    } finally {
      setSavingSettings(false);
    }
  };

  const handleTestQuote = async () => {
    if (!testSymbol.trim()) return;
    setTestingQuote(true);
    setTestResult(null);
    try {
      if (settingsDirty) {
        const saved = await api.saveQuoteSettings(settings);
        setSettings(saved);
        setSettingsDirty(false);
      }
      const res = await api.testSingleQuote(testSymbol.trim().toUpperCase(), testExchange.trim(), settings);
      setTestResult(res);
      if (res.price) {
        notify(`${res.symbol}: $${res.price} via ${res.source}`);
      } else {
        notify(`${res.symbol}: ${res.error || 'No price returned'}`);
      }
    } catch (e) {
      notify(`Quote test failed: ${e}`);
    } finally {
      setTestingQuote(false);
    }
  };

  const handleRefreshAll = async (providerOverride?: string) => {
    setRefreshing(true);
    try {
      if (settingsDirty) {
        const saved = await api.saveQuoteSettings(settings);
        setSettings(saved);
        setSettingsDirty(false);
      }
      const rep = await api.refreshQuotesReport(providerOverride || 'auto', respectManual);
      setLastReport(rep);
      notify(
        `Quotes refreshed: ${rep.updated_count} updated, ${rep.skipped_manual_count} manual skipped, ${rep.failed_count} failed.`
      );
      await loadAll();
      onPricesUpdated();
    } catch (e) {
      notify(`Quote refresh failed: ${e}`);
    } finally {
      setRefreshing(false);
    }
  };

  const handleManualPriceSave = async (symbol: string) => {
    const px = (priceDrafts[symbol] || '').trim();
    if (!px || Number(px) <= 0) {
      notify('Enter a positive price.');
      return;
    }
    try {
      await api.setTickerManualPrice(symbol, px, manualFlags[symbol] ?? true);
      notify(`Updated ${symbol} price to $${px} (investment valuations recalculated).`);
      await loadAll();
      onPricesUpdated();
    } catch (e) {
      notify(`Failed to update ${symbol}: ${e}`);
    }
  };

  const handleAddTicker = async () => {
    const sym = newTicker.symbol.trim().toUpperCase();
    const px = newTicker.last_price.trim() || '0';
    if (!sym) {
      notify('Ticker symbol is required.');
      return;
    }
    try {
      await api.upsertTicker({
        symbol: sym,
        name: newTicker.name.trim() || sym,
        exchange: newTicker.exchange.trim().toUpperCase(),
        asset_class: newTicker.asset_class,
        sector: newTicker.sector,
        currency: 'USD',
        last_price: px,
        prev_close: px,
        price_source: 'manual',
        manual_override: newTicker.manual_override,
        updated_at: '',
      });
      setNewTicker({
        symbol: '',
        name: '',
        exchange: '',
        asset_class: 'US Equity',
        sector: 'Broad Market',
        last_price: '',
        manual_override: true,
      });
      notify(`Saved ticker ${sym}.`);
      await loadAll();
      onPricesUpdated();
    } catch (e) {
      notify(`Failed to add ticker: ${e}`);
    }
  };

  const handleDeleteTicker = async (symbol: string) => {
    try {
      await api.deleteTicker(symbol);
      notify(`Removed ${symbol} from ticker database.`);
      await loadAll();
      onPricesUpdated();
    } catch (e) {
      notify(`Delete failed: ${e}`);
    }
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
      {/* Ticker Database Table */}
      <div className="card">
        <div className="header-row" style={{ flexWrap: 'wrap', gap: 8, marginBottom: 12 }}>
          <div>
            <h2 style={{ margin: 0 }}>Holdings Ticker Database ({tickers.length})</h2>
            <div style={{ fontSize: 12, color: 'var(--muted)' }}>
              Investment account values calculate dynamically from shares × ticker prices. Lock a ticker as Manual to protect it from live refreshes.
            </div>
          </div>
          <div style={{ display: 'flex', gap: 8, alignItems: 'center', flexWrap: 'wrap' }}>
            <label style={{ fontSize: 12, display: 'flex', alignItems: 'center', gap: 4 }}>
              <input
                type="checkbox"
                checked={respectManual}
                onChange={(e) => setRespectManual(e.target.checked)}
              />
              Respect Manual Locks
            </label>
            <button className="btn btn-primary" disabled={refreshing} onClick={() => handleRefreshAll('auto')}>
              {refreshing ? 'Refreshing Quotes...' : 'Refresh All via Fallback Chain'}
            </button>
            <button className="btn" disabled={refreshing} onClick={() => handleRefreshAll('google_finance')}>
              Scrape Google Finance
            </button>
          </div>
        </div>

        {/* Add Ticker Row */}
        <div
          style={{
            display: 'grid',
            gridTemplateColumns: '100px 1.4fr 110px 120px 110px auto auto',
            gap: 8,
            alignItems: 'center',
            marginBottom: 12,
            padding: 10,
            borderRadius: 8,
            background: 'var(--surface-tint)',
          }}
        >
          <input
            placeholder="Symbol (VTI)"
            value={newTicker.symbol}
            onChange={(e) => setNewTicker({ ...newTicker, symbol: e.target.value.toUpperCase() })}
          />
          <input
            placeholder="Security Name"
            value={newTicker.name}
            onChange={(e) => setNewTicker({ ...newTicker, name: e.target.value })}
          />
          <input
            placeholder="Exchange (NYSEARCA)"
            value={newTicker.exchange}
            onChange={(e) => setNewTicker({ ...newTicker, exchange: e.target.value.toUpperCase() })}
          />
          <input
            placeholder="Price ($)"
            value={newTicker.last_price}
            onChange={(e) => setNewTicker({ ...newTicker, last_price: e.target.value })}
          />
          <select
            value={newTicker.asset_class}
            onChange={(e) => setNewTicker({ ...newTicker, asset_class: e.target.value })}
          >
            <option value="US Equity">US Equity</option>
            <option value="Intl Equity">Intl Equity</option>
            <option value="Bonds">Bonds</option>
            <option value="Cash">Cash</option>
            <option value="REIT">REIT</option>
            <option value="Crypto">Crypto</option>
          </select>
          <label style={{ fontSize: 12, display: 'flex', alignItems: 'center', gap: 4, whiteSpace: 'nowrap' }}>
            <input
              type="checkbox"
              checked={newTicker.manual_override}
              onChange={(e) => setNewTicker({ ...newTicker, manual_override: e.target.checked })}
            />
            Manual Lock
          </label>
          <button className="btn btn-sm btn-primary" onClick={handleAddTicker}>
            + Add Ticker
          </button>
        </div>

        <table>
          <thead>
            <tr>
              <th>Symbol</th>
              <th>Name / Exchange</th>
              <th>Source</th>
              <th className="right">Last Price ($)</th>
              <th>Manual Lock</th>
              <th>Updated</th>
              <th className="right">Actions</th>
            </tr>
          </thead>
          <tbody>
            {tickers.map((t) => (
              <tr key={t.symbol}>
                <td>
                  <strong>{t.symbol}</strong>
                  {Number(t.prev_close) > 0 && Number(t.last_price) > 0 && (() => {
                    const prev = Number(t.prev_close);
                    const cur = Number(t.last_price);
                    const chgPct = ((cur - prev) / prev) * 100;
                    return (
                      <div style={{ fontSize: 11 }} className={chgPct >= 0 ? 'pos' : 'neg'}>
                        {chgPct >= 0 ? '+' : ''}{chgPct.toFixed(2)}% vs prev
                      </div>
                    );
                  })()}
                </td>
                <td>
                  <div>{t.name}</div>
                  <div style={{ fontSize: 11, color: 'var(--muted)' }}>
                    {t.exchange || 'Auto Exchange'} • {t.asset_class}
                  </div>
                </td>
                <td>
                  <span className="badge">{t.price_source}</span>
                </td>
                <td className="right">
                  <input
                    style={{ width: 96, textAlign: 'right' }}
                    value={priceDrafts[t.symbol] ?? t.last_price}
                    onChange={(e) => setPriceDrafts((p) => ({ ...p, [t.symbol]: e.target.value }))}
                  />
                </td>
                <td>
                  <label style={{ fontSize: 12, display: 'flex', alignItems: 'center', gap: 4 }}>
                    <input
                      type="checkbox"
                      checked={manualFlags[t.symbol] ?? t.manual_override}
                      onChange={async (e) => {
                        const locked = e.target.checked;
                        setManualFlags((f) => ({ ...f, [t.symbol]: locked }));
                        try {
                          const draftPx = (priceDrafts[t.symbol] ?? t.last_price).trim();
                          const usePx = draftPx && !Number.isNaN(Number(draftPx)) ? draftPx : t.last_price;
                          await api.upsertTicker({
                            ...t,
                            last_price: usePx,
                            price_source: locked ? 'manual' : t.price_source,
                            manual_override: locked,
                          });
                          notify(`${t.symbol} manual price lock ${locked ? 'enabled' : 'disabled'}.`);
                          await loadAll();
                          onPricesUpdated();
                        } catch (err) {
                          setManualFlags((f) => ({ ...f, [t.symbol]: !locked }));
                          notify(`Failed to save lock for ${t.symbol}: ${err}`);
                        }
                      }}
                    />
                    Lock
                  </label>
                </td>
                <td style={{ fontSize: 11, color: 'var(--muted)' }}>
                  {t.updated_at ? t.updated_at.slice(0, 16).replace('T', ' ') : '—'}
                </td>
                <td className="right" style={{ whiteSpace: 'nowrap' }}>
                  <button className="btn btn-sm" style={{ marginRight: 6 }} onClick={async () => {
                    if (histSymbol === t.symbol) { setHistSymbol(null); return; }
                    try {
                      setHistPoints(await api.listTickerPriceHistory(t.symbol, 90));
                      setHistSymbol(t.symbol);
                    } catch (e) { notify(`${e}`); }
                  }}>
                    {histSymbol === t.symbol ? 'Hide Chart' : 'History'}
                  </button>
                  <button className="btn btn-sm btn-primary" onClick={() => handleManualPriceSave(t.symbol)} style={{ marginRight: 6 }}>
                    Save Price
                  </button>
                  <button className="btn btn-sm btn-danger" onClick={() => handleDeleteTicker(t.symbol)}>
                    Remove
                  </button>
                </td>
              </tr>
            ))}
            {tickers.length === 0 && (
              <tr>
                <td colSpan={7} style={{ textAlign: 'center', color: 'var(--muted)', padding: 16 }}>
                  No tickers yet. Add a ticker above or add holdings to auto-populate.
                </td>
              </tr>
            )}
          </tbody>
        </table>
        {histSymbol && (
          <div style={{ marginTop: 12, padding: 12, borderRadius: 8, border: '1px solid var(--border)', background: 'var(--sky-soft)' }}>
            <TickerHistorySparkline symbol={histSymbol} points={histPoints} fmtUsd={(v) => `$${Number(v).toFixed(2)}`} />
          </div>
        )}

        {lastReport && (
          <div style={{ marginTop: 12, fontSize: 12, color: 'var(--muted)' }}>
            Last Refresh: <strong>{lastReport.updated_count}</strong> updated,{' '}
            <strong>{lastReport.skipped_manual_count}</strong> manual locked,{' '}
            <strong>{lastReport.failed_count}</strong> failed.
          </div>
        )}
      </div>

      {/* Multi-Provider & Web Scraper Quote Engine Settings */}
      <div className="card">
        <div className="header-row" style={{ marginBottom: 12 }}>
          <div>
            <h2 style={{ margin: 0 }}>Finance Quote Providers &amp; Web Scrapers</h2>
            <div style={{ fontSize: 12, color: 'var(--muted)' }}>
              Ordered fallback chain. Strictly optional — MimirWell remains 100% offline-safe using manual ticker prices.
            </div>
          </div>
          <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
            {settingsDirty && <span className="badge badge-warn">Unsaved Changes</span>}
            <button className="btn btn-primary" disabled={savingSettings} onClick={handleSaveSettings}>
              {savingSettings ? 'Saving...' : 'Save Quote Settings'}
            </button>
          </div>
        </div>

        <div className="grid-2" style={{ gap: 16 }}>
          <div>
            <h3 style={{ fontSize: 13, marginTop: 0 }}>Active Provider Fallback Order</h3>
            <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
              {settings.providers.map((pid, idx) => {
                const meta = ALL_PROVIDERS.find((p) => p.id === pid);
                return (
                  <div
                    key={pid}
                    style={{
                      display: 'flex',
                      justifyContent: 'space-between',
                      alignItems: 'center',
                      padding: '6px 10px',
                      borderRadius: 6,
                      border: '1px solid var(--border)',
                    }}
                  >
                    <div style={{ fontSize: 13 }}>
                      <strong>#{idx + 1}</strong> {meta?.label || pid}{' '}
                      <span className="badge" style={{ fontSize: 10 }}>{meta?.kind || 'API'}</span>
                    </div>
                    <div style={{ display: 'flex', gap: 4 }}>
                      <button className="btn btn-sm" onClick={() => moveProvider(pid, -1)} disabled={idx === 0}>↑</button>
                      <button className="btn btn-sm" onClick={() => moveProvider(pid, 1)} disabled={idx === settings.providers.length - 1}>↓</button>
                      <button className="btn btn-sm btn-danger" onClick={() => toggleProvider(pid)}>×</button>
                    </div>
                  </div>
                );
              })}
            </div>

            <div style={{ marginTop: 10, display: 'flex', flexWrap: 'wrap', gap: 6 }}>
              {ALL_PROVIDERS.filter((p) => !settings.providers.includes(p.id)).map((p) => (
                <button key={p.id} className="btn btn-sm" onClick={() => toggleProvider(p.id)}>
                  + {p.label}
                </button>
              ))}
            </div>
          </div>

          <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
            <h3 style={{ fontSize: 13, marginTop: 0 }}>API Keys, Scraping &amp; Live Quote Tester</h3>
            <label style={{ fontSize: 12, display: 'flex', alignItems: 'center', gap: 6 }}>
              <input
                type="checkbox"
                checked={settings.enable_scraping}
                onChange={(e) => {
                  setSettings({ ...settings, enable_scraping: e.target.checked });
                  setSettingsDirty(true);
                }}
              />
              Enable Web Scraping (Google Finance, MarketWatch, Yahoo HTML)
            </label>
            <label style={{ fontSize: 12, color: 'var(--muted)' }}>
              Finnhub API Key (optional)
              <input
                type="password"
                style={{ width: '100%', marginTop: 4 }}
                value={settings.finnhub_api_key}
                onChange={(e) => {
                  setSettings({ ...settings, finnhub_api_key: e.target.value });
                  setSettingsDirty(true);
                }}
                placeholder="Optional — or set FINNHUB_API_KEY env"
              />
            </label>
            <label style={{ fontSize: 12, color: 'var(--muted)' }}>
              Twelve Data API Key (optional)
              <input
                type="password"
                style={{ width: '100%', marginTop: 4 }}
                value={settings.twelve_data_api_key}
                onChange={(e) => {
                  setSettings({ ...settings, twelve_data_api_key: e.target.value });
                  setSettingsDirty(true);
                }}
                placeholder="Optional — or set TWELVE_DATA_API_KEY env"
              />
            </label>
            <label style={{ fontSize: 12, color: 'var(--muted)' }}>
              Alpha Vantage API Key (optional)
              <input
                type="password"
                style={{ width: '100%', marginTop: 4 }}
                value={settings.alpha_vantage_api_key}
                onChange={(e) => {
                  setSettings({ ...settings, alpha_vantage_api_key: e.target.value });
                  setSettingsDirty(true);
                }}
                placeholder="Optional — or set ALPHA_VANTAGE_API_KEY env"
              />
            </label>
            <label style={{ fontSize: 12, color: 'var(--muted)' }}>
              HTTP Timeout (seconds)
              <input
                type="number"
                min={3}
                max={60}
                style={{ width: 100, marginLeft: 8 }}
                value={settings.timeout_secs}
                onChange={(e) => {
                  setSettings({ ...settings, timeout_secs: Number(e.target.value) || 12 });
                  setSettingsDirty(true);
                }}
              />
            </label>

            <div style={{ display: 'flex', gap: 8, alignItems: 'center', marginTop: 4 }}>
              <input
                style={{ width: 100 }}
                placeholder="Ticker"
                value={testSymbol}
                onChange={(e) => setTestSymbol(e.target.value.toUpperCase())}
              />
              <input
                style={{ width: 120 }}
                placeholder="Exch (opt)"
                value={testExchange}
                onChange={(e) => setTestExchange(e.target.value.toUpperCase())}
              />
              <button className="btn btn-sm" disabled={testingQuote} onClick={handleTestQuote}>
                {testingQuote ? 'Testing...' : 'Test Quote'}
              </button>
            </div>
            {testResult && (
              <div className="surface-tint" style={{ fontSize: 12, padding: 8 }}>
                <strong>{testResult.symbol}</strong>:{' '}
                {testResult.price ? (
                  <span className="pos">${testResult.price} via {testResult.source}</span>
                ) : (
                  <span className="neg">{testResult.error || 'Failed'}</span>
                )}
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
};
