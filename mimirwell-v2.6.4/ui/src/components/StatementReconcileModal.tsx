import React, { useEffect, useState } from 'react';
import { open as openDialog } from '@tauri-apps/plugin-dialog';
import {
  AccountTreeNode,
  api,
  PositionsReconcilePreview,
  ReconciliationSession,
  StatementImportDecision,
  StatementImportPreview,
} from '../api';
import { autoMatchTargetAccount } from '../utils/accountMatch';

function fmtUsd(v: number | string): string {
  const n = typeof v === 'string' ? parseFloat(v) || 0 : v;
  return n < 0 ? `-$${Math.abs(n).toLocaleString(undefined, { minimumFractionDigits: 2, maximumFractionDigits: 2 })}` : `$${n.toLocaleString(undefined, { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
}

export function StatementReconcileModal({
  open,
  tree,
  initialAccountId,
  title,
  notify,
  onClose,
  onReconciled,
}: {
  open: boolean;
  tree: AccountTreeNode[];
  initialAccountId?: string;
  title?: string;
  notify: (msg: string) => void;
  onClose: () => void;
  onReconciled: () => Promise<void>;
}) {
  const leafAccounts = tree.filter((n) => !n.has_children || n.depth >= 1);
  const defaultAcct =
    initialAccountId ||
    leafAccounts.find((n) => ['Asset', 'Liability'].includes(n.account.account_type))?.account.id ||
    '';

  const [targetAcctId, setTargetAcctId] = useState(defaultAcct);
  const [stmtPath, setStmtPath] = useState('');
  const [busy, setBusy] = useState(false);
  const [modalError, setModalError] = useState<string | null>(null);
  const [mode, setMode] = useState<'none' | 'positions' | 'transactions'>('none');

  // Positions Reconcile state
  const [posPreview, setPosPreview] = useState<PositionsReconcilePreview | null>(null);
  const [posApplyChecked, setPosApplyChecked] = useState<Record<string, boolean>>({});
  const [posRemoveChecked, setPosRemoveChecked] = useState<Record<string, boolean>>({});
  const [posSubacctMap, setPosSubacctMap] = useState<Record<string, { targetId: string; newName: string }>>({});
  const [posStmtDate, setPosStmtDate] = useState(() => new Date().toISOString().slice(0, 10));

  // Transactions Reconcile state
  const [txPreview, setTxPreview] = useState<StatementImportPreview | null>(null);
  const [txChecked, setTxChecked] = useState<Record<number, boolean>>({});
  const [txEndingBal, setTxEndingBal] = useState('');
  const [txStmtDate, setTxStmtDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [offsetAcctId, setOffsetAcctId] = useState('');

  // History
  const [sessions, setSessions] = useState<ReconciliationSession[]>([]);

  useEffect(() => {
    if (open) {
      if (initialAccountId) setTargetAcctId(initialAccountId);
      const expenseDefault =
        tree.find((n) => n.account.account_type === 'Expense' && /uncategorized|misc/i.test(n.account.name))?.account.id ||
        tree.find((n) => n.account.account_type === 'Expense')?.account.id ||
        '';
      setOffsetAcctId(expenseDefault);
    }
  }, [open, initialAccountId, tree]);

  useEffect(() => {
    if (open && targetAcctId) {
      api.listReconciliationSessions(targetAcctId).then(setSessions).catch(() => setSessions([]));
    }
  }, [open, targetAcctId]);

  if (!open) return null;

  const scanFile = async (filePath: string, acctIdOverride?: string) => {
    setBusy(true);
    setModalError(null);
    setMode('none');
    setPosPreview(null);
    setTxPreview(null);
    try {
      const lower = filePath.toLowerCase();
      let chosenAcct = acctIdOverride ?? targetAcctId;

      if (lower.endsWith('.csv')) {
        const csvPrev = await api.previewCsv(filePath);
        if (!acctIdOverride && !initialAccountId && !chosenAcct) {
          const matched = autoMatchTargetAccount(null, filePath, tree, csvPrev);
          if (matched) {
            chosenAcct = matched;
            setTargetAcctId(matched);
          }
        }
        if (csvPrev.csv_kind === 'positions') {
          if (!chosenAcct) {
            notify('Select a Target Investment Account first.');
            setBusy(false);
            return;
          }
          const prev = await api.previewPositionsReconcile(filePath, chosenAcct);
          setPosPreview(prev);
          setPosStmtDate(prev.statement_date || new Date().toISOString().slice(0, 10));
          const applyMap: Record<string, boolean> = {};
          const removeMap: Record<string, boolean> = {};
          const subMap: Record<string, { targetId: string; newName: string }> = {};
          for (const it of prev.items) {
            if (it.status === 'new' || it.status === 'changed') applyMap[it.ticker] = true;
            if (it.status === 'missing_on_statement' && it.cur_holding_id) removeMap[it.cur_holding_id] = false;
            subMap[it.ticker] = {
              targetId: it.resolved_account_id ?? '',
              newName: it.needs_new_subaccount ? it.suggested_subaccount_name : '',
            };
          }
          setPosApplyChecked(applyMap);
          setPosRemoveChecked(removeMap);
          setPosSubacctMap(subMap);
          setMode('positions');
          setBusy(false);
          return;
        }
        // Transaction CSV
        if (!chosenAcct) {
          notify('Select a Target Account first.');
          setBusy(false);
          return;
        }
        const sp = await api.previewStatementImport(
          filePath,
          chosenAcct,
          csvPrev.suggested_mapping ?? {
            date_col: 0,
            desc_col: 1,
            amount_col: 2,
            debit_col: null,
            credit_col: null,
            memo_col: null,
            negate_amount: false,
            has_header: true,
          },
          null,
          null,
        );
        setTxPreview(sp);
        const chk: Record<number, boolean> = {};
        for (const c of sp.candidates) chk[c.row_index] = true;
        setTxChecked(chk);
        setMode('transactions');
      } else {
        // OFX / QFX / QIF / PDF
        const meta = lower.endsWith('.ofx') || lower.endsWith('.qfx') ? await api.inspectStatementMetadata(filePath).catch(() => null) : null;
        if (!acctIdOverride && !initialAccountId && !chosenAcct) {
          const matched = autoMatchTargetAccount(meta, filePath, tree, null);
          if (matched) {
            chosenAcct = matched;
            setTargetAcctId(matched);
          }
        }
        if (!chosenAcct) {
          notify('Select a Target Account first.');
          setBusy(false);
          return;
        }
        if (meta?.ledger_balance) setTxEndingBal(meta.ledger_balance);
        const sp = await api.previewStatementImport(filePath, chosenAcct, null, null, null);
        setTxPreview(sp);
        const chk: Record<number, boolean> = {};
        for (const c of sp.candidates) chk[c.row_index] = true;
        setTxChecked(chk);
        setMode('transactions');
      }
    } catch (e) {
      const msg = `Reconcile scan failed: ${e}`;
      setModalError(msg);
      notify(msg);
    } finally {
      setBusy(false);
    }
  };

  const browseStatement = async () => {
    const selected = await openDialog({
      multiple: false,
      title: 'Select Statement to Reconcile (Fidelity CSV, QFX, OFX, QIF, PDF)',
      filters: [{ name: 'Statements', extensions: ['csv', 'qfx', 'ofx', 'qif', 'pdf'] }],
    });
    if (!selected) return;
    const p = Array.isArray(selected) ? selected[0] : selected;
    if (!p) return;
    setStmtPath(p);
    await scanFile(p);
  };

  const applyPositions = async () => {
    if (!posPreview || !targetAcctId) return;
    setBusy(true);
    setModalError(null);
    try {
      const itemsToApply = posPreview.items
        .filter((it) => it.status !== 'missing_on_statement' && posApplyChecked[it.ticker])
        .map((it) => {
          const mapping = posSubacctMap[it.ticker];
          const chosenId = mapping !== undefined ? (mapping.targetId.trim() || null) : (it.resolved_account_id || null);
          const createName = !chosenId ? (mapping?.newName?.trim() || it.suggested_subaccount_name || it.ticker) : null;
          return {
            ticker: it.ticker,
            asset_class: it.asset_class,
            sector: it.sector,
            is_money_market: it.is_money_market,
            shares: it.stmt_shares,
            cost_basis: it.stmt_cost_basis,
            price: it.stmt_price,
            target_subaccount_id: chosenId,
            create_subaccount_name: createName,
          };
        });
      const holdingIdsToRemove = posPreview.items
        .filter((it) => it.status === 'missing_on_statement' && it.cur_holding_id && posRemoveChecked[it.cur_holding_id])
        .map((it) => it.cur_holding_id as string);

      const res = await api.applyPositionsReconcile(
        targetAcctId,
        posStmtDate,
        posPreview.statement_total_value,
        itemsToApply,
        holdingIdsToRemove,
      );
      await onReconciled();
      notify(`Reconciled positions: ${res.upserted_count} updated/added, ${res.removed_count} removed.`);
      onClose();
    } catch (e) {
      const msg = `Apply positions reconcile failed: ${e}`;
      setModalError(msg);
      notify(msg);
    } finally {
      setBusy(false);
    }
  };

  const applyTransactions = async () => {
    if (!txPreview || !targetAcctId) return;
    setBusy(true);
    try {
      const selectedRows = txPreview.candidates.filter((c) => txChecked[c.row_index]);
      const toImport: StatementImportDecision[] = selectedRows
        .filter((c) => !c.matched_tx_id)
        .map((c) => ({
          date: c.date,
          description: c.description,
          amount: c.amount,
          memo: c.memo,
          fitid: c.fitid,
          action: 'import',
          matched_tx_id: null,
          offset_account_id: c.suggested_account_id || offsetAcctId || null,
          create_account_name: null,
          create_account_type: null,
          normalized_payee: null,
          target_account_id: c.matched_target_account_id ?? null,
          ticker: c.ticker ?? null,
          shares: c.shares ?? null,
          unit_price: c.unit_price ?? null,
        }));

      if (toImport.length > 0) {
        await api.commitStatementImport(
          targetAcctId,
          offsetAcctId || targetAcctId,
          toImport,
        );
      }
      // Re-scan or collect matched tx ids + newly imported (we mark matched ones R and log session)
      const matchedTxIds = selectedRows.map((c) => c.matched_tx_id).filter((id): id is string => !!id);
      const msg = await api.reconcileTransactionsForAccount(
        targetAcctId,
        matchedTxIds,
        txStmtDate || null,
        txEndingBal.trim() || null,
      );
      await onReconciled();
      notify(toImport.length > 0 ? `Imported ${toImport.length} missing tx(s). ${msg}` : msg);
      onClose();
    } catch (e) {
      notify(`Transaction reconcile failed: ${e}`);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div
      style={{
        position: 'fixed',
        inset: 0,
        zIndex: 1100,
        background: 'rgba(0,0,0,0.68)',
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        padding: 20,
      }}
      onClick={onClose}
    >
      <div
        className="card"
        style={{ width: 'min(1060px, 96vw)', maxHeight: '90vh', overflowY: 'auto', padding: 18 }}
        onClick={(e) => e.stopPropagation()}
      >
        <div className="row" style={{ justifyContent: 'space-between', marginBottom: 12 }}>
          <div>
            <h2 style={{ margin: 0 }}>{title || 'Reconcile from Statement'}</h2>
            <div style={{ fontSize: 12, color: 'var(--muted)' }}>
              Supports Brokerage Positions CSV (Fidelity, Schwab, Vanguard) &amp; Bank/Card Statements (QFX, OFX, QIF, CSV, PDF)
            </div>
          </div>
          <button className="btn btn-sm" onClick={onClose}>Close</button>
        </div>

        <div className="surface-tint" style={{ padding: 10, marginBottom: 12, display: 'flex', flexWrap: 'wrap', gap: 10, alignItems: 'flex-end' }}>
          <label style={{ flex: '1 1 280px' }}>
            Target Account
            <select
              value={targetAcctId}
              onChange={(e) => {
                const next = e.target.value;
                setTargetAcctId(next);
                if (stmtPath) scanFile(stmtPath, next);
              }}
            >
              <option value="">-- Select Account --</option>
              {leafAccounts.map((n) => (
                <option key={n.account.id} value={n.account.id}>
                  {n.full_path} ({n.account.account_type})
                </option>
              ))}
            </select>
          </label>
          <label style={{ flex: '2 1 320px' }}>
            Statement File
            <input value={stmtPath} readOnly placeholder="Browse for Fidelity CSV, QFX, OFX, QIF, or PDF..." />
          </label>
          <button className="btn btn-primary" disabled={busy} onClick={browseStatement}>
            {busy ? 'Scanning...' : 'Browse Statement...'}
          </button>
        </div>

        {modalError && (
          <div style={{ padding: 10, borderRadius: 6, border: '1px solid var(--red, #ef4444)', background: 'rgba(239,68,68,0.12)', marginBottom: 12, fontSize: 12.5 }}>
            {modalError}
          </div>
        )}

        {mode === 'positions' && posPreview && (
          <div>
            <div className="grid-4" style={{ marginBottom: 12 }}>
              <div className="kpi-card">
                <div className="kpi-label">Statement Total</div>
                <div className="kpi-value tabular">{fmtUsd(posPreview.statement_total_value)}</div>
              </div>
              <div className="kpi-card">
                <div className="kpi-label">Current MimirWell</div>
                <div className="kpi-value tabular">{fmtUsd(posPreview.current_total_value)}</div>
              </div>
              <div className="kpi-card">
                <div className="kpi-label">Delta</div>
                <div className={`kpi-value tabular ${parseFloat(posPreview.delta_total_value) >= 0 ? 'pos' : 'neg'}`}>
                  {fmtUsd(posPreview.delta_total_value)}
                </div>
              </div>
              <div className="kpi-card">
                <div className="kpi-label">Diff Summary</div>
                <div style={{ fontSize: 12.5, fontWeight: 600, marginTop: 4 }}>
                  {posPreview.new_count} New · {posPreview.changed_count} Changed · {posPreview.matched_count} Matched · {posPreview.missing_count} Missing
                </div>
              </div>
            </div>

            <div className="row" style={{ gap: 12, marginBottom: 10 }}>
              <label style={{ width: 170 }}>
                Statement Date
                <input type="date" value={posStmtDate} onChange={(e) => setPosStmtDate(e.target.value)} />
              </label>
              {(posPreview.detected_account_number || posPreview.detected_account_name) && (
                <div style={{ fontSize: 12, color: 'var(--muted)' }}>
                  Detected in file: <strong>{posPreview.detected_account_name}</strong> ({posPreview.detected_account_number})
                </div>
              )}
            </div>

            {posPreview.is_rollup_parent && posPreview.items.some((it) => it.needs_new_subaccount) && (
              <div style={{ padding: 8, borderRadius: 6, border: '1px solid var(--amber)', background: 'var(--amber-soft)', marginBottom: 10, fontSize: 12 }}>
                <strong>New Sub-Account Prompt:</strong> Some statement positions do not match an existing sub-account under this rollup. Confirm or edit the new sub-account name(s) below (or pick an existing sub-account) before applying.
              </div>
            )}

            <div style={{ maxHeight: 340, overflowY: 'auto', border: '1px solid var(--border)', borderRadius: 6, marginBottom: 12 }}>
              <table>
                <thead>
                  <tr>
                    <th style={{ width: 32 }}>Apply</th>
                    <th>Ticker</th>
                    {posPreview.is_rollup_parent && <th>Target Sub-Account</th>}
                    <th>Status</th>
                    <th className="num">Cur Shares</th>
                    <th className="num">Stmt Shares</th>
                    <th className="num">Stmt Price</th>
                    <th className="num">Cur Value</th>
                    <th className="num">Stmt Value</th>
                    <th className="num">Delta ($)</th>
                  </tr>
                </thead>
                <tbody>
                  {posPreview.items.map((it) => {
                    const isMissing = it.status === 'missing_on_statement';
                    const checked = isMissing
                      ? !!(it.cur_holding_id && posRemoveChecked[it.cur_holding_id])
                      : !!posApplyChecked[it.ticker];
                    const childSubs = tree.filter((n) => n.account.parent_id === targetAcctId);
                    const subMapEntry = posSubacctMap[it.ticker] ?? { targetId: it.resolved_account_id ?? '', newName: it.suggested_subaccount_name };
                    return (
                      <tr key={`${it.ticker}-${it.status}`}>
                        <td>
                          <input
                            type="checkbox"
                            checked={checked}
                            disabled={it.status === 'matched'}
                            onChange={(e) => {
                              if (isMissing && it.cur_holding_id) {
                                setPosRemoveChecked((p) => ({ ...p, [it.cur_holding_id!]: e.target.checked }));
                              } else {
                                setPosApplyChecked((p) => ({ ...p, [it.ticker]: e.target.checked }));
                              }
                            }}
                          />
                        </td>
                        <td>
                          <strong>{it.ticker}</strong>
                          <div style={{ fontSize: 11, color: 'var(--muted)' }}>{it.description}</div>
                        </td>
                        {posPreview.is_rollup_parent && (
                          <td style={{ minWidth: 210 }}>
                            {isMissing ? (
                              <span style={{ fontSize: 11.5, color: 'var(--muted)' }}>{it.resolved_account_name}</span>
                            ) : (
                              <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
                                <select
                                  value={subMapEntry.targetId}
                                  onChange={(e) =>
                                    setPosSubacctMap((p) => ({
                                      ...p,
                                      [it.ticker]: { targetId: e.target.value, newName: p[it.ticker]?.newName || it.suggested_subaccount_name },
                                    }))
                                  }
                                  style={{ fontSize: 11.5 }}
                                >
                                  <option value="">+ Create New Sub-Account...</option>
                                  {childSubs.map((c) => (
                                    <option key={c.account.id} value={c.account.id}>
                                      {c.account.name}
                                    </option>
                                  ))}
                                </select>
                                {!subMapEntry.targetId && (
                                  <input
                                    value={subMapEntry.newName}
                                    onChange={(e) =>
                                      setPosSubacctMap((p) => ({
                                        ...p,
                                        [it.ticker]: { targetId: '', newName: e.target.value },
                                      }))
                                    }
                                    placeholder="New sub-account name"
                                    style={{ fontSize: 11.5, borderColor: 'var(--amber)' }}
                                  />
                                )}
                              </div>
                            )}
                          </td>
                        )}
                        <td>
                          <span
                            className={`badge ${
                              it.status === 'matched'
                                ? 'badge-buy'
                                : it.status === 'missing_on_statement'
                                  ? 'badge-sell'
                                  : 'badge-hold'
                            }`}
                          >
                            {it.status === 'missing_on_statement' ? 'MISSING (REMOVE?)' : it.status.toUpperCase()}
                          </span>
                        </td>
                        <td className="num tabular">{parseFloat(it.cur_shares).toFixed(3)}</td>
                        <td className="num tabular">{parseFloat(it.stmt_shares).toFixed(3)}</td>
                        <td className="num tabular">{fmtUsd(it.stmt_price)}</td>
                        <td className="num tabular">{fmtUsd(it.cur_value)}</td>
                        <td className="num tabular">{fmtUsd(it.stmt_value)}</td>
                        <td className={`num tabular ${parseFloat(it.delta_value) >= 0 ? 'pos' : 'neg'}`}>
                          {fmtUsd(it.delta_value)}
                        </td>
                      </tr>
                    );
                  })}
                </tbody>
              </table>
            </div>

            <div className="row" style={{ justifyContent: 'flex-end', gap: 8 }}>
              <button className="btn" onClick={onClose}>Cancel</button>
              <button className="btn btn-primary" disabled={busy} onClick={applyPositions}>
                Apply &amp; Reconcile Positions
              </button>
            </div>
          </div>
        )}

        {mode === 'transactions' && txPreview && (
          <div>
            <div className="form-grid" style={{ marginBottom: 10 }}>
              <label>
                Statement Date
                <input type="date" value={txStmtDate} onChange={(e) => setTxStmtDate(e.target.value)} />
              </label>
              <label>
                Statement Ending Balance ($)
                <input className="tabular" value={txEndingBal} onChange={(e) => setTxEndingBal(e.target.value)} placeholder="Optional" />
              </label>
              <label>
                Default Offset Category (for New Rows)
                <select value={offsetAcctId} onChange={(e) => setOffsetAcctId(e.target.value)}>
                  {tree
                    .filter((n) => ['Expense', 'Income', 'Equity', 'Asset'].includes(n.account.account_type))
                    .map((n) => (
                      <option key={n.account.id} value={n.account.id}>
                        {n.full_path}
                      </option>
                    ))}
                </select>
              </label>
            </div>

            <div style={{ fontSize: 12, color: 'var(--muted)', marginBottom: 8 }}>
              Found {txPreview.candidates.length} statement row(s):{' '}
              <strong>{txPreview.candidates.filter((c) => !!c.matched_tx_id).length}</strong> matched in ledger (will mark R),{' '}
              <strong>{txPreview.candidates.filter((c) => !c.matched_tx_id).length}</strong> new (will import if checked).
            </div>

            <div style={{ maxHeight: 320, overflowY: 'auto', border: '1px solid var(--border)', borderRadius: 6, marginBottom: 12 }}>
              <table>
                <thead>
                  <tr>
                    <th style={{ width: 32 }}>Inc</th>
                    <th>Date</th>
                    <th>Description</th>
                    <th>Match Status</th>
                    <th className="num">Amount</th>
                  </tr>
                </thead>
                <tbody>
                  {txPreview.candidates.map((c) => (
                    <tr key={c.row_index}>
                      <td>
                        <input
                          type="checkbox"
                          checked={!!txChecked[c.row_index]}
                          onChange={(e) => setTxChecked((p) => ({ ...p, [c.row_index]: e.target.checked }))}
                        />
                      </td>
                      <td className="tabular">{c.date}</td>
                      <td>{c.description}</td>
                      <td>
                        {c.matched_tx_id ? (
                          <span className="badge badge-buy">MATCHED ({c.matched_reconcile_state || 'C'}) → R</span>
                        ) : (
                          <span className="badge badge-hold">NEW → IMPORT</span>
                        )}
                      </td>
                      <td className={`num tabular ${parseFloat(c.amount) < 0 ? 'neg' : 'pos'}`}>
                        {fmtUsd(c.amount)}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>

            <div className="row" style={{ justifyContent: 'flex-end', gap: 8 }}>
              <button className="btn" onClick={onClose}>Cancel</button>
              <button className="btn btn-primary" disabled={busy} onClick={applyTransactions}>
                Reconcile Statement
              </button>
            </div>
          </div>
        )}

        {sessions.length > 0 && (
          <div style={{ marginTop: 14, paddingTop: 10, borderTop: '1px solid var(--border)', fontSize: 11.5, color: 'var(--muted)' }}>
            <strong>Recent Reconciliations:</strong>{' '}
            {sessions.slice(0, 4).map((s) => `${s.statement_date} (${fmtUsd(s.ending_balance)}, ${s.cleared_count} items)`).join(' · ')}
          </div>
        )}
      </div>
    </div>
  );
}
