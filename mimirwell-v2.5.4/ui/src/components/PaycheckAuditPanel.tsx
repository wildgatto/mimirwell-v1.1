import React, { useEffect, useState } from 'react';
import {
  AccountTreeNode,
  api,
  fmtUsd,
  LedgerAuditEntry,
  PaycheckAllocationResult,
  PaycheckAllocationRule,
  SavingsGoal,
} from '../api';

export function PaycheckAuditPanel({
  tree,
  onRefresh,
  notify,
}: {
  tree: AccountTreeNode[];
  onRefresh: () => Promise<void>;
  notify: (msg: string) => void;
}) {
  const [goals, setGoals] = useState<SavingsGoal[]>([]);
  const [rules, setRules] = useState<PaycheckAllocationRule[]>([]);
  const [audit, setAudit] = useState<LedgerAuditEntry[]>([]);
  const [auditSearch, setAuditSearch] = useState('');
  const [auditAction, setAuditAction] = useState('all');

  const [ruleName, setRuleName] = useState('');
  const [matchPattern, setMatchPattern] = useState('PAYROLL');
  const [targetKind, setTargetKind] = useState<'budget_envelope' | 'savings_goal'>('budget_envelope');
  const [targetId, setTargetId] = useState('');
  const [pctOrFixed, setPctOrFixed] = useState<'pct' | 'fixed'>('pct');
  const [amountOrPct, setAmountOrPct] = useState('10');

  const [paycheckGross, setPaycheckGross] = useState('4500');
  const [paycheckDesc, setPaycheckDesc] = useState('PAYROLL DIRECT DEP');
  const [lastRun, setLastRun] = useState<PaycheckAllocationResult | null>(null);

  const expenseAccts = tree.filter((n) => !n.has_children && n.account.account_type === 'Expense');

  const loadAll = async () => {
    try {
      const [r, a, g] = await Promise.all([
        api.listPaycheckAllocations(),
        api.listLedgerAuditLog(auditSearch || null, auditAction, 120),
        api.listGoals(),
      ]);
      setRules(r);
      setAudit(a);
      setGoals(g);
    } catch (e) {
      notify(`Failed to load paycheck/audit data: ${e}`);
    }
  };

  useEffect(() => {
    void loadAll();
  }, [auditAction]);

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 14, marginTop: 14 }}>
      <div className="panel">
        <div className="panel-head">
          <div>
            <h2 style={{ margin: 0 }}>Paycheck-to-Envelope Auto-Allocator</h2>
            <div style={{ fontSize: 12, color: 'var(--muted)' }}>
              Auto-fund budget envelopes and savings goals from incoming paycheck deposits
            </div>
          </div>
        </div>

        <div className="surface-tint" style={{ padding: 10, marginBottom: 12 }}>
          <div style={{ fontWeight: 600, marginBottom: 6 }}>Add Paycheck Allocation Rule</div>
          <div className="grid-eq" style={{ marginBottom: 8 }}>
            <label>Rule Name<input value={ruleName} onChange={(e) => setRuleName(e.target.value)} placeholder="e.g. Groceries Envelope" /></label>
            <label>Paycheck Pattern<input value={matchPattern} onChange={(e) => setMatchPattern(e.target.value)} placeholder="PAYROLL" /></label>
            <label>
              Target Kind
              <select value={targetKind} onChange={(e) => { setTargetKind(e.target.value as 'budget_envelope' | 'savings_goal'); setTargetId(''); }}>
                <option value="budget_envelope">Budget Envelope</option>
                <option value="savings_goal">Savings / Sinking Goal</option>
              </select>
            </label>
            <label>
              Target
              <select value={targetId} onChange={(e) => setTargetId(e.target.value)}>
                <option value="">Select target...</option>
                {targetKind === 'budget_envelope'
                  ? expenseAccts.map((n) => <option key={n.account.id} value={n.account.id}>{n.full_path}</option>)
                  : goals.map((g) => <option key={g.id} value={g.id}>{g.name}</option>)}
              </select>
            </label>
            <label>
              Mode
              <select value={pctOrFixed} onChange={(e) => setPctOrFixed(e.target.value as 'pct' | 'fixed')}>
                <option value="pct">% of Paycheck</option>
                <option value="fixed">Fixed $ Amount</option>
              </select>
            </label>
            <label>Value ({pctOrFixed === 'pct' ? '%' : '$'})<input type="number" step="0.5" value={amountOrPct} onChange={(e) => setAmountOrPct(e.target.value)} /></label>
          </div>
          <button
            className="btn btn-primary btn-sm"
            onClick={async () => {
              if (!ruleName.trim() || !targetId) {
                notify('Rule name and target are required.');
                return;
              }
              const label =
                targetKind === 'budget_envelope'
                  ? expenseAccts.find((n) => n.account.id === targetId)?.account.name ?? targetId
                  : goals.find((g) => g.id === targetId)?.name ?? targetId;
              await api.upsertPaycheckAllocation({
                id: '',
                name: ruleName.trim(),
                match_pattern: matchPattern.trim(),
                target_kind: targetKind,
                target_id: targetId,
                target_label: label,
                pct_or_fixed: pctOrFixed,
                amount_or_pct: amountOrPct,
                active: true,
              });
              setRuleName('');
              await loadAll();
              notify('Saved paycheck allocation rule.');
            }}
          >
            + Save Allocation Rule
          </button>
        </div>

        <div className="row" style={{ gap: 8, marginBottom: 10, flexWrap: 'wrap' }}>
          <input value={paycheckGross} onChange={(e) => setPaycheckGross(e.target.value)} placeholder="Paycheck $" style={{ width: 130 }} />
          <input value={paycheckDesc} onChange={(e) => setPaycheckDesc(e.target.value)} placeholder="Paycheck description (optional filter)" style={{ flex: 1, minWidth: 200 }} />
          <button
            className="btn btn-primary"
            onClick={async () => {
              try {
                const res = await api.runPaycheckAllocation(paycheckGross, paycheckDesc || null);
                setLastRun(res);
                await onRefresh();
                await loadAll();
                notify(`Allocated ${fmtUsd(res.total_allocated)} across ${res.applied.length} rule(s).`);
              } catch (e) {
                notify(`${e}`);
              }
            }}
          >
            Run Paycheck Allocation
          </button>
        </div>

        {lastRun && (
          <div className="surface-tint" style={{ padding: 10, marginBottom: 10 }}>
            <strong>Last Allocation:</strong> Gross {fmtUsd(lastRun.gross_paycheck)} · Allocated {fmtUsd(lastRun.total_allocated)} · Remainder {fmtUsd(lastRun.remainder)}
          </div>
        )}

        <table className="tbl">
          <thead><tr><th>Rule</th><th>Pattern</th><th>Target</th><th className="right">Allocation</th><th className="right">Action</th></tr></thead>
          <tbody>
            {rules.map((r) => (
              <tr key={r.id}>
                <td><strong>{r.name}</strong></td>
                <td><code>{r.match_pattern || '*'}</code></td>
                <td>{r.target_label} ({r.target_kind === 'savings_goal' ? 'Goal' : 'Envelope'})</td>
                <td className="right tabular">{r.pct_or_fixed === 'pct' ? `${r.amount_or_pct}%` : fmtUsd(r.amount_or_pct)}</td>
                <td className="right">
                  <button
                    className="btn btn-sm btn-danger"
                    onClick={async () => {
                      await api.deletePaycheckAllocation(r.id);
                      await loadAll();
                    }}
                  >
                    Del
                  </button>
                </td>
              </tr>
            ))}
            {rules.length === 0 && (
              <tr><td colSpan={5} style={{ color: 'var(--muted)', textAlign: 'center' }}>No paycheck allocation rules yet.</td></tr>
            )}
          </tbody>
        </table>
      </div>

      <div className="panel">
        <div className="panel-head">
          <div>
            <h2 style={{ margin: 0 }}>Ledger Audit Trail</h2>
            <div style={{ fontSize: 12, color: 'var(--muted)' }}>
              Searchable history of transactions, reconciliations, account updates, and allocations
            </div>
          </div>
          <div className="row" style={{ gap: 8 }}>
            <input placeholder="Search audit log..." value={auditSearch} onChange={(e) => setAuditSearch(e.target.value)} style={{ width: 190 }} />
            <select value={auditAction} onChange={(e) => setAuditAction(e.target.value)}>
              <option value="all">All Actions</option>
              <option value="tx_created">tx_created</option>
              <option value="tx_updated">tx_updated</option>
              <option value="tx_deleted">tx_deleted</option>
              <option value="reconciled">reconciled</option>
              <option value="account_updated">account_updated</option>
              <option value="paycheck_allocated">paycheck_allocated</option>
              <option value="beneficiary_updated">beneficiary_updated</option>
            </select>
            <button className="btn" onClick={() => void loadAll()}>Search</button>
          </div>
        </div>

        <div style={{ maxHeight: 280, overflow: 'auto' }}>
          <table className="tbl">
            <thead><tr><th>Timestamp</th><th>Action</th><th>Entity</th><th>Summary</th></tr></thead>
            <tbody>
              {audit.map((a) => (
                <tr key={a.id}>
                  <td style={{ whiteSpace: 'nowrap', fontSize: 12 }}>{a.created_at.slice(0, 19).replace('T', ' ')}</td>
                  <td><span className="badge">{a.action}</span></td>
                  <td style={{ fontSize: 12 }}>{a.entity_type}</td>
                  <td>{a.summary}</td>
                </tr>
              ))}
              {audit.length === 0 && (
                <tr><td colSpan={4} style={{ color: 'var(--muted)', textAlign: 'center' }}>No audit entries matching filter.</td></tr>
              )}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}
