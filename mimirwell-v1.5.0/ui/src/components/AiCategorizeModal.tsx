import React, { useEffect, useState } from 'react';
import {
  api,
  AccountTreeNode,
  AiCategoryApplyItem,
  AiCategorySuggestion,
  RegisterRow,
} from '../api';

interface Props {
  open: boolean;
  onClose: () => void;
  contextAccountId: string | null;
  rows: RegisterRow[];
  tree: AccountTreeNode[];
  notify: (msg: string) => void;
  onApplied: () => Promise<void>;
}

interface RowDraft {
  checked: boolean;
  txId: string;
  date: string;
  description: string;
  amount: string;
  targetAccountId: string; // '' if creating new
  createAccountName: string;
  createAccountType: string;
  normalizedPayee: string;
  saveRule: boolean;
  confidence: number;
  reason: string;
  source: string;
}

export const AiCategorizeModal: React.FC<Props> = ({
  open,
  onClose,
  contextAccountId,
  rows,
  tree,
  notify,
  onApplied,
}) => {
  const [allowAutoCreate, setAllowAutoCreate] = useState(true);
  const [onlyNeedsReview, setOnlyNeedsReview] = useState(false);
  const [loading, setLoading] = useState(false);
  const [applying, setApplying] = useState(false);
  const [drafts, setDrafts] = useState<RowDraft[]>([]);
  const [batchAll, setBatchAll] = useState(true);
  const [batchPage, setBatchPage] = useState(0);

  const categoryAccounts = tree.filter(
    (n) => n.account.account_type === 'Expense' || n.account.account_type === 'Income'
  );

  useEffect(() => {
    if (open) {
      api.getAiConfig().then((c) => setAllowAutoCreate(c.allow_auto_create_accounts)).catch(() => {});
      setDrafts([]);
    }
  }, [open]);

  if (!open) return null;

  const filteredRows = onlyNeedsReview ? rows.filter((r) => r.needs_review) : rows;
  const batchSize = 100;
  const totalBatches = Math.max(1, Math.ceil(filteredRows.length / batchSize));
  const safeBatchPage = Math.min(batchPage, totalBatches - 1);
  const targetRows = batchAll
    ? filteredRows
    : filteredRows.slice(safeBatchPage * batchSize, (safeBatchPage + 1) * batchSize);

  const runSuggestions = async () => {
    if (targetRows.length === 0) {
      notify('No transactions in current view to categorize.');
      return;
    }
    setLoading(true);
    try {
      const inputs = targetRows.map((r) => ({
        item_id: r.id,
        date: r.date,
        description: r.description,
        memo: r.splits[0]?.memo ?? '',
        amount: r.account_amount,
      }));
      const res: AiCategorySuggestion[] = await api.suggestAiCategories(inputs, allowAutoCreate);
      const byId = new Map(res.map((s) => [s.item_id, s]));
      const next: RowDraft[] = targetRows.map((r) => {
        const s = byId.get(r.id);
        return {
          checked: Boolean(s && (s.matched_account_id || s.proposed_new_account_name)),
          txId: r.id,
          date: r.date,
          description: r.description,
          amount: r.account_amount,
          targetAccountId: s?.matched_account_id ?? '',
          createAccountName: s?.proposed_new_account_name ?? '',
          createAccountType: s?.proposed_account_type ?? 'Expense',
          normalizedPayee: s?.normalized_payee ?? '',
          saveRule: false,
          confidence: s?.confidence ?? 0,
          reason: s?.reason ?? '',
          source: s?.source ?? '',
        };
      });
      setDrafts(next);
      notify(`Generated ${next.length} category suggestion(s).`);
    } catch (e) {
      notify(`AI categorization failed: ${e}`);
    } finally {
      setLoading(false);
    }
  };

  const applySelected = async () => {
    const selected = drafts.filter((d) => d.checked && (d.targetAccountId || d.createAccountName.trim()));
    if (selected.length === 0) {
      notify('Select at least one transaction with a category.');
      return;
    }
    setApplying(true);
    try {
      const payload: AiCategoryApplyItem[] = selected.map((d) => ({
        tx_id: d.txId,
        target_account_id: d.targetAccountId || null,
        create_account_name: d.targetAccountId ? null : d.createAccountName.trim() || null,
        create_account_type: d.createAccountType || 'Expense',
        normalized_payee: d.normalizedPayee.trim() || null,
        save_smart_rule: d.saveRule,
        rule_pattern: d.saveRule ? d.description : null,
      }));
      const res = await api.applyAiCategories(contextAccountId, payload);
      notify(
        `Applied AI categories: ${res.updated_transactions} transaction(s) updated, ${res.created_accounts} new account(s) created, ${res.created_rules} smart rule(s) saved.`
      );
      await onApplied();
      onClose();
    } catch (e) {
      notify(`Apply failed: ${e}`);
    } finally {
      setApplying(false);
    }
  };

  return (
    <div
      style={{
        position: 'fixed',
        inset: 0,
        background: 'rgba(0,0,0,0.72)',
        zIndex: 1500,
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        padding: 20,
      }}
    >
      <div
        className="card"
        style={{
          width: 'min(1120px, 96vw)',
          maxHeight: '88vh',
          display: 'flex',
          flexDirection: 'column',
          gap: 12,
          margin: 0,
        }}
      >
        <div className="header-row">
          <div>
            <h2 style={{ margin: 0 }}>AI Smart Categorization — Existing Account Register</h2>
            <div style={{ fontSize: 12, color: 'var(--muted)', marginTop: 2 }}>
              Uses your configured AI provider (or offline heuristics) to categorize all {filteredRows.length} visible transactions (or page in batches of {batchSize}), optionally creating missing Expense/Income accounts.
            </div>
          </div>
          <button className="btn" onClick={onClose}>Close</button>
        </div>

        <div style={{ display: 'flex', gap: 14, flexWrap: 'wrap', alignItems: 'center', fontSize: 13 }}>
          <label style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
            <input
              type="checkbox"
              checked={onlyNeedsReview}
              onChange={(e) => setOnlyNeedsReview(e.target.checked)}
            />
            Needs Review only
          </label>
          <label style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
            <input
              type="checkbox"
              checked={allowAutoCreate}
              onChange={(e) => setAllowAutoCreate(e.target.checked)}
            />
            Allow proposing new Expense/Income accounts
          </label>
          <label style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
            <input
              type="checkbox"
              checked={batchAll}
              onChange={(e) => { setBatchAll(e.target.checked); setBatchPage(0); }}
            />
            All visible ({filteredRows.length})
          </label>
          {!batchAll && totalBatches > 1 && (
            <div style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
              <button className="btn btn-sm" disabled={safeBatchPage <= 0} onClick={() => setBatchPage((p) => Math.max(0, p - 1))}>Prev</button>
              <span style={{ fontSize: 12, color: 'var(--muted)' }}>Batch {safeBatchPage + 1}/{totalBatches}</span>
              <button className="btn btn-sm" disabled={safeBatchPage >= totalBatches - 1} onClick={() => setBatchPage((p) => Math.min(totalBatches - 1, p + 1))}>Next</button>
            </div>
          )}
          <button className="btn btn-primary" disabled={loading} onClick={runSuggestions}>
            {loading ? 'Analyzing...' : `Analyze ${targetRows.length} Transaction(s)`}
          </button>
          {drafts.length > 0 && (
            <button
              className="btn btn-sm"
              onClick={() => setDrafts((prev) => prev.map((d) => ({ ...d, saveRule: true })))}
            >
              Check All "Save Rule"
            </button>
          )}
        </div>

        <div style={{ overflowY: 'auto', flex: 1, border: '1px solid var(--border)', borderRadius: 6 }}>
          <table>
            <thead>
              <tr>
                <th style={{ width: 32 }}>✓</th>
                <th>Date</th>
                <th>Description / Normalized Payee</th>
                <th style={{ textAlign: 'right' }}>Amount</th>
                <th>Suggested Category / New Account</th>
                <th>Conf.</th>
                <th>Rule</th>
              </tr>
            </thead>
            <tbody>
              {drafts.length === 0 ? (
                <tr>
                  <td colSpan={7} style={{ textAlign: 'center', color: 'var(--muted)', padding: 24 }}>
                    Click <b>Analyze</b> above to run AI Smart Categorization on the current register.
                  </td>
                </tr>
              ) : (
                drafts.map((d, idx) => (
                  <tr key={d.txId}>
                    <td>
                      <input
                        type="checkbox"
                        checked={d.checked}
                        onChange={(e) =>
                          setDrafts((prev) =>
                            prev.map((x, i) => (i === idx ? { ...x, checked: e.target.checked } : x))
                          )
                        }
                      />
                    </td>
                    <td style={{ whiteSpace: 'nowrap' }}>{d.date}</td>
                    <td>
                      <div><b>{d.description}</b></div>
                      <input
                        value={d.normalizedPayee}
                        placeholder="Optional clean payee..."
                        style={{ fontSize: 11, marginTop: 3, width: '100%' }}
                        onChange={(e) =>
                          setDrafts((prev) =>
                            prev.map((x, i) => (i === idx ? { ...x, normalizedPayee: e.target.value } : x))
                          )
                        }
                      />
                    </td>
                    <td style={{ textAlign: 'right', fontFamily: 'monospace', whiteSpace: 'nowrap' }}>{d.amount}</td>
                    <td>
                      <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
                        <select
                          value={d.targetAccountId}
                          onChange={(e) =>
                            setDrafts((prev) =>
                              prev.map((x, i) =>
                                i === idx ? { ...x, targetAccountId: e.target.value } : x
                              )
                            )
                          }
                        >
                          <option value="">
                            {d.createAccountName
                              ? `[+ Create New ${d.createAccountType}] ${d.createAccountName}`
                              : '-- Select existing or type new below --'}
                          </option>
                          {categoryAccounts.map((a) => (
                            <option key={a.account.id} value={a.account.id}>
                              [{a.account.account_type}] {a.full_path}
                            </option>
                          ))}
                        </select>
                        {!d.targetAccountId && (
                          <div style={{ display: 'flex', gap: 4 }}>
                            <input
                              value={d.createAccountName}
                              placeholder="New category name..."
                              style={{ fontSize: 11, flex: 1 }}
                              onChange={(e) =>
                                setDrafts((prev) =>
                                  prev.map((x, i) =>
                                    i === idx ? { ...x, createAccountName: e.target.value } : x
                                  )
                                )
                              }
                            />
                            <select
                              value={d.createAccountType}
                              style={{ fontSize: 11 }}
                              onChange={(e) =>
                                setDrafts((prev) =>
                                  prev.map((x, i) =>
                                    i === idx ? { ...x, createAccountType: e.target.value } : x
                                  )
                                )
                              }
                            >
                              <option value="Expense">Expense</option>
                              <option value="Income">Income</option>
                            </select>
                          </div>
                        )}
                        <div style={{ fontSize: 10, color: 'var(--muted)' }}>
                          {d.reason} · {d.source}
                        </div>
                      </div>
                    </td>
                    <td style={{ whiteSpace: 'nowrap' }}>
                      <span className={`badge ${d.confidence >= 0.7 ? 'badge-strong' : 'badge-watch'}`}>
                        {Math.round(d.confidence * 100)}%
                      </span>
                    </td>
                    <td style={{ textAlign: 'center' }}>
                      <input
                        type="checkbox"
                        title="Save as Smart Rule for future imports"
                        checked={d.saveRule}
                        onChange={(e) =>
                          setDrafts((prev) =>
                            prev.map((x, i) => (i === idx ? { ...x, saveRule: e.target.checked } : x))
                          )
                        }
                      />
                    </td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>

        <div className="header-row">
          <div style={{ fontSize: 12, color: 'var(--muted)' }}>
            Selected: <b>{drafts.filter((d) => d.checked).length}</b> / {drafts.length}
          </div>
          <div style={{ display: 'flex', gap: 8 }}>
            <button className="btn" onClick={onClose}>Cancel</button>
            <button
              className="btn btn-primary"
              disabled={applying || drafts.filter((d) => d.checked).length === 0}
              onClick={applySelected}
            >
              {applying ? 'Applying...' : 'Apply Selected Categories'}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};
