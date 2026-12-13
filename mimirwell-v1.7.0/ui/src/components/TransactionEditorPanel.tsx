import React from 'react';
import { AccountTreeNode, fmtUsd, RegisterRow, SplitInput } from '../api';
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
            <input
              className="tabular"
              placeholder="0.00"
              value={sp.amount}
              onChange={(e) =>
                setTxEditor({
                  ...txEditor,
                  splits: txEditor.splits.map((s, i) => (i === idx ? { ...s, amount: e.target.value } : s)),
                })
              }
            />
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
