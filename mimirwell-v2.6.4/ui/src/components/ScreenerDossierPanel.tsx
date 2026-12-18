import React, { useState } from 'react';
import { api, AiThesisCard, ScreenerResult } from '../api';

interface Props {
  screener: ScreenerResult[];
  setScreener: (rows: ScreenerResult[]) => void;
  selectedThesis: AiThesisCard | null;
  setSelectedThesis: (t: AiThesisCard | null) => void;
  ollamaUrl: string;
  ollamaModel: string;
  fmtUsd: (v: string | number) => string;
  signalBadge: (s: string) => string;
  notify: (msg: string) => void;
  onSimulate: (ticker: string, price: string) => void;
}

export const ScreenerDossierPanel: React.FC<Props> = ({
  screener,
  setScreener,
  selectedThesis,
  setSelectedThesis,
  ollamaUrl,
  ollamaModel,
  fmtUsd,
  signalBadge,
  notify,
  onSimulate,
}) => {
  const [ticker, setTicker] = useState('');
  const [name, setName] = useState('');
  const [sector, setSector] = useState('Technology');
  const [price, setPrice] = useState('100');
  const [forwardPe, setForwardPe] = useState('18');
  const [fcfYield, setFcfYield] = useState('4.5');
  const [divYield, setDivYield] = useState('1.5');
  const [thesisLoading, setThesisLoading] = useState<string | null>(null);
  const [running, setRunning] = useState(false);
  const [techBusy, setTechBusy] = useState(false);

  const handleRefreshTechnicals = async () => {
    setTechBusy(true);
    try {
      const cnt = await api.refreshScreenerTechnicals();
      const rows = await api.listScreenerResults();
      setScreener(rows);
      notify(`Refreshed technicals (RSI-14 / 200d SMA / 6m momentum) for ${cnt} ticker(s).`);
    } catch (e) {
      notify(`Technical refresh failed: ${e}`);
    } finally {
      setTechBusy(false);
    }
  };

  const handleRunScreener = async () => {
    setRunning(true);
    try {
      const rows = await api.runScreener();
      setScreener(rows);
      notify(rows.length > 0 ? `Screener scored ${rows.length} stock(s).` : 'No stocks in screener yet — add a stock or sync from Ticker DB.');
    } catch (e) {
      notify(`Screener failed: ${e}`);
    } finally {
      setRunning(false);
    }
  };

  const handleSyncTickers = async () => {
    try {
      const added = await api.syncScreenerFromTickers();
      const rows = await api.runScreener();
      setScreener(rows);
      notify(`Synced ${added} ticker(s) into screener (${rows.length} total scored).`);
    } catch (e) {
      notify(`${e}`);
    }
  };

  const handleAddStock = async () => {
    const sym = ticker.trim().toUpperCase();
    if (!sym) {
      notify('Enter a stock ticker symbol.');
      return;
    }
    try {
      await api.upsertMarketSnapshot({
        ticker: sym,
        name: name.trim() || sym,
        sector: sector.trim() || 'General',
        price: price || '100',
        forwardPe: parseFloat(forwardPe) || 18,
        fcfYieldPct: parseFloat(fcfYield) || 4.0,
        dividendYieldPct: parseFloat(divYield) || 1.5,
      });
      setTicker('');
      setName('');
      const rows = await api.runScreener();
      setScreener(rows);
      notify(`Added ${sym} and refreshed screener.`);
    } catch (e) {
      notify(`${e}`);
    }
  };

  const handleAiThesis = async (sym: string) => {
    setThesisLoading(sym);
    try {
      const dossier = await api.generateAiThesis(sym, ollamaUrl, ollamaModel);
      setSelectedThesis(dossier);
      notify(`Generated AI dossier for ${sym} (${dossier.source}).`);
    } catch (e) {
      notify(`AI Thesis failed for ${sym}: ${e}`);
    } finally {
      setThesisLoading(null);
    }
  };

  return (
    <div className="grid-2" style={{ gridTemplateColumns: '1.45fr 1fr' }}>
      <div className="card">
        <div className="header-row" style={{ marginBottom: 10 }}>
          <h2 style={{ margin: 0 }}>Quantitative Recommendation Queue</h2>
          <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap' }}>
            <button className="btn btn-sm" onClick={handleSyncTickers}>Sync from Ticker DB</button>
            <button className="btn btn-sm" disabled={techBusy} onClick={handleRefreshTechnicals}>
              {techBusy ? 'Fetching...' : 'Fetch Technicals'}
            </button>
            <button className="btn btn-sm btn-primary" disabled={running} onClick={handleRunScreener}>
              {running ? 'Running...' : 'Run Screener'}
            </button>
          </div>
        </div>

        <div className="surface-tint" style={{ display: 'flex', flexWrap: 'wrap', alignItems: 'center', gap: 10, marginBottom: 12, padding: 10 }}>
          <input value={ticker} onChange={(e) => setTicker(e.target.value.toUpperCase())} placeholder="Ticker (e.g. MSFT)" style={{ width: 120 }} />
          <input value={name} onChange={(e) => setName(e.target.value)} placeholder="Company Name" style={{ width: 150 }} />
          <input value={sector} onChange={(e) => setSector(e.target.value)} placeholder="Sector" style={{ width: 115 }} />
          <input type="number" step="0.01" value={price} onChange={(e) => setPrice(e.target.value)} placeholder="Price" style={{ width: 90 }} title="Price ($)" />
          <input type="number" step="0.1" value={forwardPe} onChange={(e) => setForwardPe(e.target.value)} placeholder="Fwd P/E" style={{ width: 85 }} title="Forward P/E" />
          <input type="number" step="0.1" value={fcfYield} onChange={(e) => setFcfYield(e.target.value)} placeholder="FCF %" style={{ width: 85 }} title="FCF Yield %" />
          <input type="number" step="0.1" value={divYield} onChange={(e) => setDivYield(e.target.value)} placeholder="Div %" style={{ width: 85 }} title="Dividend Yield %" />
          <button className="btn btn-sm btn-primary" onClick={handleAddStock}>+ Add Stock</button>
        </div>

        {screener.length === 0 ? (
          <p style={{ color: 'var(--muted)', fontSize: 13 }}>
            No screener stocks yet. Enter a ticker in the form or click <b>Sync from Ticker DB</b> to score your holdings.
          </p>
        ) : (
          <table>
            <thead>
              <tr>
                <th>Ticker</th>
                <th>Signal</th>
                <th className="right">Score</th>
                <th className="right">Price</th>
                <th>Actions</th>
              </tr>
            </thead>
            <tbody>
              {screener.map((c) => (
                <tr key={c.id}>
                  <td>
                    <b>{c.ticker}</b>
                    <div style={{ fontSize: 11, color: 'var(--muted)' }}>{c.name} · {c.sector}</div>
                  </td>
                  <td><span className={signalBadge(c.signal)}>{c.signal}</span></td>
                  <td className="right tabular"><b>{c.total_score.toFixed(1)}</b></td>
                  <td className="right tabular">{fmtUsd(c.price)}</td>
                  <td>
                    <div style={{ display: 'flex', gap: 6 }}>
                      <button
                        className="btn btn-sm btn-primary"
                        disabled={thesisLoading !== null}
                        onClick={() => handleAiThesis(c.ticker)}
                      >
                        {thesisLoading === c.ticker ? 'Thinking...' : 'AI Thesis'}
                      </button>
                      <button className="btn btn-sm" onClick={() => onSimulate(c.ticker, c.price)}>Simulate</button>
                      <button
                        className="btn btn-sm"
                        onClick={async () => {
                          await api.deleteMarketSnapshot(c.ticker);
                          setScreener(await api.listScreenerResults());
                          notify(`Removed ${c.ticker} from screener.`);
                        }}
                      >
                        Del
                      </button>
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>

      <div className="card">
        <h2>AI Research Dossier</h2>
        {thesisLoading && <p style={{ color: 'var(--sky)' }}>Generating AI thesis for <b>{thesisLoading}</b>...</p>}
        {selectedThesis ? (
          <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
            <div className="header-row">
              <strong style={{ fontSize: 18 }}>{selectedThesis.ticker}</strong>
              <span className="badge badge-buy">{selectedThesis.source}</span>
            </div>
            <div><b className="pos">Bull Case:</b><p style={{ margin: '4px 0' }}>{selectedThesis.bull_case}</p></div>
            <div><b className="warn">Bear Case:</b><p style={{ margin: '4px 0' }}>{selectedThesis.bear_case}</p></div>
            <div><b className="neg">Key Risks:</b><p style={{ margin: '4px 0' }}>{selectedThesis.key_risks}</p></div>
            <div><b style={{ color: 'var(--sky)' }}>Portfolio &amp; Tax Fit:</b><p style={{ margin: '4px 0' }}>{selectedThesis.portfolio_fit}</p></div>
          </div>
        ) : (
          <p style={{ color: 'var(--muted)' }}>
            Add a ticker to the queue (or click <b>Sync from Ticker DB</b>), then click <b>AI Thesis</b> on any row to generate a bull/bear/risk dossier.
          </p>
        )}
      </div>
    </div>
  );
};
