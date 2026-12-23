import React, { useEffect, useState } from 'react';
import { AccountTreeNode, api, fmtUsd, RegisterRow, SmartRule, SplitInput } from '../api';
import { SearchableAccountCombobox } from './SearchableAccountCombobox';

export interface TxEditorState {
  mode: 'create' | 'edit';
  id?: string;
  fitid?: string | null;
  date: string;
  description: string;
  splits: SplitInput[];
}

export function buildEditTxState(row: RegisterRow): TxEditorState {
  return {
    mode: 'edit',
    id: row.id,
    fitid: row.fitid,
    date: row.date,
    description: row.description,
    splits: row.splits.map((s) => ({
      id: s.id,
      account_id: s.account_id,
      amount: s.amount,
      memo: s.memo,
      reconcile_state: s.reconcile_state || 'N',
    })),
  };
}

export function TransactionEditorPanel({
  txEditor,
  setTxEditor,
  tree,
  onSave,
}: {
  txEditor: TxEditorState;
  setTxEditor: React.Dispatch<React.SetStateAction<TxEditorState | null>>;
  tree: AccountTreeNode[];
  onSave: () => Promise<void>;
}) {
  const [templateRules, setTemplateRules] = useState<SmartRule[]>([]);
  const [selectedRuleId, setSelectedRuleId] = useState('');
  const [templateTotal, setTemplateTotal] = useState(() => {
    const first = Math.abs(Number(txEditor.splits[0]?.amount ?? 0));
    return first > 0 ? first.toFixed(2) : '1000.00';
  });

  useEffect(() => {
    api.listSmartRules().then((rules) => {
      const withTemplates = rules.filter((r) => (r.split_template?.length ?? 0) > 0);
      setTemplateRules(withTemplates);
      if (withTemplates.length > 0 && !selectedRuleId) {
        setSelectedRuleId(withTemplates[0].id);
      }
    }).catch(() => {});
  }, []);

  const applySplitTemplate = () => {
    const rule = templateRules.find((r) => r.id === selectedRuleId);
    if (!rule || !rule.split_template || rule.split_template.length === 0) return;
    const totalCents = Math.round(Math.abs(Number(templateTotal) || 0) * 100);
    if (totalCents <= 0) return;
    const primaryAcctId = txEditor.splits[0]?.account_id || tree[0]?.account.id || '';
    const generated: SplitInput[] = [
      {
        account_id: primaryAcctId,
        amount: (totalCents / 100).toFixed(2),
        memo: rule.normalized_payee || txEditor.description || 'Deposit / Total',
        reconcile_state: 'N',
      },
    ];
    let allocatedCents = 0;
    for (const line of rule.split_template) {
      let lineCents = 0;
      if (line.fixed_amount && Number(line.fixed_amount) !== 0) {
        lineCents = Math.round(Math.abs(Number(line.fixed_amount)) * 100);
      } else if (line.percentage && Number(line.percentage) !== 0) {
        lineCents = Math.round((totalCents * Math.abs(Number(line.percentage))) / 100);
      }
      if (lineCents <= 0) continue;
      allocatedCents += lineCents;
      generated.push({
        account_id: line.account_id,
        amount: (-lineCents / 100).toFixed(2),
        memo: line.memo || '',
        reconcile_state: 'N',
      });
    }
    const remainderCents = totalCents - allocatedCents;
    if (remainderCents !== 0) {
      generated.push({
        account_id: rule.target_account_id,
        amount: (-remainderCents / 100).toFixed(2),
        memo: 'Remainder',
        reconcile_state: 'N',
      });
    }
    setTxEditor({
      ...txEditor,
      description: txEditor.description.trim() ? txEditor.description : (rule.normalized_payee || rule.pattern),
      splits: generated,
    });
  };
  const editorImbalanceCents = txEditor.splits.reduce((acc, s) => {
    const n = Number(s.amount);
    return acc + (Number.isFinite(n) ? Math.round(n * 100) : 0);
  }, 0);

  const autoBalanceLastSplit = () => {
    if (txEditor.splits.length < 2) return;
    const sumExceptLast = txEditor.splits.slice(0, -1).reduce((acc, s) => {
      const n = Number(s.amount);
      return acc + (Number.isFinite(n) ? Math.round(n * 100) : 0);
    }, 0);
    const needed = (-sumExceptLast / 100).toFixed(2);
    setTxEditor({
      ...txEditor,
      splits: txEditor.splits.map((s, idx) => (idx === txEditor.splits.length - 1 ? { ...s, amount: needed } : s)),
    });
  };

  return (
    <div style={{ marginBottom: 16, padding: 12, borderRadius: 8, border: '1px solid var(--sky)', background: 'var(--sky-soft)' }}>
      <div className="row" style={{ justifyContent: 'space-between', marginBottom: 10 }}>
        <strong>{txEditor.mode === 'create' ? 'New Double-Entry Transaction' : 'Edit Transaction & Splits'}</strong>
        <span className={`tabular ${editorImbalanceCents === 0 ? 'pos' : 'neg'}`} style={{ fontSize: 12, fontWeight: 700 }}>
          {editorImbalanceCents === 0 ? 'Balanced ($0.00)' : `Imbalance: ${fmtUsd(editorImbalanceCents / 100)}`}
        </span>
      </div>
      <div style={{ display: 'grid', gridTemplateColumns: '150px 1fr', gap: 8, marginBottom: 10 }}>
        <input type="date" value={txEditor.date} onChange={(e) => setTxEditor({ ...txEditor, date: e.target.value })} />
        <input placeholder="Payee / Description" value={txEditor.description} onChange={(e) => setTxEditor({ ...txEditor, description: e.target.value })} />
      </div>
      {templateRules.length > 0 && (
        <div className="row" style={{ gap: 8, marginBottom: 10, padding: '6px 8px', borderRadius: 6, background: 'var(--surface)', border: '1px solid var(--border)', flexWrap: 'wrap' }}>
          <span style={{ fontSize: 12, fontWeight: 600 }}>Split Template:</span>
          <select value={selectedRuleId} onChange={(e) => setSelectedRuleId(e.target.value)} style={{ minWidth: 200 }}>
            {templateRules.map((r) => (
              <option key={r.id} value={r.id}>
                {r.normalized_payee || r.pattern} ({r.split_template?.length ?? 0} legs → {r.target_account_name})
              </option>
            ))}
          </select>
          <input
            className="tabular"
            style={{ width: 110 }}
            placeholder="Gross $"
            value={templateTotal}
            onChange={(e) => setTemplateTotal(e.target.value)}
          />
          <button type="button" className="btn btn-sm" onClick={applySplitTemplate}>
            Apply Template
          </button>
        </div>
      )}
      <div style={{ display: 'flex', flexDirection: 'column', gap: 6, marginBottom: 10 }}>
        {txEditor.splits.map((sp, idx) => (
          <div key={idx} style={{ display: 'grid', gridTemplateColumns: '1.6fr 1fr 70px 115px auto', gap: 6, alignItems: 'center' }}>
            <SearchableAccountCombobox
              nodes={tree}
              value={sp.account_id}
              onChange={(id) =>
                setTxEditor({
                  ...txEditor,
                  splits: txEditor.splits.map((s, i) => (i === idx ? { ...s, account_id: id } : s)),
                })
              }
              ariaLabel={`Split ${idx + 1} account`}
            />
            <input
              placeholder="Memo"
              value={sp.memo}
              onChange={(e) =>
                setTxEditor({
                  ...txEditor,
                  splits: txEditor.splits.map((s, i) => (i === idx ? { ...s, memo: e.target.value } : s)),
                })
              }
            />
            <select
              value={sp.reconcile_state}
              onChange={(e) =>
                setTxEditor({
                  ...txEditor,
                  splits: txEditor.splits.map((s, i) => (i === idx ? { ...s, reconcile_state: e.target.value } : s)),
                })
              }
            >
              <option value="N">N</option>
              <option value="C">C</option>
              <option value="R">R</option>
            </select>
            <div style={{ display: 'flex', alignItems: 'center', gap: 4 }}>
              <input
                className="tabular"
                style={{ width: '100%' }}
                placeholder="0.00"
                title="Raw signed amount (DR >= 0, CR < 0). Splits must sum to $0.00."
                value={sp.amount}
                onChange={(e) =>
                  setTxEditor({
                    ...txEditor,
                    splits: txEditor.splits.map((s, i) => (i === idx ? { ...s, amount: e.target.value } : s)),
                  })
                }
              />
              <span
                style={{
                  fontSize: 10,
                  fontWeight: 700,
                  padding: '2px 4px',
                  borderRadius: 4,
                  background: 'var(--surface-2, rgba(255,255,255,0.08))',
                  color: 'var(--muted)',
                  letterSpacing: '0.03em',
                }}
              >
                {(Number(sp.amount) || 0) >= 0 ? 'DR' : 'CR'}
              </span>
            </div>
            <button
              className="btn"
              disabled={txEditor.splits.length <= 2}
              onClick={() => setTxEditor({ ...txEditor, splits: txEditor.splits.filter((_, i) => i !== idx) })}
            >
              ×
            </button>
          </div>
        ))}
      </div>
      <div className="row" style={{ justifyContent: 'space-between' }}>
        <div className="row">
          <button
            className="btn"
            onClick={() =>
              setTxEditor({
                ...txEditor,
                splits: [...txEditor.splits, { account_id: tree[0]?.account.id ?? '', amount: '0.00', memo: '', reconcile_state: 'N' }],
              })
            }
          >
            + Add Split
          </button>
          <button className="btn" onClick={autoBalanceLastSplit}>Auto-Balance Last Split</button>
        </div>
        <div className="row">
          <button className="btn" onClick={() => setTxEditor(null)}>Cancel</button>
          <button
            className="btn btn-primary"
            disabled={editorImbalanceCents !== 0 || txEditor.splits.length < 2 || !txEditor.description.trim()}
            onClick={() => void onSave()}
          >
            Save Transaction
          </button>
        </div>
      </div>
    </div>
  );
}
