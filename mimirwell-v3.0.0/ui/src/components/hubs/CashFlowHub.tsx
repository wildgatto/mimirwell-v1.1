import { EnvelopesAndReimbursementsPanel } from '../V23BacklogPanels';
import React, { useEffect, useState } from 'react';
import {
  Account,
  AccountTreeNode,
  api,
  BudgetStatus,
  CashflowForecastPoint,
  CashFlowSankey,
  DetectedSubscription,
  EnvelopeBudgetSummary,
  fmtUsd,
  PeriodComparisonReport,
  ProposedRule,
  ReceiptAttachment,
  ReconciliationSession,
  RecurringBill,
  RegisterRow,
  SmartRule,
  SmartRuleMatchPreview,
  SpendExplorerSummary,
  SpendingWatchlistStatus,
  TagSummary,
} from '../../api';
import { AiCategorizeModal } from '../AiCategorizeModal';
import { MiniTrendSparkline, SankeyFlowChart } from '../Charts';
import { ConfirmDialog, ConfirmDialogState } from '../ConfirmDialog';
import { StatementReconcileModal } from '../StatementReconcileModal';
import { PaycheckAuditPanel } from '../PaycheckAuditPanel';
import { formatSplitDisplay, splitToneColor } from '../../utils/format';
import { RewardsSweepPanel } from '../RewardsSweepPanel';
import { CashFlowRadarPanel } from '../CashFlowRadarPanel';
import { ReceiptsPanel } from '../ReceiptsPanel';
import { SearchableAccountCombobox } from '../SearchableAccountCombobox';
import { SpendingInsightsPanel } from '../SpendingInsightsPanel';
import { buildEditTxState, TransactionEditorPanel, TxEditorState } from '../TransactionEditorPanel';
import { Hub } from './CommandCenterHub';

export type CashTab = 'register' | 'rules' | 'budgets' | 'watchlists' | 'forecast' | 'sankey' | 'receipts' | 'insights';

export function CashFlowHub({
  cashTab,
  setCashTab,
  tree,
  includeHiddenAccts,
  setIncludeHiddenAccts,
  selectedAcctId,
  setSelectedAcctId,
  search,
  setSearch,
  smartRules,
  budgets,
  recurringBills,
  tags,
  setTags,
  spendingWatchlists,
  setSpendingWatchlists,
  forecast,
  setForecast,
  forecastDays,
  setForecastDays,
  receipts,
  setReceipts,
  sankeyMonths,
  setSankeyMonths,
  sankeyData,
  setSankeyData,
  compareMode,
  setCompareMode,
  compareData,
  setCompareData,
  envSummary,
  setEnvSummary,
  setShowAccountOrganizer,
  setHub,
  notify,
  onRefresh,
}: {
  cashTab: CashTab;
  setCashTab: (t: CashTab) => void;
  tree: AccountTreeNode[];
  includeHiddenAccts: boolean;
  setIncludeHiddenAccts: React.Dispatch<React.SetStateAction<boolean>>;
  selectedAcctId: string | null;
  setSelectedAcctId: (id: string | null) => void;
  search: string;
  setSearch: (s: string) => void;
  smartRules: SmartRule[];
  budgets: BudgetStatus[];
  recurringBills: RecurringBill[];
  tags: TagSummary[];
  setTags: (t: TagSummary[]) => void;
  spendingWatchlists: SpendingWatchlistStatus[];
  setSpendingWatchlists: (w: SpendingWatchlistStatus[]) => void;
  forecast: CashflowForecastPoint[];
  setForecast: (f: CashflowForecastPoint[]) => void;
  forecastDays: number;
  setForecastDays: (d: number) => void;
  receipts: ReceiptAttachment[];
  setReceipts: (r: ReceiptAttachment[]) => void;
  sankeyMonths: number;
  setSankeyMonths: (m: number) => void;
  sankeyData: CashFlowSankey | null;
  setSankeyData: (s: CashFlowSankey) => void;
  compareMode: 'mom' | 'yoy';
  setCompareMode: (m: 'mom' | 'yoy') => void;
  compareData: PeriodComparisonReport | null;
  setCompareData: (p: PeriodComparisonReport) => void;
  envSummary: EnvelopeBudgetSummary | null;
  setEnvSummary: (e: EnvelopeBudgetSummary) => void;
  setShowAccountOrganizer: (v: boolean) => void;
  setHub: (h: Hub) => void;
  notify: (msg: string) => void;
  onRefresh: () => Promise<void>;
}) {
  const [confirmDlg, setConfirmDlg] = useState<ConfirmDialogState | null>(null);
  const [collapsedIds, setCollapsedIds] = useState<Record<string, boolean>>({});
  const [includeSubAccts, setIncludeSubAccts] = useState(true);
  const [registerRows, setRegisterRows] = useState<RegisterRow[]>([]);
  const [registerSortAsc, setRegisterSortAsc] = useState(false);
  const [registerSortCol, setRegisterSortCol] = useState<'date' | 'description' | 'amount'>('date');
  const [registerPage, setRegisterPage] = useState(0);
  const [reviewOnly, setReviewOnly] = useState(false);
  const [aiCatModalOpen, setAiCatModalOpen] = useState(false);
  const [regDatePreset, setRegDatePreset] = useState<'all' | '3m' | '6m' | '9m' | 'custom'>('all');
  const [regDateFrom, setRegDateFrom] = useState('');
  const [regDateTo, setRegDateTo] = useState('');

  const [expandedTxId, setExpandedTxId] = useState<string | null>(null);
  const [selectedTxIds, setSelectedTxIds] = useState<Record<string, boolean>>({});
  const [bulkCatAcctId, setBulkCatAcctId] = useState('');
  const [bulkPayeeName, setBulkPayeeName] = useState('');
  const [bulkTagInput, setBulkTagInput] = useState('');
  const [txTagDraft, setTxTagDraft] = useState<Record<string, string>>({});

  const [acctEditor, setAcctEditor] = useState<Account | null>(null);
  const [moveMode, setMoveMode] = useState(false);
  const [moveTargetParentId, setMoveTargetParentId] = useState('');
  const [moveSelectedIds, setMoveSelectedIds] = useState<Record<string, boolean>>({});

  const [reconcileOpen, setReconcileOpen] = useState(false);
  const [stmtReconcileOpen, setStmtReconcileOpen] = useState(false);
  const [reconcileTarget, setReconcileTarget] = useState('');
  const [reconcileChecked, setReconcileChecked] = useState<Record<string, boolean>>({});
  const [reconcileSessions, setReconcileSessions] = useState<ReconciliationSession[]>([]);

  const [txEditor, setTxEditor] = useState<TxEditorState | null>(null);
  const [sankeyExcludeOneOffs, setSankeyExcludeOneOffs] = useState(true);
  const [sankeyVelocity, setSankeyVelocity] = useState<SpendExplorerSummary | null>(null);

  useEffect(() => {
    if (cashTab === 'sankey') {
      api.getSpendExplorerSummary(compareMode, sankeyExcludeOneOffs ? ['one-off', 'non-recurring'] : [])
        .then(setSankeyVelocity)
        .catch(() => {});
    }
  }, [cashTab, compareMode, sankeyExcludeOneOffs]);

  const [ruleEditId, setRuleEditId] = useState<string | null>(null);
  const [rulePattern, setRulePattern] = useState('');
  const [ruleNormalizedPayee, setRuleNormalizedPayee] = useState('');
  const [ruleTargetAcctId, setRuleTargetAcctId] = useState('');
  const [rulePriority, setRulePriority] = useState(100);
  const [ruleIsRegex, setRuleIsRegex] = useState(false);
  const [ruleMinAmt, setRuleMinAmt] = useState('');
  const [ruleMaxAmt, setRuleMaxAmt] = useState('');
  const [ruleSplitTemplate, setRuleSplitTemplate] = useState<
    { account_id: string; percentage: string; fixed_amount: string; memo: string }[]
  >([]);
  const [rulePreview, setRulePreview] = useState<SmartRuleMatchPreview[]>([]);
  const [proposedRules, setProposedRules] = useState<ProposedRule[]>([]);

  const [budEditId, setBudEditId] = useState<string | null>(null);
  const [budAcctId, setBudAcctId] = useState('');
  const [budLimit, setBudLimit] = useState('500');
  const [budPeriod, setBudPeriod] = useState<'monthly' | 'quarterly' | 'annual'>('monthly');
  const [budRollover, setBudRollover] = useState(true);

  const [billEditId, setBillEditId] = useState<string | null>(null);
  const [billDesc, setBillDesc] = useState('');
  const [billAmt, setBillAmt] = useState('50.00');
  const [billCadence, setBillCadence] = useState(30);
  const [billDue, setBillDue] = useState(() => new Date().toISOString().slice(0, 10));
  const [billCat, setBillCat] = useState('Subscriptions');
  const [billIsIncome, setBillIsIncome] = useState(false);
  const [billFromAcctId, setBillFromAcctId] = useState('');
  const [billCatAcctId, setBillCatAcctId] = useState('');
  const [billAutoPost, setBillAutoPost] = useState(false);
  const [detectedSubs, setDetectedSubs] = useState<DetectedSubscription[]>([]);

  const [wlEditId, setWlEditId] = useState<string | null>(null);
  const [wlName, setWlName] = useState('');
  const [wlTag, setWlTag] = useState('');
  const [wlAcctId, setWlAcctId] = useState('');
  const [wlPayee, setWlPayee] = useState('');
  const [wlCap, setWlCap] = useState('500');
  const [wlPinned, setWlPinned] = useState(true);

  const loadRegister = () => {
    api
      .getAccountRegister(selectedAcctId, includeSubAccts, search, regDateFrom || null, regDateTo || null)
      .then(setRegisterRows)
      .catch(() => {});
  };

  useEffect(() => {
    loadRegister();
  }, [selectedAcctId, includeSubAccts, search, regDateFrom, regDateTo, cashTab]);

  const applyRegDatePreset = (preset: 'all' | '3m' | '6m' | '9m' | 'custom') => {
    setRegDatePreset(preset);
    const today = new Date().toISOString().slice(0, 10);
    const ago = (m: number) => {
      const d = new Date();
      d.setMonth(d.getMonth() - m);
      return d.toISOString().slice(0, 10);
    };
    if (preset === 'all') {
      setRegDateFrom('');
      setRegDateTo('');
    } else if (preset === '3m') {
      setRegDateFrom(ago(3));
      setRegDateTo(today);
    } else if (preset === '6m') {
      setRegDateFrom(ago(6));
      setRegDateTo(today);
    } else if (preset === '9m') {
      setRegDateFrom(ago(9));
      setRegDateTo(today);
    }
  };

  const selectedNode = tree.find((n) => n.account.id === selectedAcctId) ?? null;

  const toggleCollapse = (id: string, e: React.MouseEvent) => {
    e.stopPropagation();
    setCollapsedIds((prev) => ({ ...prev, [id]: !prev[id] }));
  };

  const visibleTreeRows = (nodes: AccountTreeNode[]) => {
    const out: AccountTreeNode[] = [];
    const hiddenDepths: number[] = [];
    for (const n of nodes) {
      while (hiddenDepths.length > 0 && n.depth <= hiddenDepths[hiddenDepths.length - 1]) hiddenDepths.pop();
      if (hiddenDepths.length > 0) continue;
      out.push(n);
      if (n.has_children && collapsedIds[n.account.id]) hiddenDepths.push(n.depth);
    }
    return out;
  };

  const openNewTransactionEditor = () => {
    const today = new Date().toISOString().slice(0, 10);
    const primaryAcct = selectedAcctId ?? tree[0]?.account.id ?? '';
    const offsetAcct =
      tree.find((n) => n.account.id !== primaryAcct && n.account.account_type === 'Expense')?.account.id ??
      tree.find((n) => n.account.id !== primaryAcct)?.account.id ??
      primaryAcct;
    setTxEditor({
      mode: 'create',
      date: today,
      description: '',
      splits: [
        { account_id: primaryAcct, amount: '-0.00', memo: '', reconcile_state: 'N' },
        { account_id: offsetAcct, amount: '0.00', memo: '', reconcile_state: 'N' },
      ],
    });
  };

  const openEditTransactionEditor = (row: RegisterRow) => {
    setTxEditor(buildEditTxState(row));
  };

  const saveTxEditor = async () => {
    if (!txEditor) return;
    try {
      const msg =
        txEditor.mode === 'create'
          ? await api.createTransaction(txEditor.date, txEditor.description, txEditor.splits)
          : await api.updateTransaction(txEditor.id!, txEditor.date, txEditor.description, txEditor.fitid ?? null, txEditor.splits);
      notify(msg);
      setTxEditor(null);
      await onRefresh();
      loadRegister();
    } catch (e) {
      notify(`${e}`);
    }
  };

  const openReconcileDrawer = async () => {
    if (!selectedNode) return;
    const initChecked: Record<string, boolean> = {};
    for (const row of registerRows) {
      for (const s of row.splits) {
        if (s.account_id === selectedNode.account.id && s.reconcile_state === 'C') {
          initChecked[s.id] = true;
        }
      }
    }
    setReconcileChecked(initChecked);
    setReconcileTarget(parseFloat(selectedNode.direct_balance || '0').toFixed(2));
    setReconcileOpen(true);
    api.listReconciliationSessions(selectedNode.account.id).then(setReconcileSessions).catch(() => {});
  };

  return (
    <>
      <div className="row" style={{ justifyContent: 'space-between', marginBottom: 14 }}>
        <div>
          <h1 style={{ margin: 0, fontSize: 22, color: 'var(--text-strong)' }}>Cash &amp; Flow Register</h1>
          <div style={{ fontSize: 12.5, color: 'var(--muted)' }}>
            Double-Entry Register · Smart Payee Rules · Flexible/Envelope Budgets · Sankey &amp; Safe-to-Spend
          </div>
        </div>
        <button className="btn" onClick={() => setShowAccountOrganizer(true)}>Smart Account Organizer</button>
      </div>

      <div className="subtabs" role="tablist" aria-label="Cash and Flow views">
        {([
          ['register', 'Register & Splits'],
          ['rules', `Smart Rules (${smartRules.length})`],
          ['budgets', 'Budgets & Bills'],
          ['watchlists', `Watchlists & #Tags (${spendingWatchlists.length})`],
          ['forecast', 'Cash Forecast'],
          ['receipts', `Receipts (${receipts.length})`],
          ['insights', 'Safe-to-Spend & Insights'],
          ['sankey', 'Sankey & Compare'],
        ] as [CashTab, string][]).map(([k, lbl]) => (
          <button
            key={k}
            role="tab"
            aria-selected={cashTab === k}
            className={`subtab ${cashTab === k ? 'active' : ''}`}
            onClick={() => {
              setCashTab(k);
              if (k === 'sankey') {
                api.getCashFlowSankey(sankeyMonths).then(setSankeyData).catch(() => {});
                api.getPeriodComparison(compareMode).then(setCompareData).catch(() => {});
              }
            }}
          >
            {lbl}
          </button>
        ))}
      </div>

      {cashTab === 'register' && (
        <div className="grid-2" style={{ gridTemplateColumns: '296px minmax(0, 1fr)' }}>
          <div className="card">
            <div className="row" style={{ justifyContent: 'space-between', marginBottom: 10 }}>
              <h2 style={{ margin: 0 }}>Account Rollup</h2>
              <div className="row" style={{ gap: 4 }}>
                <button
                  className="btn btn-primary"
                  onClick={() => {
                    setMoveMode(false);
                    setAcctEditor({
                      id: '',
                      parent_id: null,
                      name: '',
                      account_type: selectedNode?.account.account_type ?? 'Asset',
                      tax_bucket: 'Exempt',
                      currency: 'USD',
                      owner: 'Joint',
                      is_liquid: false,
                      asset_category: 'Other',
                      linked_asset_id: null,
                      hidden: false,
                      closed: false,
                      beneficiary: '',
                    });
                  }}
                >
                  + Parent
                </button>
                <button
                  className="btn"
                  onClick={() =>
                    setAcctEditor({
                      id: '',
                      parent_id: selectedAcctId,
                      name: '',
                      account_type: selectedNode?.account.account_type ?? 'Asset',
                      tax_bucket: 'Taxable',
                      currency: 'USD',
                      owner: 'Joint',
                      is_liquid: true,
                      asset_category: 'Cash',
                      linked_asset_id: null,
                      hidden: false,
                      closed: false,
                      beneficiary: '',
                    })
                  }
                >
                  + Acct
                </button>
                <button
                  className={`btn ${moveMode ? 'btn-primary' : ''}`}
                  onClick={() => {
                    setMoveMode((v) => !v);
                    setMoveSelectedIds({});
                  }}
                >
                  Move
                </button>
                <button className={`btn ${includeHiddenAccts ? 'btn-primary' : ''}`} onClick={() => setIncludeHiddenAccts((v) => !v)}>
                  {includeHiddenAccts ? 'Hidden: ON' : 'Hidden: OFF'}
                </button>
                <button
                  className="btn"
                  onClick={() => {
                    setSelectedAcctId(null);
                    setReconcileOpen(false);
                  }}
                >
                  All
                </button>
              </div>
            </div>

            {moveMode && (
              <div style={{ marginBottom: 10, padding: 8, borderRadius: 6, border: '1px solid var(--sky)', background: 'var(--sky-soft)' }}>
                <div style={{ fontSize: 11.5, color: 'var(--muted)', marginBottom: 6 }}>
                  Check accounts below, then pick a destination parent:
                </div>
                <select value={moveTargetParentId} onChange={(e) => setMoveTargetParentId(e.target.value)} style={{ width: '100%', marginBottom: 6 }}>
                  <option value="">(Top-Level Root)</option>
                  {tree.map((n) => <option key={n.account.id} value={n.account.id}>{n.full_path}</option>)}
                </select>
                <div className="row">
                  <button
                    className="btn btn-primary"
                    style={{ flex: 1 }}
                    disabled={Object.values(moveSelectedIds).filter(Boolean).length === 0}
                    onClick={async () => {
                      const ids = Object.keys(moveSelectedIds).filter((id) => moveSelectedIds[id]);
                      if (ids.length === 0) return;
                      notify(await api.reparentAccounts(ids, moveTargetParentId || null));
                      setMoveSelectedIds({});
                      setMoveMode(false);
                      await onRefresh();
                      loadRegister();
                    }}
                  >
                    Move ({Object.values(moveSelectedIds).filter(Boolean).length})
                  </button>
                  <button className="btn" onClick={() => { setMoveMode(false); setMoveSelectedIds({}); }}>Cancel</button>
                </div>
              </div>
            )}

            {(() => {
              const byId = new Map<string, AccountTreeNode>(tree.map((x) => [x.account.id, x]));
              const isInvNode = (node: AccountTreeNode): boolean => {
                let cur: AccountTreeNode | undefined = node;
                let guard = 0;
                while (cur && guard < 20) {
                  const acct: Account = cur.account;
                  if (
                    acct.asset_category.toLowerCase() === 'investments' ||
                    acct.name.trim().toLowerCase() === 'investments' ||
                    ['Traditional', 'Roth', 'Hsa'].includes(acct.tax_bucket)
                  ) {
                    return true;
                  }
                  cur = acct.parent_id ? byId.get(acct.parent_id) : undefined;
                  guard++;
                }
                return false;
              };
              const cashNodes = tree.filter((n) => !isInvNode(n));
              const cashRollupById = new Map<string, number>();
              for (const c of cashNodes) {
                cashRollupById.set(c.account.id, parseFloat(c.direct_balance || '0') || 0);
              }
              const sortedByDepth = [...cashNodes].sort((a, b) => b.depth - a.depth);
              for (const c of sortedByDepth) {
                if (c.account.parent_id && cashRollupById.has(c.account.parent_id)) {
                  cashRollupById.set(
                    c.account.parent_id,
                    (cashRollupById.get(c.account.parent_id) || 0) + (cashRollupById.get(c.account.id) || 0),
                  );
                }
              }
              return visibleTreeRows(cashNodes).map((n) => (
                <div
                  key={n.account.id}
                  className={`tree-row ${selectedAcctId === n.account.id ? 'selected' : ''}`}
                  style={{ paddingLeft: `${6 + n.depth * 14}px`, gridTemplateColumns: '1fr auto' }}
                  onClick={() => {
                    if (moveMode) {
                      setMoveSelectedIds((prev) => ({ ...prev, [n.account.id]: !prev[n.account.id] }));
                    } else {
                      setSelectedAcctId(n.account.id);
                    }
                  }}
                >
                  <div style={{ display: 'flex', alignItems: 'center', gap: 5, overflow: 'hidden' }}>
                    {moveMode && (
                      <input
                        type="checkbox"
                        checked={!!moveSelectedIds[n.account.id]}
                        onChange={(e) => {
                          e.stopPropagation();
                          setMoveSelectedIds((prev) => ({ ...prev, [n.account.id]: e.target.checked }));
                        }}
                        onClick={(e) => e.stopPropagation()}
                      />
                    )}
                    {n.has_children ? (
                      <span onClick={(e) => toggleCollapse(n.account.id, e)} style={{ color: 'var(--sky)' }}>
                        {collapsedIds[n.account.id] ? '▶' : '▼'}
                      </span>
                    ) : (
                      <span>•</span>
                    )}
                    <span style={{ whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                      {n.account.name}
                    </span>
                  </div>
                  <span className="num" style={{ fontSize: 12 }}>
                    {fmtUsd(includeSubAccts ? (cashRollupById.get(n.account.id) ?? 0) : n.direct_balance)}
                  </span>
                </div>
              ));
            })()}
          </div>

          <div className="card">
            <div className="row" style={{ justifyContent: 'space-between', marginBottom: 12 }}>
              <div>
                <h2 style={{ margin: 0 }}>{selectedNode ? selectedNode.full_path : 'All Accounts Register'}</h2>
                <div style={{ fontSize: 12, color: 'var(--muted)' }}>
                  {registerRows.length} {registerRows.length === 1 ? 'entry' : 'entries'}
                  {selectedNode
                    ? ` · Balance: ${fmtUsd(includeSubAccts ? selectedNode.usd_rolled_up_balance : selectedNode.direct_balance)}`
                    : ' · Select an account for running balance'}
                </div>
              </div>
              <div className="row">
                <input placeholder="Search register or #tag..." value={search} onChange={(e) => setSearch(e.target.value)} style={{ width: 170 }} />
                <button className="btn btn-primary" onClick={openNewTransactionEditor} disabled={tree.length < 2}>
                  + New Transaction
                </button>
                <button className="btn" onClick={() => setHub('vault')}>Import Statement</button>
                <button className="btn" onClick={() => setStmtReconcileOpen(true)}>Reconcile Statement</button>
                <button
                  className="btn"
                  onClick={() => {
                    setRegisterSortAsc((v) => !v);
                    setRegisterPage(0);
                  }}
                >
                  Sort ({registerSortCol}): {registerSortAsc ? 'Asc' : 'Desc'}
                </button>
                <button
                  className="btn"
                  onClick={async () => {
                    const p = await api.saveFile('Export Ledger CSV', 'mimirwell_register.csv');
                    if (p) notify(await api.exportCsv(p));
                  }}
                >
                  Export CSV
                </button>
                <button className="btn" onClick={() => window.print()}>Print</button>
                <button className="btn" onClick={() => setIncludeSubAccts((v) => !v)}>Rollup: {includeSubAccts ? 'ON' : 'OFF'}</button>
                {selectedNode?.account.parent_id && (
                  <button className="btn" onClick={() => setSelectedAcctId(selectedNode.account.parent_id)}>↑ Parent</button>
                )}
                {selectedNode && (
                  <>
                    <button className="btn" onClick={() => void openReconcileDrawer()}>Reconcile</button>
                    <button className="btn" onClick={() => setAcctEditor({ ...selectedNode.account })}>Edit Acct</button>
                    <button
                      className="btn btn-danger"
                      onClick={() =>
                        setConfirmDlg({
                          title: `Delete "${selectedNode.account.name}"`,
                          message:
                            registerRows.length > 0
                              ? `This account has ${registerRows.length} entries. Delete account AND clean up all touching transactions while keeping double-entry balance?`
                              : `Delete empty account "${selectedNode.account.name}"?`,
                          confirmLabel: registerRows.length > 0 ? 'Delete Account & Transactions' : 'Delete Account',
                          danger: true,
                          onConfirm: async () => {
                            notify(await api.deleteAccount(selectedNode.account.id, registerRows.length > 0));
                            setConfirmDlg(null);
                            setSelectedAcctId(null);
                            await onRefresh();
                          },
                        })
                      }
                    >
                      Delete Acct
                    </button>
                    {selectedNode &&
                      selectedNode.account.account_type === 'Asset' &&
                      (selectedNode.full_path.toLowerCase().includes('property') ||
                        selectedNode.full_path.toLowerCase().includes('real estate') ||
                        selectedNode.full_path.toLowerCase().includes('vehicle') ||
                        ['realestate', 'real estate', 'vehicle', 'property'].includes(
                          selectedNode.account.asset_category.toLowerCase()
                        )) && (
                        <button
                          className="btn"
                          title="Import or sync Property ledger accounts into Property & Assets"
                          onClick={async () => {
                            try {
                              const res = await api.syncPropertiesFromLedgerAccounts();
                              await onRefresh();
                              notify(
                                `Synced to Property Hub: ${res.created_count} imported, ${res.updated_count} updated, ${res.linked_loans_count} loan(s) linked.`
                              );
                            } catch (e) {
                              notify(`${e}`);
                            }
                          }}
                        >
                          Sync to Property Hub
                        </button>
                      )}
                  </>
                )}
              </div>
            </div>

            <div className="surface-tint row" style={{ marginBottom: 12, padding: '6px 10px' }}>
              <span style={{ fontSize: 12, color: 'var(--muted)' }}>Date Range:</span>
              {(['all', '3m', '6m', '9m', 'custom'] as const).map((p) => (
                <button key={p} className={`btn ${regDatePreset === p ? 'btn-primary' : ''}`} onClick={() => applyRegDatePreset(p)}>
                  {p === 'all' ? 'All Dates' : p.toUpperCase()}
                </button>
              ))}
              <input type="date" value={regDateFrom} onChange={(e) => { setRegDatePreset('custom'); setRegDateFrom(e.target.value); }} />
              <span style={{ fontSize: 12, color: 'var(--muted)' }}>to</span>
              <input type="date" value={regDateTo} onChange={(e) => { setRegDatePreset('custom'); setRegDateTo(e.target.value); }} />
              {(regDateFrom || regDateTo) && (
                <button className="btn" onClick={() => applyRegDatePreset('all')}>Clear</button>
              )}
            </div>

            {acctEditor && (
              <div style={{ marginBottom: 16, padding: 12, borderRadius: 8, border: '1px solid var(--emerald)', background: 'var(--emerald-soft)' }}>
                <div className="row" style={{ justifyContent: 'space-between', marginBottom: 10 }}>
                  <strong>{acctEditor.id ? `Edit Account: ${acctEditor.name}` : 'Create New Account'}</strong>
                  <button className="btn" onClick={() => setAcctEditor(null)}>Close</button>
                </div>
                <div className="form-grid">
                  <label>Account Name <input value={acctEditor.name} onChange={(e) => setAcctEditor({ ...acctEditor, name: e.target.value })} /></label>
                  <label>
                    Parent Account
                    <SearchableAccountCombobox
                      nodes={tree.filter((n) => n.account.id !== acctEditor.id)}
                      value={acctEditor.parent_id ?? ''}
                      onChange={(id) => setAcctEditor({ ...acctEditor, parent_id: id || null })}
                      allowEmpty
                      emptyLabel="(Top-Level Root)"
                      ariaLabel="Parent account"
                    />
                  </label>
                  <label>
                    Account Type
                    <select value={acctEditor.account_type} onChange={(e) => setAcctEditor({ ...acctEditor, account_type: e.target.value as Account['account_type'] })}>
                      <option value="Asset">Asset</option>
                      <option value="Liability">Liability</option>
                      <option value="Income">Income</option>
                      <option value="Expense">Expense</option>
                      <option value="Equity">Equity</option>
                    </select>
                  </label>
                  <label>
                    Owner
                    <select value={acctEditor.owner} onChange={(e) => setAcctEditor({ ...acctEditor, owner: e.target.value })}>
                      <option value="Joint">Joint</option>
                      <option value="Primary">Primary</option>
                      <option value="Spouse">Spouse</option>
                    </select>
                  </label>
                  <label>
                    Tax Bucket
                    <select value={acctEditor.tax_bucket} onChange={(e) => setAcctEditor({ ...acctEditor, tax_bucket: e.target.value })}>
                      <option value="Taxable">Taxable</option>
                      <option value="Traditional">Traditional</option>
                      <option value="Roth">Roth</option>
                      <option value="Hsa">HSA</option>
                      <option value="Exempt">Exempt</option>
                    </select>
                  </label>
                  <label>Asset Category <input value={acctEditor.asset_category} onChange={(e) => setAcctEditor({ ...acctEditor, asset_category: e.target.value })} /></label>
                </div>
                <div className="row" style={{ justifyContent: 'space-between' }}>
                  <div className="row">
                    <label style={{ flexDirection: 'row', alignItems: 'center', gap: 5 }}><input type="checkbox" checked={acctEditor.is_liquid} onChange={(e) => setAcctEditor({ ...acctEditor, is_liquid: e.target.checked })} /> Liquid</label>
                    <label style={{ flexDirection: 'row', alignItems: 'center', gap: 5 }}><input type="checkbox" checked={acctEditor.hidden} onChange={(e) => setAcctEditor({ ...acctEditor, hidden: e.target.checked })} /> Hidden</label>
                    <label style={{ flexDirection: 'row', alignItems: 'center', gap: 5 }}><input type="checkbox" checked={acctEditor.closed} onChange={(e) => setAcctEditor({ ...acctEditor, closed: e.target.checked })} /> Closed</label>
                  </div>
                  <div className="row">
                    <button className="btn" onClick={() => setAcctEditor(null)}>Cancel</button>
                    <button
                      className="btn btn-primary"
                      disabled={!acctEditor.name.trim()}
                      onClick={async () => {
                        notify(await api.upsertAccount(acctEditor));
                        setAcctEditor(null);
                        await onRefresh();
                        loadRegister();
                      }}
                    >
                      Save Account
                    </button>
                  </div>
                </div>
              </div>
            )}

            {reconcileOpen && selectedNode && (() => {
              const acctSplits = registerRows.flatMap((row) =>
                row.splits.filter((s) => s.account_id === selectedNode.account.id).map((s) => ({ ...s, date: row.date, description: row.description })),
              );
              const recSign = ['Income', 'Liability', 'Equity'].includes(selectedNode.account.account_type) ? -1 : 1;
              const lockedCents = acctSplits
                .filter((s) => s.reconcile_state === 'R')
                .reduce((acc, s) => acc + Math.round((parseFloat(s.amount) || 0) * recSign * 100), 0);
              const openSplits = acctSplits.filter((s) => s.reconcile_state !== 'R');
              const checkedCents = openSplits
                .filter((s) => reconcileChecked[s.id])
                .reduce((acc, s) => acc + Math.round((parseFloat(s.amount) || 0) * recSign * 100), 0);
              const targetCents = Math.round((parseFloat(reconcileTarget) || 0) * 100);
              const reconciledTotalCents = lockedCents + checkedCents;
              const diffCents = targetCents - reconciledTotalCents;
              const checkedIds = openSplits.filter((s) => reconcileChecked[s.id]).map((s) => s.id);
              return (
                <div style={{ marginBottom: 16, padding: 12, borderRadius: 8, border: '1px solid var(--amber)', background: 'var(--amber-soft)' }}>
                  <div className="row" style={{ justifyContent: 'space-between', marginBottom: 10 }}>
                    <strong>Reconcile Statement — {selectedNode.account.name}</strong>
                    <div className="row">
                      <button
                        className="btn"
                        disabled={openSplits.length === 0}
                        onClick={() => {
                          const next: Record<string, boolean> = { ...reconcileChecked };
                          for (const s of openSplits) next[s.id] = true;
                          setReconcileChecked(next);
                        }}
                      >
                        Select All ({openSplits.length})
                      </button>
                      <button
                        className="btn"
                        disabled={checkedIds.length === 0}
                        onClick={() => {
                          const next: Record<string, boolean> = { ...reconcileChecked };
                          for (const s of openSplits) next[s.id] = false;
                          setReconcileChecked(next);
                        }}
                      >
                        Clear All
                      </button>
                      <span className={`tabular ${diffCents === 0 ? 'pos' : 'neg'}`} style={{ fontWeight: 700, fontSize: 13 }}>
                        Diff: {fmtUsd(diffCents / 100)}
                      </span>
                    </div>
                  </div>
                  <div className="form-grid" style={{ marginBottom: 10 }}>
                    <label>
                      Statement Ending Balance ($)
                      <input className="tabular" value={reconcileTarget} onChange={(e) => setReconcileTarget(e.target.value)} />
                    </label>
                    <div><div style={{ fontSize: 11.5, color: 'var(--muted)' }}>Prior Reconciled (R)</div><div className="tabular" style={{ fontWeight: 600, marginTop: 6 }}>{fmtUsd(lockedCents / 100)}</div></div>
                    <div><div style={{ fontSize: 11.5, color: 'var(--muted)' }}>Selected ({checkedIds.length})</div><div className="tabular" style={{ fontWeight: 600, marginTop: 6 }}>{fmtUsd(checkedCents / 100)}</div></div>
                    <div><div style={{ fontSize: 11.5, color: 'var(--muted)' }}>New Reconciled Total</div><div className="tabular" style={{ fontWeight: 600, marginTop: 6 }}>{fmtUsd(reconciledTotalCents / 100)}</div></div>
                  </div>
                  <div style={{ maxHeight: 200, overflowY: 'auto', border: '1px solid var(--border)', borderRadius: 6, marginBottom: 10, background: 'var(--surface)' }}>
                    <table>
                      <thead>
                        <tr>
                          <th style={{ width: 32 }}>
                            <input
                              type="checkbox"
                              checked={openSplits.length > 0 && checkedIds.length === openSplits.length}
                              onChange={(e) => {
                                const next: Record<string, boolean> = { ...reconcileChecked };
                                for (const s of openSplits) next[s.id] = e.target.checked;
                                setReconcileChecked(next);
                              }}
                            />
                          </th>
                          <th>Date</th>
                          <th>Description</th>
                          <th>State</th>
                          <th className="num">Amount</th>
                        </tr>
                      </thead>
                      <tbody>
                        {openSplits.map((s) => (
                          <tr key={s.id} style={{ cursor: 'pointer' }} onClick={() => setReconcileChecked((prev) => ({ ...prev, [s.id]: !prev[s.id] }))}>
                            <td><input type="checkbox" checked={!!reconcileChecked[s.id]} onChange={() => {}} /></td>
                            <td className="tabular">{s.date}</td>
                            <td>{s.description}</td>
                            <td>{s.reconcile_state}</td>
                            <td className={`num ${parseFloat(s.amount) < 0 ? 'neg' : 'pos'}`}>{fmtUsd(s.amount)}</td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                  {reconcileSessions.length > 0 && (
                    <div style={{ fontSize: 11.5, color: 'var(--muted)', marginBottom: 8 }}>
                      Past Reconciliations: {reconcileSessions.slice(0, 4).map((rs) => `${rs.statement_date} (${fmtUsd(rs.ending_balance)}, ${rs.cleared_count} cleared)`).join(' · ')}
                    </div>
                  )}
                  <div className="row" style={{ justifyContent: 'flex-end' }}>
                    <button className="btn" onClick={() => setReconcileOpen(false)}>Close</button>
                    <button
                      className="btn btn-primary"
                      disabled={checkedIds.length === 0}
                      onClick={async () => {
                        notify(await api.reconcileSplits(selectedNode.account.id, checkedIds));
                        setReconcileOpen(false);
                        await onRefresh();
                        loadRegister();
                      }}
                    >
                      {diffCents === 0 ? `Finish & Lock (${checkedIds.length}) as R` : `Finish & Lock (Diff ${fmtUsd(diffCents / 100)})`}
                    </button>
                  </div>
                </div>
              );
            })()}

            {txEditor && (
              <TransactionEditorPanel
                txEditor={txEditor}
                setTxEditor={setTxEditor}
                tree={tree}
                onSave={saveTxEditor}
              />
            )}

            {(() => {
              const needsReviewCount = registerRows.filter((r) => r.needs_review).length;
              const checkedTxIds = Object.keys(selectedTxIds).filter((id) => selectedTxIds[id]);
              return (
                <div style={{ display: 'flex', flexDirection: 'column', gap: 8, marginBottom: 10 }}>
                  <div className="row">
                    <button className={`btn ${reviewOnly ? 'btn-primary' : ''}`} onClick={() => setReviewOnly((v) => !v)}>
                      Needs Review ({needsReviewCount})
                    </button>
                    <button
                      className="btn"
                      onClick={async () => {
                        notify(await api.applySmartRules(true));
                        await onRefresh();
                        loadRegister();
                      }}
                    >
                      Run Smart Rules on Review Queue
                    </button>
                    <button className="btn btn-primary" onClick={() => setAiCatModalOpen(true)}>AI Categorize</button>
                    {needsReviewCount > 0 && (
                      <button
                        className="btn btn-primary"
                        title="Mark all visible Needs Review transactions as reviewed"
                        onClick={async () => {
                          const ids =
                            checkedTxIds.length > 0
                              ? checkedTxIds
                              : registerRows.filter((r) => r.needs_review).map((r) => r.id);
                          if (ids.length === 0) return;
                          notify(await api.bulkSetNeedsReview(ids, false));
                          setSelectedTxIds({});
                          await onRefresh();
                          loadRegister();
                        }}
                      >
                        Review Complete ✓
                      </button>
                    )}
                    <AiCategorizeModal
                      open={aiCatModalOpen}
                      onClose={() => setAiCatModalOpen(false)}
                      contextAccountId={selectedAcctId}
                      rows={registerRows}
                      tree={tree}
                      notify={notify}
                      onApplied={async () => {
                        await onRefresh();
                        loadRegister();
                      }}
                    />
                    {tags.slice(0, 6).map((t) => (
                      <button
                        key={t.tag}
                        className={`btn ${search.toLowerCase() === `#${t.tag}` ? 'btn-primary' : ''}`}
                        onClick={() => setSearch(search.toLowerCase() === `#${t.tag}` ? '' : `#${t.tag}`)}
                      >
                        #{t.tag} ({t.count})
                      </button>
                    ))}
                  </div>
                  {checkedTxIds.length > 0 && (
                    <div className="row" style={{ padding: 10, borderRadius: 8, border: '1px solid var(--sky)', background: 'var(--sky-soft)' }}>
                      <strong style={{ fontSize: 12 }}>{checkedTxIds.length} selected</strong>
                      <button className="btn btn-primary" onClick={async () => { notify(await api.bulkSetNeedsReview(checkedTxIds, false)); setSelectedTxIds({}); loadRegister(); }}>Approve ✓</button>
                      <button className="btn" onClick={async () => { notify(await api.bulkSetNeedsReview(checkedTxIds, true)); setSelectedTxIds({}); loadRegister(); }}>Flag Review</button>
                      <div style={{ minWidth: 220 }}>
                        <SearchableAccountCombobox nodes={tree} value={bulkCatAcctId} onChange={setBulkCatAcctId} placeholder="Recategorize to..." ariaLabel="Bulk recategorize account" />
                      </div>
                      <button className="btn" disabled={!bulkCatAcctId} onClick={async () => { notify(await api.bulkRecategorizeTransactions(checkedTxIds, bulkCatAcctId, selectedAcctId)); setSelectedTxIds({}); await onRefresh(); loadRegister(); }}>Apply Cat</button>
                      <input placeholder="Normalize payee..." value={bulkPayeeName} onChange={(e) => setBulkPayeeName(e.target.value)} style={{ width: 140 }} />
                      <button className="btn" disabled={!bulkPayeeName.trim()} onClick={async () => { notify(await api.bulkNormalizePayees(checkedTxIds, bulkPayeeName)); setBulkPayeeName(''); setSelectedTxIds({}); loadRegister(); }}>Rename</button>
                      <input placeholder="#tag..." value={bulkTagInput} onChange={(e) => setBulkTagInput(e.target.value)} style={{ width: 100 }} />
                      <button className="btn" disabled={!bulkTagInput.trim()} onClick={async () => { notify(await api.bulkAddTag(checkedTxIds, bulkTagInput)); setBulkTagInput(''); setSelectedTxIds({}); api.listTags().then(setTags).catch(() => {}); api.listSpendingWatchlists().then(setSpendingWatchlists).catch(() => {}); loadRegister(); }}>+ Tag</button>
                      <button className="btn" onClick={() => setSelectedTxIds({})}>Clear</button>
                    </div>
                  )}
                </div>
              );
            })()}

            {(() => {
              const filteredReg = registerRows.filter((r) => !reviewOnly || r.needs_review);
              const sortedReg = [...filteredReg].sort((a, b) => {
                let cmp = 0;
                if (registerSortCol === 'date') cmp = a.date.localeCompare(b.date);
                else if (registerSortCol === 'description') cmp = a.description.localeCompare(b.description);
                else cmp = (parseFloat(a.account_amount) || 0) - (parseFloat(b.account_amount) || 0);
                return registerSortAsc ? cmp : -cmp;
              });
              const regPageSize = 50;
              const regTotalPages = Math.max(1, Math.ceil(sortedReg.length / regPageSize));
              const safeRegPage = Math.min(registerPage, regTotalPages - 1);
              const pageReg = sortedReg.slice(safeRegPage * regPageSize, (safeRegPage + 1) * regPageSize);
              const toggleColSort = (col: 'date' | 'description' | 'amount') => {
                if (registerSortCol === col) setRegisterSortAsc((v) => !v);
                else {
                  setRegisterSortCol(col);
                  setRegisterSortAsc(col === 'description');
                }
                setRegisterPage(0);
              };
              const sortArrow = (col: 'date' | 'description' | 'amount') => (registerSortCol === col ? (registerSortAsc ? ' ↑' : ' ↓') : '');
              const receiptsByTx = new Map<string, ReceiptAttachment[]>();
              for (const rc of receipts) {
                const list = receiptsByTx.get(rc.transaction_id) ?? [];
                list.push(rc);
                receiptsByTx.set(rc.transaction_id, list);
              }
              return (
                <>
                  {sortedReg.length > 0 && (
                    <div className="row" style={{ justifyContent: 'space-between', marginBottom: 8, fontSize: 12, color: 'var(--muted)' }}>
                      <span>Showing {safeRegPage * regPageSize + 1}–{Math.min((safeRegPage + 1) * regPageSize, sortedReg.length)} of {sortedReg.length}</span>
                      <div className="row">
                        <button className="btn" disabled={safeRegPage <= 0} onClick={() => setRegisterPage((p) => Math.max(0, p - 1))}>Prev</button>
                        <span>Page {safeRegPage + 1} / {regTotalPages}</span>
                        <button className="btn" disabled={safeRegPage >= regTotalPages - 1} onClick={() => setRegisterPage((p) => Math.min(regTotalPages - 1, p + 1))}>Next</button>
                      </div>
                    </div>
                  )}
                  <table>
                    <thead>
                      <tr>
                        <th style={{ width: 28 }}>
                          <input
                            type="checkbox"
                            onChange={(e) => {
                              const next: Record<string, boolean> = {};
                              if (e.target.checked) pageReg.forEach((r) => { next[r.id] = true; });
                              setSelectedTxIds(next);
                            }}
                          />
                        </th>
                        <th style={{ cursor: 'pointer' }} onClick={() => toggleColSort('date')}>Date{sortArrow('date')}</th>
                        <th style={{ cursor: 'pointer' }} onClick={() => toggleColSort('description')}>Payee / Description{sortArrow('description')}</th>
                        <th>Transfer / Splits</th>
                        <th>R</th>
                        <th className="num" style={{ cursor: 'pointer' }} onClick={() => toggleColSort('amount')}>Amount{sortArrow('amount')}</th>
                        {selectedAcctId && <th className="num">Balance</th>}
                        <th className="num">Actions</th>
                      </tr>
                    </thead>
                    <tbody>
                      {pageReg.map((row) => {
                        const isExp = expandedTxId === row.id;
                        const colSpan = selectedAcctId ? 8 : 7;
                        const rowReceipts = receiptsByTx.get(row.id) ?? [];
                        const initials = row.description.trim().slice(0, 2).toUpperCase() || 'TX';
                        return (
                          <React.Fragment key={row.id}>
                            <tr style={{ cursor: 'pointer' }} onClick={() => setExpandedTxId(isExp ? null : row.id)}>
                              <td onClick={(e) => e.stopPropagation()}>
                                <input type="checkbox" checked={!!selectedTxIds[row.id]} onChange={(e) => setSelectedTxIds((prev) => ({ ...prev, [row.id]: e.target.checked }))} />
                              </td>
                              <td className="tabular">{row.date}</td>
                              <td>
                                <div className="row" style={{ gap: 7 }}>
                                  <span className="avatar-chip">{initials}</span>
                                  <span>{row.description}</span>
                                  {row.needs_review && (
                                    <span
                                      className="badge badge-buy"
                                      style={{ cursor: 'pointer' }}
                                      title="Click to mark reviewed"
                                      onClick={async (e) => {
                                        e.stopPropagation();
                                        notify(await api.bulkSetNeedsReview([row.id], false));
                                        loadRegister();
                                      }}
                                    >
                                      Review
                                    </span>
                                  )}
                                  {rowReceipts.length > 0 && <span className="badge badge-strong">Receipt ({rowReceipts.length})</span>}
                                  {(row.tags ?? []).map((tg) => (
                                    <span key={tg} className="badge badge-hold" style={{ cursor: 'pointer' }} onClick={(e) => { e.stopPropagation(); setSearch(`#${tg}`); }}>#{tg}</span>
                                  ))}
                                </div>
                              </td>
                              <td style={{ color: 'var(--muted)', fontSize: 12 }}>{row.transfer_summary} ({row.splits.length} legs) {isExp ? '▼' : '▶'}</td>
                              <td>{row.reconcile_state}</td>
                              <td className={`num ${parseFloat(row.account_amount) < 0 ? 'neg' : 'pos'}`}>{fmtUsd(row.account_amount)}</td>
                              {selectedAcctId && <td className="num">{row.running_balance !== null ? fmtUsd(row.running_balance) : '—'}</td>}
                              <td className="num" onClick={(e) => e.stopPropagation()}>
                                {row.needs_review && (
                                  <>
                                    <button
                                      className="btn btn-primary"
                                      title="Mark transaction reviewed"
                                      onClick={async () => {
                                        notify(await api.bulkSetNeedsReview([row.id], false));
                                        loadRegister();
                                      }}
                                    >
                                      Reviewed ✓
                                    </button>{' '}
                                  </>
                                )}
                                {row.reconcile_state === 'R' && (
                                  <button className="btn" onClick={async () => { notify(await api.unreconcileTransaction(row.id)); loadRegister(); }}>Unlock</button>
                                )}{' '}
                                <button className="btn" onClick={() => openEditTransactionEditor(row)}>Edit</button>
                              </td>
                            </tr>
                            {isExp && (
                              <tr>
                                <td colSpan={colSpan}>
                                  <div className="split-drawer">
                                    <div className="row" style={{ marginBottom: 8 }}>
                                      <span style={{ fontSize: 12, color: 'var(--muted)' }}>Tags:</span>
                                      {(row.tags ?? []).map((tg) => (
                                        <span key={tg} className="badge badge-hold">
                                          #{tg}
                                          <button
                                            style={{ background: 'none', border: 0, color: 'inherit', cursor: 'pointer', padding: '0 0 0 4px' }}
                                            onClick={async (e) => {
                                              e.stopPropagation();
                                              const next = (row.tags ?? []).filter((x) => x !== tg);
                                              await api.setTransactionTags(row.id, next);
                                              api.listTags().then(setTags).catch(() => {});
                                              api.listSpendingWatchlists().then(setSpendingWatchlists).catch(() => {});
                                              loadRegister();
                                            }}
                                          >
                                            ×
                                          </button>
                                        </span>
                                      ))}
                                      <input
                                        placeholder="Add #tag..."
                                        value={txTagDraft[row.id] ?? ''}
                                        onChange={(e) => setTxTagDraft((prev) => ({ ...prev, [row.id]: e.target.value }))}
                                        style={{ width: 120 }}
                                      />
                                      <button
                                        className="btn"
                                        onClick={async () => {
                                          const val = (txTagDraft[row.id] ?? '').trim();
                                          if (!val) return;
                                          const next = [...(row.tags ?? []), ...val.split(/[,\s]+/).filter(Boolean)];
                                          await api.setTransactionTags(row.id, next);
                                          setTxTagDraft((prev) => ({ ...prev, [row.id]: '' }));
                                          api.listTags().then(setTags).catch(() => {});
                                          api.listSpendingWatchlists().then(setSpendingWatchlists).catch(() => {});
                                          loadRegister();
                                        }}
                                      >
                                        + Tag
                                      </button>
                                      <button
                                        className="btn"
                                        onClick={async () => {
                                          const p = await api.pickFile('Attach Receipt Image or PDF');
                                          if (!p) return;
                                          try {
                                            await api.attachReceipt(row.id, p, false);
                                            setReceipts(await api.listReceipts(null));
                                            notify('Receipt attached to transaction.');
                                          } catch (e) {
                                            notify(`${e}`);
                                          }
                                        }}
                                      >
                                        + Attach Receipt
                                      </button>
                                    </div>
                                    {row.splits.map((s) => {
                                      const acctType = tree.find((n) => n.account.id === s.account_id)?.account.account_type;
                                      const disp = formatSplitDisplay(s.amount, acctType);
                                      const color = splitToneColor(disp.tone);
                                      const cls = disp.tone === 'pos' ? 'pos' : disp.tone === 'neg' ? 'neg' : '';
                                      return (
                                        <div key={s.id} className="row" style={{ justifyContent: 'space-between', padding: '3px 0' }}>
                                          <span><strong>{s.account_name}</strong> ({s.reconcile_state}) {s.memo ? <span style={{ color: 'var(--muted)' }}>— {s.memo}</span> : null}</span>
                                          <span className="row" style={{ gap: 6, alignItems: 'center' }}>
                                            <span
                                              style={{
                                                fontSize: 10,
                                                fontWeight: 700,
                                                padding: '1px 5px',
                                                borderRadius: 4,
                                                background: 'var(--surface-2, rgba(255,255,255,0.08))',
                                                color: 'var(--muted)',
                                                letterSpacing: '0.03em',
                                              }}
                                            >
                                              {disp.side}
                                            </span>
                                            <span className={`num ${cls}`} style={color ? { color } : undefined}>{disp.text}</span>
                                          </span>
                                        </div>
                                      );
                                    })}
                                    {rowReceipts.length > 0 && (
                                      <div style={{ fontSize: 11.5, color: 'var(--muted)', marginTop: 6 }}>
                                        Receipts: {rowReceipts.map((rc) => rc.file_name).join(', ')}
                                      </div>
                                    )}
                                    <div className="row" style={{ justifyContent: 'flex-end', marginTop: 8, paddingTop: 8, borderTop: '1px solid var(--border)' }}>
                                      <button className="btn" onClick={() => openEditTransactionEditor(row)}>Edit Splits</button>
                                      <button
                                        className="btn btn-danger"
                                        onClick={() =>
                                          setConfirmDlg({
                                            title: 'Delete Transaction',
                                            message: `Delete "${row.description}" (${fmtUsd(row.account_amount)}) and all its splits?`,
                                            confirmLabel: 'Delete Transaction',
                                            danger: true,
                                            onConfirm: async () => {
                                              notify(await api.deleteTransaction(row.id));
                                              setConfirmDlg(null);
                                              setExpandedTxId(null);
                                              await onRefresh();
                                              loadRegister();
                                            },
                                          })
                                        }
                                      >
                                        Delete
                                      </button>
                                    </div>
                                  </div>
                                </td>
                              </tr>
                            )}
                          </React.Fragment>
                        );
                      })}
                      {pageReg.length === 0 && (
                        <tr><td colSpan={selectedAcctId ? 8 : 7}><div className="empty-state"><p style={{ margin: 0 }}>No transactions match this filter.</p></div></td></tr>
                      )}
                    </tbody>
                  </table>
                </>
              );
            })()}
          </div>
        </div>
      )}

      {cashTab === 'rules' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
          <div className="card">
            <div className="row" style={{ justifyContent: 'space-between', marginBottom: 10 }}>
              <h2 style={{ margin: 0 }}>{ruleEditId ? 'Edit Smart Rule' : 'Create Smart Rule & Payee Normalizer'}</h2>
              <div className="row">
                <button className="btn" onClick={async () => { notify(await api.applySmartRules(true)); await onRefresh(); loadRegister(); }}>Run on Review Queue</button>
                <button className="btn" onClick={async () => { notify(await api.applySmartRules(false)); await onRefresh(); loadRegister(); }}>Run on All Transactions</button>
              </div>
            </div>
            <div className="form-grid">
              <label>Match Pattern <input placeholder={ruleIsRegex ? 'e.g. ^PAYROLL.*CORP$' : 'e.g. COSTCO WHSE'} value={rulePattern} onChange={(e) => setRulePattern(e.target.value)} /></label>
              <label>Clean Payee <input placeholder="e.g. Costco" value={ruleNormalizedPayee} onChange={(e) => setRuleNormalizedPayee(e.target.value)} /></label>
              <label>Target Account <SearchableAccountCombobox nodes={tree} value={ruleTargetAcctId} onChange={setRuleTargetAcctId} ariaLabel="Rule target account" /></label>
              <label>Priority <input type="number" value={rulePriority} onChange={(e) => setRulePriority(parseInt(e.target.value || '100', 10))} /></label>
              <label>Min Amount ($) <input type="number" step="0.01" placeholder="Optional" value={ruleMinAmt} onChange={(e) => setRuleMinAmt(e.target.value)} /></label>
              <label>Max Amount ($) <input type="number" step="0.01" placeholder="Optional" value={ruleMaxAmt} onChange={(e) => setRuleMaxAmt(e.target.value)} /></label>
              <label style={{ flexDirection: 'row', alignItems: 'center', gap: 6, marginTop: 18 }}>
                <input type="checkbox" checked={ruleIsRegex} onChange={(e) => setRuleIsRegex(e.target.checked)} />
                Regex Pattern
              </label>
            </div>
            <div style={{ marginTop: 8, marginBottom: 8 }}>
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 4 }}>
                <span style={{ fontSize: 12, color: 'var(--muted)' }}>Optional Multi-Split Template (e.g. Paycheck: % or $ legs; remainder routes to Target Account)</span>
                <button
                  type="button"
                  className="btn btn-sm"
                  onClick={() => setRuleSplitTemplate([...ruleSplitTemplate, { account_id: '', percentage: '', fixed_amount: '', memo: '' }])}
                >
                  + Add Split Leg
                </button>
              </div>
              {ruleSplitTemplate.map((leg, idx) => (
                <div key={idx} style={{ display: 'flex', gap: 6, marginBottom: 4, flexWrap: 'wrap', alignItems: 'center' }}>
                  <div style={{ minWidth: 220 }}>
                    <SearchableAccountCombobox
                      nodes={tree}
                      value={leg.account_id}
                      onChange={(val) => {
                        const next = [...ruleSplitTemplate];
                        next[idx] = { ...next[idx], account_id: val };
                        setRuleSplitTemplate(next);
                      }}
                      ariaLabel="Split leg account"
                    />
                  </div>
                  <input
                    type="number"
                    step="0.1"
                    placeholder="% (e.g. 15)"
                    value={leg.percentage}
                    onChange={(e) => {
                      const next = [...ruleSplitTemplate];
                      next[idx] = { ...next[idx], percentage: e.target.value };
                      setRuleSplitTemplate(next);
                    }}
                    style={{ width: 95 }}
                  />
                  <input
                    type="number"
                    step="0.01"
                    placeholder="or Fixed $"
                    value={leg.fixed_amount}
                    onChange={(e) => {
                      const next = [...ruleSplitTemplate];
                      next[idx] = { ...next[idx], fixed_amount: e.target.value };
                      setRuleSplitTemplate(next);
                    }}
                    style={{ width: 95 }}
                  />
                  <input
                    placeholder="Memo"
                    value={leg.memo}
                    onChange={(e) => {
                      const next = [...ruleSplitTemplate];
                      next[idx] = { ...next[idx], memo: e.target.value };
                      setRuleSplitTemplate(next);
                    }}
                    style={{ flex: 1, minWidth: 110 }}
                  />
                  <button
                    type="button"
                    className="btn btn-sm btn-danger"
                    onClick={() => setRuleSplitTemplate(ruleSplitTemplate.filter((_, i) => i !== idx))}
                  >
                    ×
                  </button>
                </div>
              ))}
            </div>
            <div className="row">
              <button className="btn" disabled={!rulePattern.trim() || !ruleTargetAcctId} onClick={async () => setRulePreview(await api.previewSmartRule(rulePattern, ruleNormalizedPayee, ruleTargetAcctId))}>Test Live</button>
              <button
                className="btn btn-primary"
                disabled={!rulePattern.trim() || !ruleTargetAcctId}
                onClick={async () => {
                  const tpl = ruleSplitTemplate
                    .filter((l) => l.account_id)
                    .map((l) => ({
                      account_id: l.account_id,
                      percentage: l.percentage.trim() ? l.percentage.trim() : null,
                      fixed_amount: l.fixed_amount.trim() ? l.fixed_amount.trim() : null,
                      memo: l.memo.trim(),
                    }));
                  notify(
                    await api.upsertSmartRuleFull(
                      ruleEditId,
                      rulePattern,
                      ruleNormalizedPayee,
                      ruleTargetAcctId,
                      rulePriority,
                      ruleIsRegex,
                      ruleMinAmt.trim() || null,
                      ruleMaxAmt.trim() || null,
                      tpl
                    )
                  );
                  setRuleEditId(null);
                  setRulePattern('');
                  setRuleNormalizedPayee('');
                  setRulePriority(100);
                  setRuleIsRegex(false);
                  setRuleMinAmt('');
                  setRuleMaxAmt('');
                  setRuleSplitTemplate([]);
                  setRulePreview([]);
                  await onRefresh();
                }}
              >
                {ruleEditId ? 'Update Rule' : 'Save Rule'}
              </button>
              {ruleEditId && <button className="btn" onClick={() => { setRuleEditId(null); setRulePattern(''); setRuleNormalizedPayee(''); setRuleIsRegex(false); setRuleMinAmt(''); setRuleMaxAmt(''); setRuleSplitTemplate([]); }}>Cancel Edit</button>}
            </div>
            {rulePreview.length > 0 && (
              <table style={{ marginTop: 12 }}>
                <thead><tr><th>Date</th><th>Current Description</th><th>Clean Payee</th><th>Target Category</th></tr></thead>
                <tbody>
                  {rulePreview.slice(0, 10).map((m) => (
                    <tr key={m.id}><td className="tabular">{m.date}</td><td>{m.description}</td><td>{m.proposed_payee}</td><td>{m.target_account_name}</td></tr>
                  ))}
                </tbody>
              </table>
            )}
          </div>

          <div className="card">
            <div className="row" style={{ justifyContent: 'space-between', marginBottom: 10 }}>
              <h2 style={{ margin: 0 }}>Saved Smart Rules ({smartRules.length})</h2>
              <button className="btn" onClick={async () => setProposedRules(await api.proposeSmartRules())}>Scan &amp; Propose Rules</button>
            </div>
            <table>
              <thead><tr><th>Priority</th><th>Pattern</th><th>Clean Payee</th><th>Target Account</th><th className="num">Actions</th></tr></thead>
              <tbody>
                {smartRules.map((r) => (
                  <tr key={r.id}>
                    <td className="tabular">{r.priority}</td>
                    <td>
                      <code>{r.pattern}</code>{' '}
                      {r.is_regex && <span className="badge">Regex</span>}
                      {(r.min_amount || r.max_amount) && (
                        <span className="badge" style={{ marginLeft: 4 }}>
                          {r.min_amount ? `>=${r.min_amount}` : ''}{r.min_amount && r.max_amount ? '..' : ''}{r.max_amount ? `<=${r.max_amount}` : ''}
                        </span>
                      )}
                      {r.split_template && r.split_template.length > 0 && (
                        <span className="badge badge-buy" style={{ marginLeft: 4 }}>
                          {r.split_template.length + 1}-Split
                        </span>
                      )}
                    </td>
                    <td>{r.normalized_payee || '—'}</td>
                    <td>{r.target_account_name}</td>
                    <td className="num">
                      <button className="btn" onClick={() => {
                        setRuleEditId(r.id);
                        setRulePattern(r.pattern);
                        setRuleNormalizedPayee(r.normalized_payee || '');
                        setRuleTargetAcctId(r.target_account_id);
                        setRulePriority(r.priority ?? 100);
                        setRuleIsRegex(Boolean(r.is_regex));
                        setRuleMinAmt(r.min_amount ?? '');
                        setRuleMaxAmt(r.max_amount ?? '');
                        setRuleSplitTemplate(
                          (r.split_template ?? []).map((l) => ({
                            account_id: l.account_id,
                            percentage: l.percentage ?? '',
                            fixed_amount: l.fixed_amount ?? '',
                            memo: l.memo ?? '',
                          }))
                        );
                      }}>Edit</button>{' '}
                      <button className="btn btn-danger" onClick={() => setConfirmDlg({
                        title: 'Delete Smart Rule',
                        message: `Delete smart rule "${r.pattern}"?`,
                        confirmLabel: 'Delete',
                        danger: true,
                        onConfirm: async () => { notify(await api.deleteSmartRule(r.id)); setConfirmDlg(null); await onRefresh(); },
                      })}>Delete</button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          {proposedRules.length > 0 && (
            <div className="card">
              <h2>Proposed Rules From Register History</h2>
              <table>
                <thead><tr><th>Pattern</th><th>Clean Payee</th><th className="num">Matches</th><th>Suggested Category</th><th className="num">Action</th></tr></thead>
                <tbody>
                  {proposedRules.map((pr, idx) => (
                    <tr key={idx}>
                      <td><code>{pr.pattern}</code></td>
                      <td>{pr.normalized_payee}</td>
                      <td className="num">{pr.sample_count}</td>
                      <td>
                        <select value={pr.target_account_id} onChange={(e) => setProposedRules((prev) => prev.map((x, i) => (i === idx ? { ...x, target_account_id: e.target.value } : x)))}>
                          {tree.map((n) => <option key={n.account.id} value={n.account.id}>{n.full_path}</option>)}
                        </select>
                      </td>
                      <td className="num">
                        <button className="btn btn-primary" onClick={async () => { notify(await api.upsertSmartRule(null, pr.pattern, pr.normalized_payee, pr.target_account_id, 100)); setProposedRules((prev) => prev.filter((_, i) => i !== idx)); await onRefresh(); }}>Accept Rule</button>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </div>
      )}

      {cashTab === 'budgets' && (
        <div className="grid-eq">
          <div className="card">
            <div className="row" style={{ justifyContent: 'space-between', marginBottom: 10 }}>
              <h2 style={{ margin: 0 }}>{envSummary?.mode === 'envelope' ? 'Zero-Based Envelope Budgets' : 'Flexible Category Budgets'}</h2>
              <div className="row">
                <button className={`btn ${envSummary?.mode !== 'envelope' ? 'btn-primary' : ''}`} onClick={async () => { await api.setBudgetMode('flexible'); setEnvSummary(await api.getEnvelopeBudgetSummary(null)); }}>Flexible</button>
                <button className={`btn ${envSummary?.mode === 'envelope' ? 'btn-primary' : ''}`} onClick={async () => { await api.setBudgetMode('envelope'); setEnvSummary(await api.getEnvelopeBudgetSummary(null)); }}>Envelope</button>
              </div>
            </div>
            {envSummary && envSummary.mode === 'envelope' && (
              <div style={{ padding: 10, marginBottom: 12, borderRadius: 6, border: '1px solid var(--sky)', background: 'var(--sky-soft)' }}>
                <div className="row" style={{ justifyContent: 'space-between', fontSize: 12 }}>
                  <span><b>Month:</b> {envSummary.month}</span>
                  <span><b>Income:</b> {fmtUsd(envSummary.monthly_income)}</span>
                  <span><b>Assigned:</b> {fmtUsd(envSummary.total_assigned)}</span>
                  <span><b>Ready to Assign:</b> <b className={Number(envSummary.ready_to_assign) < 0 ? 'neg' : 'pos'}>{fmtUsd(envSummary.ready_to_assign)}</b></span>
                </div>
              </div>
            )}
            <div className="row" style={{ marginBottom: 14 }}>
              <div style={{ flex: 1, minWidth: 180 }}>
                <SearchableAccountCombobox
                  nodes={tree.filter((n) => n.account.account_type === 'Expense')}
                  value={budAcctId}
                  onChange={setBudAcctId}
                  placeholder="Expense category..."
                  ariaLabel="Budget category"
                />
              </div>
              <input type="number" step="0.01" value={budLimit} onChange={(e) => setBudLimit(e.target.value)} style={{ width: 95 }} />
              <select value={budPeriod} onChange={(e) => setBudPeriod(e.target.value as typeof budPeriod)}>
                <option value="monthly">Monthly</option>
                <option value="quarterly">Quarterly</option>
                <option value="annual">Annual</option>
              </select>
              <label style={{ flexDirection: 'row', alignItems: 'center', gap: 4 }}>
                <input type="checkbox" checked={budRollover} onChange={(e) => setBudRollover(e.target.checked)} /> Rollover
              </label>
              <button
                className="btn btn-primary"
                onClick={async () => {
                  if (!budAcctId) {
                    notify('Select a category first.');
                    return;
                  }
                  await api.upsertBudgetWithPeriod(budEditId, budAcctId, budLimit, budRollover, budPeriod);
                  setBudEditId(null);
                  setBudAcctId('');
                  setBudLimit('500');
                  setBudPeriod('monthly');
                  notify('Budget saved.');
                  await onRefresh();
                }}
              >
                {budEditId ? 'Update' : '+ Save Budget'}
              </button>
              {budEditId && <button className="btn" onClick={() => { setBudEditId(null); setBudAcctId(''); }}>Cancel</button>}
            </div>
            {budgets.length === 0 ? (
              <div className="empty-state"><p style={{ margin: 0 }}>No category budgets yet.</p></div>
            ) : (
              budgets.map((b) => (
                <div key={b.id} style={{ marginBottom: 14 }}>
                  <div className="row" style={{ justifyContent: 'space-between', marginBottom: 4 }}>
                    <span>
                      <b>{b.account_name}</b>{' '}
                      <span className="badge badge-hold">{b.period || 'monthly'}</span>{' '}
                      {b.rollover && <span className="badge badge-buy">Rollover</span>}
                    </span>
                    <div className="row">
                      <span className="tabular">{fmtUsd(b.actual_spent)} / {fmtUsd(b.monthly_limit)} ({b.pct_used}%)</span>
                      <button className="btn" onClick={() => { setBudEditId(b.id); setBudAcctId(b.account_id); setBudLimit(b.monthly_limit); setBudRollover(b.rollover); setBudPeriod((b.period as typeof budPeriod) || 'monthly'); }}>Edit</button>
                      <button className="btn btn-danger" onClick={() => setConfirmDlg({
                        title: 'Delete Budget',
                        message: `Delete budget for "${b.account_name}"?`,
                        confirmLabel: 'Delete',
                        danger: true,
                        onConfirm: async () => { await api.deleteBudget(b.id); setConfirmDlg(null); await onRefresh(); },
                      })}>Del</button>
                    </div>
                  </div>
                  <div className="gauge-bar">
                    <div className="gauge-fill" style={{ width: `${Math.min(100, b.pct_used)}%`, background: b.pct_used > 100 ? 'var(--crimson)' : 'var(--emerald)' }} />
                  </div>
                </div>
              ))
            )}
          </div>

          <div className="card">
            <div className="row" style={{ justifyContent: 'space-between', marginBottom: 10 }}>
              <h2 style={{ margin: 0 }}>Recurring Bills &amp; Auto-Post</h2>
              <div className="row">
                <button className="btn" onClick={async () => { const n = await api.processDueRecurringBills(); notify(n > 0 ? `Auto-posted ${n} bill(s).` : 'No auto-post bills due.'); await onRefresh(); }}>Post Due Bills</button>
                <button className="btn" onClick={async () => { const found = await api.detectSubscriptions(); setDetectedSubs(found); notify(`Detected ${found.length} recurring charge(s).`); }}>Detect Subs</button>
              </div>
            </div>
            <div className="form-grid">
              <input placeholder="Description" value={billDesc} onChange={(e) => setBillDesc(e.target.value)} />
              <input type="number" step="0.01" placeholder="Amount" value={billAmt} onChange={(e) => setBillAmt(e.target.value)} />
              <input type="number" min={7} max={366} value={billCadence} onChange={(e) => setBillCadence(Number(e.target.value))} title="Cadence days" />
              <input type="date" value={billDue} onChange={(e) => setBillDue(e.target.value)} />
              <select value={billFromAcctId} onChange={(e) => setBillFromAcctId(e.target.value)}>
                <option value="">Pay From Account...</option>
                {tree.filter((n) => n.account.account_type === 'Asset' || n.account.account_type === 'Liability').map((n) => <option key={n.account.id} value={n.account.id}>{n.full_path}</option>)}
              </select>
              <select value={billCatAcctId} onChange={(e) => setBillCatAcctId(e.target.value)}>
                <option value="">Category Account...</option>
                {tree.filter((n) => n.account.account_type === 'Expense' || n.account.account_type === 'Income').map((n) => <option key={n.account.id} value={n.account.id}>{n.full_path}</option>)}
              </select>
            </div>
            <div className="row" style={{ marginBottom: 12 }}>
              <input placeholder="Category" value={billCat} onChange={(e) => setBillCat(e.target.value)} style={{ width: 130 }} />
              <label style={{ flexDirection: 'row', alignItems: 'center', gap: 4 }}><input type="checkbox" checked={billIsIncome} onChange={(e) => setBillIsIncome(e.target.checked)} /> Income</label>
              <label style={{ flexDirection: 'row', alignItems: 'center', gap: 4 }}><input type="checkbox" checked={billAutoPost} onChange={(e) => setBillAutoPost(e.target.checked)} /> Auto-post</label>
              <button className="btn btn-primary" onClick={async () => {
                if (!billDesc.trim()) { notify('Enter a description.'); return; }
                await api.upsertRecurringBillFull(billEditId, billDesc, billAmt, billCadence, billDue, billCat, billIsIncome, billFromAcctId || null, billCatAcctId || null, billAutoPost);
                setBillEditId(null); setBillDesc(''); setBillAmt('50.00'); setBillAutoPost(false);
                notify('Recurring bill saved.');
                await onRefresh();
              }}>{billEditId ? 'Update Bill' : '+ Add Bill'}</button>
            </div>

            {detectedSubs.length > 0 && (
              <div style={{ marginBottom: 12, padding: 10, borderRadius: 8, border: '1px solid var(--sky)', background: 'var(--sky-soft)' }}>
                {detectedSubs.map((sub, i) => (
                  <div key={i} className="row" style={{ justifyContent: 'space-between', fontSize: 12, padding: '3px 0' }}>
                    <span><b>{sub.description}</b> · {fmtUsd(sub.estimated_amount)} every {sub.cadence_days}d</span>
                    <button className="btn btn-primary" onClick={async () => { await api.upsertRecurringBill(null, sub.description, sub.estimated_amount, sub.cadence_days, sub.next_due_date, sub.category, false); setDetectedSubs((prev) => prev.filter((_, idx) => idx !== i)); await onRefresh(); }}>+ Add</button>
                  </div>
                ))}
              </div>
            )}

            <table>
              <thead><tr><th>Description</th><th>Next Due</th><th>Cadence</th><th className="num">Amount</th><th className="num">Actions</th></tr></thead>
              <tbody>
                {recurringBills.map((b) => (
                  <tr key={b.id}>
                    <td><b>{b.description}</b> <span style={{ fontSize: 11, color: 'var(--muted)' }}>({b.category})</span></td>
                    <td className="tabular">{b.next_due_date}</td>
                    <td className="tabular">{b.cadence_days}d</td>
                    <td className={`num ${b.is_income ? 'pos' : 'neg'}`}>{b.is_income ? '+' : '-'}{fmtUsd(b.amount)}</td>
                    <td className="num">
                      <button className="btn" onClick={() => { setBillEditId(b.id); setBillDesc(b.description); setBillAmt(b.amount); setBillCadence(b.cadence_days); setBillDue(b.next_due_date); setBillCat(b.category); setBillIsIncome(b.is_income); }}>Edit</button>{' '}
                      <button className="btn btn-danger" onClick={() => setConfirmDlg({
                        title: 'Delete Recurring Bill',
                        message: `Delete "${b.description}"?`,
                        confirmLabel: 'Delete',
                        danger: true,
                        onConfirm: async () => { await api.deleteRecurringBill(b.id); setConfirmDlg(null); await onRefresh(); },
                      })}>Del</button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      )}

      {cashTab === 'watchlists' && (
        <div className="grid-eq">
          <div className="card">
            <h2>Custom Spending Watchlists</h2>
            <div className="form-grid">
              <input placeholder="Watchlist name" value={wlName} onChange={(e) => setWlName(e.target.value)} />
              <input placeholder="#tag filter" value={wlTag} onChange={(e) => setWlTag(e.target.value)} />
              <SearchableAccountCombobox nodes={tree} value={wlAcctId} onChange={setWlAcctId} allowEmpty emptyLabel="Any account" ariaLabel="Watchlist account" />
              <input placeholder="Payee contains" value={wlPayee} onChange={(e) => setWlPayee(e.target.value)} />
            </div>
            <div className="row" style={{ marginBottom: 14 }}>
              <input type="number" step="0.01" value={wlCap} onChange={(e) => setWlCap(e.target.value)} style={{ width: 115 }} />
              <label style={{ flexDirection: 'row', alignItems: 'center', gap: 4 }}><input type="checkbox" checked={wlPinned} onChange={(e) => setWlPinned(e.target.checked)} /> Pin to Command Center</label>
              <button className="btn btn-primary" onClick={async () => { await api.upsertSpendingWatchlist(wlEditId, wlName, wlTag, wlAcctId || null, wlPayee, wlCap, wlPinned); setWlEditId(null); setWlName(''); setWlTag(''); setWlAcctId(''); setWlPayee(''); setWlCap('500'); notify('Watchlist saved.'); await onRefresh(); }}>{wlEditId ? 'Update' : '+ Save Watchlist'}</button>
            </div>
            {spendingWatchlists.map((w) => (
              <div key={w.id} style={{ marginBottom: 12, padding: 10, borderRadius: 8, background: 'var(--surface-2)', border: '1px solid var(--border)' }}>
                <div className="row" style={{ justifyContent: 'space-between', marginBottom: 4 }}>
                  <span><b>{w.name}</b> {w.tag_filter && <span className="badge badge-buy">#{w.tag_filter}</span>} {w.pinned && <span className="badge badge-strong">Pinned</span>}</span>
                  <div className="row">
                    <span className="tabular">{fmtUsd(w.spent_this_month)} / {fmtUsd(w.monthly_cap)} ({w.pct_used}%)</span>
                    <button className="btn" onClick={() => { setWlEditId(w.id); setWlName(w.name); setWlTag(w.tag_filter); setWlAcctId(w.account_id ?? ''); setWlPayee(w.payee_pattern); setWlCap(w.monthly_cap); setWlPinned(w.pinned); }}>Edit</button>
                    <button className="btn btn-danger" onClick={() => setConfirmDlg({
                      title: 'Delete Watchlist',
                      message: `Delete watchlist "${w.name}"?`,
                      confirmLabel: 'Delete',
                      danger: true,
                      onConfirm: async () => { await api.deleteSpendingWatchlist(w.id); setConfirmDlg(null); await onRefresh(); },
                    })}>Del</button>
                  </div>
                </div>
                <div className="gauge-bar"><div className="gauge-fill" style={{ width: `${Math.min(100, w.pct_used)}%`, background: w.pct_used > 100 ? 'var(--crimson)' : 'var(--emerald)' }} /></div>
              </div>
            ))}
          </div>
          <div className="card">
            <h2>Active #Tags Across Accounts</h2>
            {tags.length === 0 ? (
              <div className="empty-state"><p style={{ margin: 0 }}>No #tags added yet.</p></div>
            ) : (
              <div className="row">
                {tags.map((t) => (
                  <button key={t.tag} className="btn" onClick={() => { setSearch(`#${t.tag}`); setCashTab('register'); }}>#{t.tag} ({t.count})</button>
                ))}
              </div>
            )}
          </div>
        </div>
      )}

      {cashTab === 'forecast' && (
        <div className="card">
          <div className="row" style={{ justifyContent: 'space-between', marginBottom: 10 }}>
            <h2 style={{ margin: 0 }}>{forecastDays}-Day Cash Flow &amp; Projected Liquid Balance</h2>
            <div className="row">
              {[30, 90, 180, 365].map((d) => (
                <button key={d} className={`btn ${forecastDays === d ? 'btn-primary' : ''}`} onClick={() => { setForecastDays(d); api.forecastCashflow(d).then(setForecast).catch(() => {}); }}>{d}d</button>
              ))}
            </div>
          </div>
          {forecast.length > 0 && (() => {
            const vals = forecast.map((f) => parseFloat(f.projected_balance) || 0);
            const minV = Math.min(...vals);
            const maxV = Math.max(...vals);
            const span = Math.max(1, maxV - minV);
            const W = 760, H = 170, padL = 68, padR = 16, padT = 14, padB = 26;
            const xAt = (i: number) => (forecast.length === 1 ? padL + (W - padL - padR) / 2 : padL + (i / (forecast.length - 1)) * (W - padL - padR));
            const yAt = (v: number) => padT + (1 - (v - minV) / span) * (H - padT - padB);
            const linePts = forecast.map((f, i) => `${xAt(i).toFixed(1)},${yAt(parseFloat(f.projected_balance) || 0).toFixed(1)}`).join(' ');
            const areaPts = `${padL},${H - padB} ${linePts} ${xAt(forecast.length - 1).toFixed(1)},${H - padB}`;
            return (
              <svg viewBox={`0 0 ${W} ${H}`} style={{ width: '100%', height: 170, display: 'block', marginBottom: 14 }}>
                {[0, 0.5, 1].map((t) => {
                  const v = minV + t * span;
                  const y = yAt(v);
                  return (
                    <g key={t}>
                      <line x1={padL} y1={y} x2={W - padR} y2={y} stroke="var(--border)" strokeDasharray="3 3" />
                      <text x={padL - 8} y={y + 4} textAnchor="end" fontSize="10" fill="var(--muted)">{fmtUsd(v)}</text>
                    </g>
                  );
                })}
                {forecast.length > 1 && <polygon fill="var(--sky-soft)" points={areaPts} />}
                {forecast.length > 1 && <polyline fill="none" stroke="var(--sky)" strokeWidth="2.5" points={linePts} />}
                {forecast.map((f, i) => (
                  <g key={f.date + i}>
                    <circle cx={xAt(i)} cy={yAt(parseFloat(f.projected_balance) || 0)} r="3.5" fill={parseFloat(f.delta) < 0 ? 'var(--crimson)' : 'var(--emerald)'}>
                      <title>{`${f.date} — ${f.note}: ${fmtUsd(f.delta)} → ${fmtUsd(f.projected_balance)}`}</title>
                    </circle>
                    {(i === 0 || i === forecast.length - 1 || i === Math.floor(forecast.length / 2)) && (
                      <text x={xAt(i)} y={H - 6} textAnchor="middle" fontSize="10" fill="var(--muted)">{f.date}</text>
                    )}
                  </g>
                ))}
              </svg>
            );
          })()}
          <table>
            <thead><tr><th>Date</th><th>Scheduled Event</th><th className="num">Cash Delta</th><th className="num">Projected Cash</th></tr></thead>
            <tbody>
              {forecast.map((f, i) => (
                <tr key={i}>
                  <td className="tabular">{f.date}</td>
                  <td>{f.note}</td>
                  <td className={`num ${parseFloat(f.delta) < 0 ? 'neg' : 'pos'}`}>{fmtUsd(f.delta)}</td>
                  <td className="num"><b>{fmtUsd(f.projected_balance)}</b></td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {cashTab === 'insights' && (
        <SpendingInsightsPanel
          onFilterMerchant={(merchant) => {
            setSearch(merchant);
            setCashTab('register');
          }}
          onToast={notify}
        />
      )}

      {cashTab === 'receipts' && (
        <ReceiptsPanel
          accounts={tree.map((n) => n.account)}
          receipts={receipts}
          onRefresh={async () => {
            await onRefresh();
            api.listReceipts(null).then(setReceipts).catch(() => {});
          }}
          onToast={notify}
        />
      )}

      {cashTab === 'sankey' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
          <div className="card">
            <div className="row" style={{ justifyContent: 'space-between', marginBottom: 10 }}>
              <div>
                <h2 style={{ margin: 0 }}>Interactive Cash Flow Sankey</h2>
                <div style={{ fontSize: 12, color: 'var(--muted)' }}>Hover flows or click variance rows below to inspect spending categories.</div>
              </div>
              <div className="row">
                {[1, 3, 6, 12].map((m) => (
                  <button key={m} className={`btn ${sankeyMonths === m ? 'btn-primary' : ''}`} onClick={async () => { setSankeyMonths(m); setSankeyData(await api.getCashFlowSankey(m)); }}>
                    {m}M
                  </button>
                ))}
              </div>
            </div>
            {sankeyData && (
              <>
                <div className="row" style={{ gap: 18, fontSize: 13, marginBottom: 10 }}>
                  <span><b>Income:</b> <span className="pos">{fmtUsd(sankeyData.total_income)}</span></span>
                  <span><b>Expenses:</b> <span className="neg">{fmtUsd(sankeyData.total_expenses)}</span></span>
                  <span><b>Net Savings:</b> <span className={Number(sankeyData.net_savings) >= 0 ? 'pos' : 'neg'}>{fmtUsd(sankeyData.net_savings)}</span></span>
                </div>
                <SankeyFlowChart sankey={sankeyData} fmtUsd={fmtUsd} />
              </>
            )}
          </div>

          <div className="card">
            <div className="row" style={{ justifyContent: 'space-between', marginBottom: 10, flexWrap: 'wrap', gap: 8 }}>
              <div>
                <h2 style={{ margin: 0 }}>Period-over-Period Category Variance</h2>
                {sankeyVelocity && sankeyVelocity.excluded_tx_count > 0 && (
                  <div style={{ fontSize: 12, color: 'var(--muted)' }}>
                    Excluded {sankeyVelocity.excluded_tx_count} one-off txns ({fmtUsd(sankeyVelocity.excluded_total)})
                  </div>
                )}
              </div>
              <div className="row" style={{ gap: 8 }}>
                <label className="row" style={{ gap: 5, fontSize: 12 }}>
                  <input type="checkbox" checked={sankeyExcludeOneOffs} onChange={(e) => setSankeyExcludeOneOffs(e.target.checked)} />
                  Exclude One-Offs
                </label>
                <button className={`btn ${compareMode === 'mom' ? 'btn-primary' : ''}`} onClick={async () => { setCompareMode('mom'); setCompareData(await api.getPeriodComparison('mom')); }}>Month-over-Month</button>
                <button className={`btn ${compareMode === 'yoy' ? 'btn-primary' : ''}`} onClick={async () => { setCompareMode('yoy'); setCompareData(await api.getPeriodComparison('yoy')); }}>Year-over-Year</button>
              </div>
            </div>
            {sankeyVelocity && sankeyVelocity.categories.length > 0 ? (
              <table>
                <thead>
                  <tr><th>Category (Click to Drill Down)</th><th>6M Velocity</th><th className="num">{sankeyVelocity.current_label}</th><th className="num">{sankeyVelocity.prior_label}</th><th className="num">Variance ($)</th><th className="num">Variance (%)</th></tr>
                </thead>
                <tbody>
                  {sankeyVelocity.categories.map((r) => (
                    <tr key={r.account_id} style={{ cursor: 'pointer' }} onClick={() => { setSelectedAcctId(r.account_id); setCashTab('register'); }}>
                      <td><b>{r.category}</b></td>
                      <td><MiniTrendSparkline values={r.monthly_sparkline.map(([, v]) => Number(v) || 0)} /></td>
                      <td className="num">{fmtUsd(r.current_amount)}</td>
                      <td className="num">{fmtUsd(r.prior_amount)}</td>
                      <td className={`num ${Number(r.delta_amount) > 0 ? 'neg' : 'pos'}`}>{Number(r.delta_amount) > 0 ? '+' : ''}{fmtUsd(r.delta_amount)}</td>
                      <td className={`num ${r.delta_pct > 0 ? 'neg' : 'pos'}`}>{r.delta_pct > 0 ? '+' : ''}{r.delta_pct.toFixed(1)}%</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            ) : compareData && compareData.rows.length > 0 ? (
              <table>
                <thead>
                  <tr><th>Category (Click to Drill Down)</th><th className="num">{compareData.current_label}</th><th className="num">{compareData.prior_label}</th><th className="num">Variance ($)</th><th className="num">Variance (%)</th></tr>
                </thead>
                <tbody>
                  {compareData.rows.map((r) => (
                    <tr key={r.account_id} style={{ cursor: 'pointer' }} onClick={() => { setSelectedAcctId(r.account_id); setCashTab('register'); }}>
                      <td><b>{r.category}</b></td>
                      <td className="num">{fmtUsd(r.current_amount)}</td>
                      <td className="num">{fmtUsd(r.prior_amount)}</td>
                      <td className={`num ${Number(r.delta_amount) > 0 ? 'neg' : 'pos'}`}>{Number(r.delta_amount) > 0 ? '+' : ''}{fmtUsd(r.delta_amount)}</td>
                      <td className={`num ${r.delta_pct > 0 ? 'neg' : 'pos'}`}>{r.delta_pct > 0 ? '+' : ''}{r.delta_pct.toFixed(1)}%</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            ) : (
              <div className="empty-state"><p style={{ margin: 0 }}>No category spend data available for this period.</p></div>
            )}
          </div>
        </div>
      )}

      {cashTab === 'register' && <PaycheckAuditPanel tree={tree} onRefresh={onRefresh} notify={notify} />}
      {cashTab === 'rules' && <RewardsSweepPanel tree={tree} onRefresh={onRefresh} notify={notify} />}
      {cashTab === 'forecast' && <CashFlowRadarPanel />}
      {cashTab === 'budgets' && <EnvelopesAndReimbursementsPanel />}

      <ConfirmDialog dialog={confirmDlg} onCancel={() => setConfirmDlg(null)} onConfirm={() => { void confirmDlg?.onConfirm(); }} />
      <StatementReconcileModal
        open={stmtReconcileOpen}
        tree={tree}
        initialAccountId={selectedAcctId || undefined}
        title="Reconcile Account from Statement"
        notify={notify}
        onClose={() => setStmtReconcileOpen(false)}
        onReconciled={async () => {
          await onRefresh();
          loadRegister();
        }}
      />
    </>
  );
}
