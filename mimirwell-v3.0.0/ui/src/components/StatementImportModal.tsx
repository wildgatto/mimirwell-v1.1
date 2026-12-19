import React, { useEffect, useMemo, useRef, useState } from 'react';
import {
  AccountTreeNode,
  AiCategorySuggestion,
  api,
  LedgerAccountCandidate,
  OfxAccountMetadata,
  StatementImportDecision,
  StatementImportPreview,
} from '../api';

export function StatementImportModal({
  preview,
  tree,
  standardCategories,
  activeTarget,
  activeOffset,
  stmtEndingBal,
  stmtApplyBal,
  stmtMeta,
  actions,
  setActions,
  manualMatches,
  setManualMatches,
  matchCandidates,
  setMatchCandidates,
  aiSuggestions,
  setAiSuggestions,
  rowOverrides,
  setRowOverrides,
  note,
  setNote,
  notify,
  onClose,
  onApplied,
}: {
  preview: StatementImportPreview | null;
  tree: AccountTreeNode[];
  standardCategories: [string, string][];
  activeTarget: string;
  activeOffset: string;
  stmtEndingBal: string;
  stmtApplyBal: boolean;
  stmtMeta: OfxAccountMetadata | null;
  actions: Record<number, 'import' | 'match' | 'skip'>;
  setActions: React.Dispatch<React.SetStateAction<Record<number, 'import' | 'match' | 'skip'>>>;
  manualMatches: Record<number, string>;
  setManualMatches: React.Dispatch<React.SetStateAction<Record<number, string>>>;
  matchCandidates: LedgerAccountCandidate[];
  setMatchCandidates: React.Dispatch<React.SetStateAction<LedgerAccountCandidate[]>>;
  aiSuggestions: Record<number, AiCategorySuggestion>;
  setAiSuggestions: React.Dispatch<React.SetStateAction<Record<number, AiCategorySuggestion>>>;
  rowOverrides: Record<number, { offsetAccountId: string; createName: string; createType: string }>;
  setRowOverrides: React.Dispatch<
    React.SetStateAction<Record<number, { offsetAccountId: string; createName: string; createType: string }>>
  >;
  note: string | null;
  setNote: React.Dispatch<React.SetStateAction<string | null>>;
  notify: (msg: string) => void;
  onClose: () => void;
  onApplied: () => Promise<void>;
}) {
  const [aiBusy, setAiBusy] = useState(false);
  const [aiProgress, setAiProgress] = useState<{ done: number; total: number; label: string } | null>(null);
  const cancelRef = useRef(false);
  const [busy, setBusy] = useState(false);
  const [targetOverrides, setTargetOverrides] = useState<Record<number, string>>({});
  const [quickAcct, setQuickAcct] = useState<{
    rowIndex: number;
    name: string;
    accountType: string;
    assetCategory: string;
  } | null>(null);

  useEffect(() => {
    setTargetOverrides({});
  }, [preview, activeTarget]);

  const { parentNode, childTargetNodes } = useMemo(() => {
    const parent = tree.find((n) => n.account.id === activeTarget) ?? null;
    if (!parent) return { parentNode: null, childTargetNodes: [] as AccountTreeNode[] };
    const parentMap = new Map<string, string | null>();
    tree.forEach((n) => parentMap.set(n.account.id, n.account.parent_id ?? null));
    const isDescendant = (id: string): boolean => {
      let cur = parentMap.get(id) ?? null;
      const seen = new Set<string>();
      while (cur && !seen.has(cur)) {
        if (cur === activeTarget) return true;
        seen.add(cur);
        cur = parentMap.get(cur) ?? null;
      }
      return false;
    };
    const children = tree.filter((n) => !n.account.closed && isDescendant(n.account.id));
    return { parentNode: parent, childTargetNodes: children };
  }, [tree, activeTarget]);

  if (!preview) return null;

  const autoMatchedSubCount =
    childTargetNodes.length > 0
      ? preview.candidates.filter((c) => Boolean(c.matched_target_account_id)).length
      : 0;

  const runCategorize = async (forceOffline: boolean) => {
    const toCategorize = preview.candidates.filter(
      (c) => (actions[c.row_index] ?? 'import') === 'import' && !c.matched_tx_id && !manualMatches[c.row_index],
    );
    if (toCategorize.length === 0) {
      setNote('No rows marked "Import as New" to categorize.');
      return;
    }
    cancelRef.current = false;
    setAiBusy(true);
    const modeLabel = forceOffline ? 'Offline' : 'AI';
    setAiProgress({ done: 0, total: toCategorize.length, label: modeLabel });
    setNote(`${modeLabel} categorizing ${toCategorize.length} row(s)...`);
    let offlineFallback = forceOffline;
    let doneCount = 0;
    const chunkSize = 15;
    try {
      for (let i = 0; i < toCategorize.length; i += chunkSize) {
        if (cancelRef.current) {
          setNote(`Categorization cancelled after ${doneCount}/${toCategorize.length} row(s).`);
          break;
        }
        const slice = toCategorize.slice(i, i + chunkSize);
        const inputs = slice.map((c) => ({
          item_id: String(c.row_index),
          date: c.date,
          description: c.description,
          memo: c.memo,
          amount: String(c.amount),
        }));
        const suggs = await api.suggestAiCategories(inputs, true, offlineFallback);
        if (!offlineFallback && suggs.some((s) => s.source.includes('AI fallback'))) {
          offlineFallback = true;
        }
        setAiSuggestions((prev) => {
          const next = { ...prev };
          suggs.forEach((s) => {
            next[Number(s.item_id)] = s;
          });
          return next;
        });
        doneCount += slice.length;
        setAiProgress({
          done: doneCount,
          total: toCategorize.length,
          label: offlineFallback ? 'Offline Fallback' : modeLabel,
        });
      }
      if (!cancelRef.current) {
        setNote(
          `Categorized ${doneCount} row(s) (${offlineFallback ? 'Offline Heuristics' : 'AI'}). Review or adjust per-row categories below, then click "Confirm & Apply".`,
        );
      }
    } catch (e) {
      setNote(`Categorization error: ${e}`);
    } finally {
      setAiBusy(false);
      setAiProgress(null);
    }
  };

  return (
    <div className="modal-backdrop" role="dialog" aria-modal="true" aria-label="Review statement matches">
      <div
        className="card"
        style={{
          width: 'min(1060px, 95vw)',
          maxHeight: '88vh',
          display: 'flex',
          flexDirection: 'column',
          gap: 12,
          margin: 0,
        }}
      >
        <div className="row" style={{ justifyContent: 'space-between' }}>
          <div>
            <h2 style={{ margin: 0 }}>
              Review Statement Matches — {preview.file_name} ({preview.format})
            </h2>
            <div style={{ fontSize: 12, color: 'var(--muted)', marginTop: 4 }}>
              Found <b>{preview.total_rows}</b> rows:{' '}
              <span className="badge badge-strong">{preview.new_count} New</span>{' '}
              <span className="badge badge-watch">{preview.matched_count} Potential Matches</span>{' '}
              <span className="badge badge-hold">{preview.duplicate_count} Exact Duplicates</span>
              {childTargetNodes.length > 0 && (
                <>
                  {' '}
                  <span className="badge" style={{ background: 'var(--sky-soft)', color: 'var(--sky)' }}>
                    {autoMatchedSubCount}/{preview.total_rows} Sub-Account Matched
                  </span>
                </>
              )}
            </div>
          </div>
          <button className="btn" onClick={onClose}>Close</button>
        </div>

        <div className="row" style={{ fontSize: 12 }}>
          <span style={{ color: 'var(--muted)' }}>Set Row Actions:</span>
          <button
            className="btn"
            onClick={() => {
              const next: Record<number, 'import' | 'match' | 'skip'> = {};
              preview.candidates.forEach((c) => {
                next[c.row_index] = c.default_action === 'match' || c.default_action === 'skip' ? c.default_action : 'import';
              });
              setActions(next);
              setNote('Row actions reset to recommended defaults.');
            }}
          >
            Recommended
          </button>
          <button
            className="btn"
            onClick={() => {
              const next: Record<number, 'import' | 'match' | 'skip'> = {};
              preview.candidates.forEach((c) => {
                next[c.row_index] = c.match_status === 'new' ? 'import' : 'skip';
              });
              setActions(next);
              setNote('Set new rows to Import and all matches/duplicates to Skip.');
            }}
          >
            New Only (Skip Matches)
          </button>
          <button
            className="btn"
            onClick={() => {
              const next: Record<number, 'import' | 'match' | 'skip'> = {};
              preview.candidates.forEach((c) => {
                next[c.row_index] = 'import';
              });
              setActions(next);
              setNote(`Set all ${preview.candidates.length} rows to Import as New.`);
            }}
          >
            Mark All as New
          </button>
          <button
            className="btn"
            onClick={() => {
              const next: Record<number, 'import' | 'match' | 'skip'> = {};
              preview.candidates.forEach((c) => {
                next[c.row_index] = 'skip';
              });
              setActions(next);
              setNote('All rows set to Skip.');
            }}
          >
            Skip All
          </button>
          <button className="btn btn-primary" disabled={aiBusy || busy} onClick={() => runCategorize(false)}>
            {aiBusy ? 'Categorizing...' : 'AI Suggest Categories'}
          </button>
          <button className="btn" disabled={aiBusy || busy} onClick={() => runCategorize(true)}>
            Offline Categorize
          </button>
          {aiBusy && (
            <button className="btn" onClick={() => { cancelRef.current = true; }}>
              Cancel
            </button>
          )}
        </div>

        {aiProgress && (
          <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
            <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 12 }}>
              <span>
                <b>{aiProgress.label}:</b> {aiProgress.done} / {aiProgress.total} rows processed
              </span>
              <span>{Math.round((aiProgress.done / Math.max(1, aiProgress.total)) * 100)}%</span>
            </div>
            <div className="gauge-bar">
              <div
                className="gauge-fill"
                style={{
                  width: `${Math.round((aiProgress.done / Math.max(1, aiProgress.total)) * 100)}%`,
                  background: 'var(--sky)',
                }}
              />
            </div>
          </div>
        )}

        {quickAcct && (
          <div
            className="row"
            style={{
              padding: 10,
              borderRadius: 6,
              border: '1px solid var(--sky)',
              background: 'var(--sky-soft)',
              fontSize: 12,
            }}
          >
            <strong>New Account / Transfer Target:</strong>
            <input
              placeholder="Account name (e.g. Savings, Roth IRA, Travel Card)"
              value={quickAcct.name}
              onChange={(e) => setQuickAcct({ ...quickAcct, name: e.target.value })}
              style={{ minWidth: 220 }}
            />
            <select
              value={quickAcct.accountType}
              onChange={(e) => setQuickAcct({ ...quickAcct, accountType: e.target.value })}
            >
              <option value="Asset">Asset (Bank / Transfer)</option>
              <option value="Investment">Investment (Brokerage / IRA)</option>
              <option value="Liability">Liability (Credit Card / Loan)</option>
              <option value="Expense">Expense Category</option>
              <option value="Income">Income Category</option>
            </select>
            <button
              className="btn btn-primary"
              onClick={() => {
                const clean = quickAcct.name.trim();
                if (!clean) {
                  notify('Enter an account name.');
                  return;
                }
                setRowOverrides((prev) => ({
                  ...prev,
                  [quickAcct.rowIndex]: {
                    offsetAccountId: '',
                    createName: clean,
                    createType: quickAcct.accountType,
                  },
                }));
                setNote(`Will auto-create ${quickAcct.accountType} account "${clean}" on Apply.`);
                setQuickAcct(null);
              }}
            >
              Assign to Row
            </button>
            <button className="btn" onClick={() => setQuickAcct(null)}>Cancel</button>
          </div>
        )}

        {note && (
          <div
            style={{
              fontSize: 12,
              padding: '6px 10px',
              borderRadius: 6,
              background: 'var(--sky-soft)',
              border: '1px solid var(--sky)',
            }}
          >
            {note}
          </div>
        )}

        <div style={{ overflowY: 'auto', flex: 1, border: '1px solid var(--border)', borderRadius: 6 }}>
          <table>
            <thead>
              <tr>
                <th>Date</th>
                <th>Statement Entry</th>
                {childTargetNodes.length > 0 && <th>Target Sub-Account</th>}
                <th className="num">Amount</th>
                <th>Category / Transfer Account</th>
                <th>Existing Ledger Match</th>
                <th>Action</th>
              </tr>
            </thead>
            <tbody>
              {preview.candidates.map((c) => {
                const act = actions[c.row_index] ?? 'import';
                const ov = rowOverrides[c.row_index];
                const sugg = aiSuggestions[c.row_index];
                const selectedVal = ov
                  ? ov.offsetAccountId
                    ? `acct:${ov.offsetAccountId}`
                    : `new:${ov.createType}:${ov.createName}`
                  : sugg?.matched_account_id
                    ? `acct:${sugg.matched_account_id}`
                    : sugg?.proposed_new_account_name
                      ? `new:${sugg.proposed_account_type}:${sugg.proposed_new_account_name}`
                      : c.suggested_account_id
                        ? `acct:${c.suggested_account_id}`
                        : '';
                const catNodes = tree.filter(
                  (n) => n.account.account_type === 'Expense' || n.account.account_type === 'Income',
                );
                const xferNodes = tree.filter(
                  (n) =>
                    (n.account.account_type === 'Asset' || n.account.account_type === 'Liability') &&
                    n.account.id !== activeTarget,
                );
                return (
                  <tr key={c.row_index}>
                    <td style={{ whiteSpace: 'nowrap' }}>{c.date}</td>
                    <td>
                      <div><b>{c.description}</b></div>
                      {c.memo && <div style={{ fontSize: 11, color: 'var(--muted)' }}>{c.memo}</div>}
                      {c.suggested_account_name && (
                        <div style={{ fontSize: 11, color: 'var(--accent)', marginTop: 2 }}>
                          Auto-Rule: <b>{c.suggested_account_name}</b>
                          {c.suggested_payee ? ` (Payee: ${c.suggested_payee})` : ''}
                          {c.has_split_template ? ' · Split Template' : ''}
                        </div>
                      )}
                      {sugg && (
                        <div style={{ fontSize: 10, color: 'var(--muted)', marginTop: 2 }}>
                          {sugg.source} · {Math.round(sugg.confidence * 100)}%
                        </div>
                      )}
                    </td>
                    {childTargetNodes.length > 0 && (
                      <td style={{ minWidth: 180 }}>
                        <select
                          style={{ width: '100%', fontSize: 12 }}
                          value={targetOverrides[c.row_index] ?? c.matched_target_account_id ?? activeTarget}
                          onChange={(e) => {
                            const v = e.target.value;
                            setTargetOverrides((prev) => ({ ...prev, [c.row_index]: v }));
                          }}
                        >
                          <option value={activeTarget}>
                            [Parent] {parentNode?.account.name ?? 'Selected Account'}
                          </option>
                          {childTargetNodes.map((n) => (
                            <option key={n.account.id} value={n.account.id}>
                              {n.account.name}
                            </option>
                          ))}
                        </select>
                        {!targetOverrides[c.row_index] && c.matched_target_account_name && (
                          <div style={{ fontSize: 10, color: 'var(--accent)', marginTop: 2 }}>
                            Auto-matched under {parentNode?.account.name}
                          </div>
                        )}
                      </td>
                    )}
                    <td className="num" style={{ whiteSpace: 'nowrap', fontFamily: 'monospace' }}>{c.amount}</td>
                    <td style={{ minWidth: 210 }}>
                      {act === 'import' ? (
                        <select
                          style={{ width: '100%', fontSize: 12 }}
                          value={selectedVal}
                          onChange={(e) => {
                            const v = e.target.value;
                            if (v === '__create__') {
                              setQuickAcct({
                                rowIndex: c.row_index,
                                name: '',
                                accountType: Number(c.amount) > 0 ? 'Income' : 'Asset',
                                assetCategory: 'Cash',
                              });
                              return;
                            }
                            if (!v) {
                              setRowOverrides((prev) => {
                                const next = { ...prev };
                                delete next[c.row_index];
                                return next;
                              });
                            } else if (v.startsWith('acct:')) {
                              setRowOverrides((prev) => ({
                                ...prev,
                                [c.row_index]: { offsetAccountId: v.slice(5), createName: '', createType: '' },
                              }));
                            } else if (v.startsWith('new:')) {
                              const parts = v.split(':');
                              setRowOverrides((prev) => ({
                                ...prev,
                                [c.row_index]: {
                                  offsetAccountId: '',
                                  createType: parts[1] || 'Expense',
                                  createName: parts.slice(2).join(':'),
                                },
                              }));
                            }
                          }}
                        >
                          <option value="">Default Offset Account</option>
                          {selectedVal.startsWith('new:') &&
                            !standardCategories.some(([n, t]) => `new:${t}:${n}` === selectedVal) && (
                              <option value={selectedVal}>
                                + New ({selectedVal.split(':')[1]}): {selectedVal.split(':').slice(2).join(':')}
                              </option>
                            )}
                          <option value="__create__">+ Create New Account / Transfer...</option>
                          <optgroup label="Existing Categories (Expense / Income)">
                            {catNodes.map((n) => (
                              <option key={n.account.id} value={`acct:${n.account.id}`}>{n.full_path}</option>
                            ))}
                          </optgroup>
                          <optgroup label="Transfer to Account (Asset / Liability)">
                            {xferNodes.map((n) => (
                              <option key={n.account.id} value={`acct:${n.account.id}`}>[Transfer] {n.full_path}</option>
                            ))}
                          </optgroup>
                          <optgroup label="Standard Categories (+ Auto-Create)">
                            {standardCategories.map(([name, kind]) => (
                              <option key={`${kind}:${name}`} value={`new:${kind}:${name}`}>
                                + {name} ({kind})
                              </option>
                            ))}
                          </optgroup>
                        </select>
                      ) : (
                        <span style={{ fontSize: 11, color: 'var(--muted)' }}>—</span>
                      )}
                    </td>
                    <td>
                      {c.match_status === 'exact_fitid' && (
                        <div>
                          <span className="badge badge-hold">Exact Duplicate (FITID)</span>
                          <div style={{ fontSize: 11, color: 'var(--muted)', marginTop: 2 }}>
                            {c.matched_date} — {c.matched_description} ({c.matched_amount}, {c.matched_reconcile_state})
                          </div>
                        </div>
                      )}
                      {c.match_status === 'potential_match' && (
                        <div>
                          <span className="badge badge-watch">Existing Entry Match</span>
                          <div style={{ fontSize: 11, color: 'var(--muted)', marginTop: 2 }}>
                            {c.matched_date} — {c.matched_description} ({c.matched_amount}, {c.matched_reconcile_state})
                          </div>
                        </div>
                      )}
                      {c.match_status === 'new' && <span className="badge badge-strong">New Entry</span>}
                    </td>
                    <td>
                      <select
                        value={act}
                        onChange={(e) => {
                          const v = e.target.value as 'import' | 'match' | 'skip';
                          setActions({ ...actions, [c.row_index]: v });
                          if (v === 'match' && matchCandidates.length === 0 && activeTarget) {
                            api.listAccountMatchCandidates(activeTarget, 150).then(setMatchCandidates).catch(() => {});
                          }
                        }}
                      >
                        <option value="import">Import as New</option>
                        <option value="match">{c.matched_tx_id ? 'Accept Match & Clear (C)' : 'Manual Match & Clear (C)'}</option>
                        <option value="skip">Skip</option>
                      </select>
                      {act === 'match' && !c.matched_tx_id && (
                        <select
                          style={{ marginTop: 4, width: '100%', fontSize: 11 }}
                          value={manualMatches[c.row_index] ?? ''}
                          onChange={(e) => setManualMatches({ ...manualMatches, [c.row_index]: e.target.value })}
                        >
                          <option value="">-- Pick Ledger Entry --</option>
                          {matchCandidates.map((mc) => (
                            <option key={mc.tx_id} value={mc.tx_id}>
                              {mc.date} | {mc.description.slice(0, 28)} | ${mc.amount}
                            </option>
                          ))}
                        </select>
                      )}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>

        <div className="row" style={{ justifyContent: 'space-between' }}>
          <div style={{ fontSize: 12, color: 'var(--muted)' }}>
            Will import <b>{preview.candidates.filter((c) => (actions[c.row_index] ?? 'import') === 'import').length}</b>,{' '}
            match &amp; clear <b>{preview.candidates.filter((c) => actions[c.row_index] === 'match').length}</b>,{' '}
            skip <b>{preview.candidates.filter((c) => actions[c.row_index] === 'skip').length}</b>.
          </div>
          <div className="row">
            <button className="btn" onClick={onClose}>Cancel</button>
            <button
              className="btn btn-primary"
              disabled={busy || aiBusy}
              onClick={async () => {
                setBusy(true);
                setNote(`Applying ${preview.candidates.length} statement row(s)...`);
                try {
                  const decisions: StatementImportDecision[] = preview.candidates.map((c) => {
                    const ov = rowOverrides[c.row_index];
                    const sugg = aiSuggestions[c.row_index];
                    const offsetId = ov
                      ? ov.offsetAccountId || null
                      : sugg?.matched_account_id ?? c.suggested_account_id ?? null;
                    const createName = ov
                      ? ov.offsetAccountId
                        ? null
                        : ov.createName || null
                      : sugg?.matched_account_id || c.suggested_account_id
                        ? null
                        : sugg?.proposed_new_account_name ?? null;
                    const createType = ov ? ov.createType || null : sugg?.proposed_account_type ?? null;
                    const chosenTarget = targetOverrides[c.row_index] ?? c.matched_target_account_id ?? null;
                    return {
                      date: c.date,
                      description: c.description,
                      amount: c.amount,
                      memo: c.memo,
                      fitid: c.fitid,
                      action: actions[c.row_index] ?? 'import',
                      matched_tx_id: manualMatches[c.row_index] || c.matched_tx_id,
                      offset_account_id: offsetId,
                      create_account_name: createName,
                      create_account_type: createType,
                      normalized_payee: sugg?.normalized_payee ?? null,
                      target_account_id: chosenTarget && chosenTarget !== activeTarget ? chosenTarget : null,
                      ticker: c.ticker ?? null,
                      shares: c.shares ?? null,
                      unit_price: c.unit_price ?? null,
                    };
                  });
                  const res = await api.commitStatementImport(activeTarget, activeOffset, decisions);
                  if (stmtApplyBal && stmtEndingBal.trim()) {
                    await api.setAccountEndingBalance(
                      activeTarget,
                      stmtEndingBal.trim(),
                      stmtMeta?.balance_as_of ?? null,
                      Boolean(stmtMeta?.ledger_balance),
                    );
                  }
                  if ((res.failed ?? 0) > 0 && res.imported === 0 && res.matched === 0) {
                    setNote(`Import failed (${res.failed} error(s)): ${res.first_error ?? 'Unknown SQLite error'}`);
                  } else {
                    const failPart = (res.failed ?? 0) > 0 ? `, ${res.failed} failed (${res.first_error ?? ''})` : '';
                    notify(
                      `Statement import complete: ${res.imported} imported, ${res.matched} matched & cleared, ${res.skipped} skipped${failPart}.`,
                    );
                    setNote(null);
                    onClose();
                    await onApplied();
                  }
                } catch (e) {
                  setNote(`Import error: ${e}`);
                  notify(`${e}`);
                } finally {
                  setBusy(false);
                }
              }}
            >
              {aiBusy ? 'Categorizing...' : busy ? 'Importing...' : 'Confirm & Apply'}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
