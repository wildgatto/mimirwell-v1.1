import React, { useMemo, useState } from 'react';
import { api, AccountInvestmentRollup, AccountTreeNode, Holding } from '../api';
import { ConfirmDialog, ConfirmDialogState } from './ConfirmDialog';
import { StatementReconcileModal } from './StatementReconcileModal';

interface Props {
  accounts: AccountTreeNode[];
  holdings: Holding[];
  investmentRollups: AccountInvestmentRollup[];
  fmtUsd: (v: string | number) => string;
  notify: (msg: string) => void;
  onRefresh: () => Promise<void>;
  onImportStatement?: () => void;
}

const SECURITY_TYPES = ['Stock', 'Mutual Fund', 'ETF', 'Bond', 'REIT', 'Cash / Core', 'Crypto', 'Other'];
const TAX_BUCKETS = ['Taxable', 'Traditional', 'Roth', 'Hsa', 'Exempt'];

export const HoldingsManagerPanel: React.FC<Props> = ({
  accounts,
  holdings,
  investmentRollups,
  fmtUsd,
  notify,
  onRefresh,
  onImportStatement,
}) => {
  const [collapsedIds, setCollapsedIds] = useState<Set<string>>(new Set());
  const [editingAccountId, setEditingAccountId] = useState<string | null>(null);
  const [acctParentId, setAcctParentId] = useState<string>('');
  const [acctCategory, setAcctCategory] = useState<string>('Investments');
  const [acctBucket, setAcctBucket] = useState<string>('Taxable');
  const [editPosShares, setEditPosShares] = useState<string>('');
  const [editPosCostBasis, setEditPosCostBasis] = useState<string>('');
  const [editPosPrice, setEditPosPrice] = useState<string>('');
  const [confirmDlg, setConfirmDlg] = useState<ConfirmDialogState | null>(null);
  const [acctName, setAcctName] = useState<string>('');

  const [showHoldingForm, setShowHoldingForm] = useState(false);
  const [editHoldingId, setEditHoldingId] = useState<string | null>(null);
  const [hAccountId, setHAccountId] = useState<string>('');
  const [hTicker, setHTicker] = useState<string>('');
  const [hAssetClass, setHAssetClass] = useState<string>('Stock');
  const [hSector, setHSector] = useState<string>('Broad Market');
  const [hShares, setHShares] = useState<string>('0');
  const [hCostBasis, setHCostBasis] = useState<string>('0');
  const [hPrice, setHPrice] = useState<string>('0');
  const [hEr, setHEr] = useState<string>('0.03');
  const [hDivYield, setHDivYield] = useState<string>('1.50');
  const [hTargetMv, setHTargetMv] = useState<string>('');
  const [filterAcctId, setFilterAcctId] = useState<string>('');

  const [showNewInvAcct, setShowNewInvAcct] = useState(false);
  const [newInvName, setNewInvName] = useState('');
  const [newInvParentId, setNewInvParentId] = useState('');
  const [newInvBucket, setNewInvBucket] = useState('Taxable');
  const [positionsAcctId, setPositionsAcctId] = useState<string | null>(null);
  const [inlineShares, setInlineShares] = useState<Record<string, string>>({});
  const [showInlineAddPos, setShowInlineAddPos] = useState(false);
  const [inlineTicker, setInlineTicker] = useState('');
  const [inlineAssetClass, setInlineAssetClass] = useState('Stock');
  const [inlineNewShares, setInlineNewShares] = useState('');
  const [inlineNewPrice, setInlineNewPrice] = useState('');
  const [inlineNewCostBasis, setInlineNewCostBasis] = useState('');
  const [reconcileOpen, setReconcileOpen] = useState(false);
  const [reconcileAcctId, setReconcileAcctId] = useState<string | undefined>(undefined);

  const rollupChildren = useMemo(() => {
    const map = new Map<string, number>();
    for (const r of investmentRollups) {
      if (r.parent_id) {
        map.set(r.parent_id, (map.get(r.parent_id) ?? 0) + 1);
      }
    }
    return map;
  }, [investmentRollups]);

  const rollupById = useMemo(() => {
    const map = new Map<string, AccountInvestmentRollup>();
    for (const r of investmentRollups) map.set(r.account_id, r);
    return map;
  }, [investmentRollups]);

  const visibleRollups = useMemo(() => {
    return investmentRollups.filter((r) => {
      let cur = r.parent_id;
      let guard = 0;
      while (cur && guard < 20) {
        if (collapsedIds.has(cur)) return false;
        cur = rollupById.get(cur)?.parent_id ?? null;
        guard++;
      }
      return true;
    });
  }, [investmentRollups, collapsedIds, rollupById]);

  const toggleCollapse = (id: string) => {
    setCollapsedIds((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  const collapseAll = () => {
    const parents = new Set<string>();
    for (const [pid] of rollupChildren.entries()) parents.add(pid);
    setCollapsedIds(parents);
  };

  const expandAll = () => setCollapsedIds(new Set());

  const assetAccounts = useMemo(
    () => accounts.filter((a) => a.account.account_type === 'Asset' && !a.account.closed),
    [accounts]
  );

  const startEditAccount = (node: AccountTreeNode) => {
    setEditingAccountId(node.account.id);
    setAcctName(node.account.name);
    setAcctParentId(node.account.parent_id ?? '');
    setAcctCategory(node.account.asset_category || 'Investments');
    setAcctBucket(node.account.tax_bucket || 'Taxable');
    const matched = holdings.find((h) => h.account_id === node.account.id);
    setEditPosShares(matched ? String(matched.shares) : '');
    setEditPosCostBasis(matched ? String(matched.cost_basis) : '');
    setEditPosPrice(matched ? String(matched.current_price) : '');
  };

  const saveEditAccount = async (node: AccountTreeNode) => {
    try {
      await api.upsertAccount({
        ...node.account,
        name: acctName.trim() || node.account.name,
        parent_id: acctParentId ? acctParentId : null,
        asset_category: acctCategory,
        tax_bucket: acctBucket as any,
      });
      const matched = holdings.find((h) => h.account_id === node.account.id);
      if (matched && editPosShares !== '') {
        const sharesNum = parseFloat(editPosShares) || 0;
        const cbNum = parseFloat(editPosCostBasis) || 0;
        const pxNum = parseFloat(editPosPrice);
        const unitPrice = !Number.isNaN(pxNum) && pxNum >= 0
          ? pxNum
          : (Number(matched.shares) > 0 ? Number(matched.market_value) / Number(matched.shares) : Number(matched.current_price || 0));
        await api.upsertHolding({
          accountId: matched.account_id,
          ticker: matched.ticker,
          assetClass: matched.asset_class || 'Equity',
          sector: matched.sector || 'Unknown',
          shares: String(sharesNum),
          costBasis: String(cbNum),
          currentPrice: String(unitPrice),
          expenseRatioPct: matched.expense_ratio_pct ?? 0,
          dividendYieldPct: matched.dividend_yield_pct ?? 0,
        });
        if (unitPrice > 0 && matched.ticker.toUpperCase() !== 'CASH') {
          await api.setTickerManualPrice(matched.ticker, String(unitPrice), false);
        }
      }
      setEditingAccountId(null);
      await onRefresh();
      notify(`Updated account "${acctName.trim() || node.account.name}".`);
    } catch (e) {
      notify(`${e}`);
    }
  };

  const createInvestmentAccount = async () => {
    const name = newInvName.trim();
    if (!name) {
      notify('Enter a name for the new investment account.');
      return;
    }
    try {
      const defaultParent =
        newInvParentId ||
        accounts.find((a) => a.account.name.trim().toLowerCase() === 'investments')?.account.id ||
        null;
      await api.upsertAccount({
        id: crypto.randomUUID(),
        name,
        account_type: 'Asset',
        parent_id: defaultParent,
        currency: 'USD',
        tax_bucket: newInvBucket as any,
        asset_category: 'Investments',
        owner: 'Primary',
        is_liquid: false,
        linked_asset_id: null,
        beneficiary: '',
        hidden: false,
        closed: false,
      });
      setNewInvName('');
      setNewInvParentId('');
      setShowNewInvAcct(false);
      await onRefresh();
      notify(`Created investment account "${name}".`);
    } catch (e) {
      notify(`${e}`);
    }
  };

  const openNewHolding = (presetAccountId?: string) => {
    setEditHoldingId(null);
    const defaultAcct =
      (presetAccountId ? assetAccounts.find((a) => a.account.id === presetAccountId) : undefined) ??
      assetAccounts.find((a) => a.account.asset_category === 'Investments') ??
      assetAccounts[0];
    setHAccountId(defaultAcct?.account.id ?? '');
    setHTicker('');
    setHAssetClass('Stock');
    setHSector('Broad Market');
    setHShares('10');
    setHCostBasis('1000');
    setHPrice('100');
    setHEr('0.03');
    setHDivYield('1.50');
    setHTargetMv('');
    setShowHoldingForm(true);
  };

  const openEditHolding = (h: Holding) => {
    setEditHoldingId(h.id);
    setHAccountId(h.account_id);
    setHTicker(h.ticker);
    setHAssetClass(h.asset_class || 'Stock');
    setHSector(h.sector || 'Broad Market');
    setHShares(String(h.shares));
    setHCostBasis(String(h.cost_basis));
    setHPrice(String(h.current_price));
    setHEr(String(h.expense_ratio_pct));
    setHDivYield(String(h.dividend_yield_pct));
    setHTargetMv(String(h.market_value));
    setShowHoldingForm(true);
  };

  const saveHolding = async () => {
    if (!hAccountId || !hTicker.trim()) {
      notify('Select an investment account and enter a ticker symbol.');
      return;
    }
    try {
      const payload = {
        accountId: hAccountId,
        ticker: hTicker.trim().toUpperCase(),
        assetClass: hAssetClass,
        sector: hSector.trim() || 'Broad Market',
        shares: hShares || '0',
        costBasis: hCostBasis || '0',
        currentPrice: hPrice || '0',
        expenseRatioPct: parseFloat(hEr) || 0,
        dividendYieldPct: parseFloat(hDivYield) || 0,
      };
      if (editHoldingId) {
        await api.updateHolding({ id: editHoldingId, ...payload });
        notify(`Updated ${payload.ticker} position.`);
      } else {
        await api.upsertHolding(payload);
        notify(`Added ${payload.ticker} position.`);
      }
      setShowHoldingForm(false);
      setEditHoldingId(null);
      await onRefresh();
    } catch (e) {
      notify(`${e}`);
    }
  };

  const saveInlinePosition = async (accountId: string, accountName: string) => {
    const ticker = inlineTicker.trim().toUpperCase();
    if (!ticker) {
      notify('Enter a ticker symbol (e.g. VTI, SPAXX, CASH).');
      return;
    }
    const sharesNum = parseFloat(inlineNewShares) || 0;
    const priceNum = parseFloat(inlineNewPrice) || 0;
    const costBasisVal = inlineNewCostBasis.trim() || (sharesNum * priceNum).toFixed(2);
    try {
      await api.upsertHolding({
        accountId,
        ticker,
        assetClass: inlineAssetClass,
        sector: inlineAssetClass === 'Cash / Core' ? 'Cash' : 'Broad Market',
        shares: inlineNewShares.trim() || '0',
        costBasis: costBasisVal,
        currentPrice: inlineNewPrice.trim() || '0',
        expenseRatioPct: 0,
        dividendYieldPct: 0,
      });
      setInlineTicker('');
      setInlineNewShares('');
      setInlineNewCostBasis('');
      setShowInlineAddPos(false);
      await onRefresh();
      notify(`Added ${ticker} position to ${accountName}.`);
    } catch (e) {
      notify(`${e}`);
    }
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
      {/* SECTION 1: Collapsible Investment Account Rollup */}
      <div className="card">
        <div className="header-row" style={{ marginBottom: 10 }}>
          <div>
            <h2 style={{ margin: 0 }}>1. Investment Account Rollup (Parent &amp; Sub-Accounts)</h2>
            <div style={{ fontSize: 12, color: 'var(--muted)' }}>
              Values roll up dynamically from Shares Held × Ticker DB Price. Click any parent arrow to collapse/expand.
            </div>
          </div>
          <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap' }}>
            <button className="btn btn-sm btn-primary" onClick={() => setShowNewInvAcct((v) => !v)}>
              {showNewInvAcct ? 'Close Form' : '+ New Investment Account'}
            </button>
            {onImportStatement && (
              <button className="btn btn-sm" onClick={onImportStatement}>Import Statement</button>
            )}
            <button
              className="btn btn-sm"
              onClick={() => {
                setReconcileAcctId(undefined);
                setReconcileOpen(true);
              }}
            >
              Reconcile Statement
            </button>
            <button className="btn btn-sm" onClick={expandAll}>Expand All</button>
            <button className="btn btn-sm" onClick={collapseAll}>Collapse All</button>
            <button
              className="btn btn-sm"
              title="Backfill tax_bucket on existing sub-accounts from their top-level parent account"
              onClick={async () => {
                try {
                  const n = await api.syncSubaccountTaxBuckets();
                  await onRefresh();
                  notify(n > 0 ? `Synced tax bucket on ${n} sub-account(s).` : 'All sub-account tax buckets are already synced.');
                } catch (e) {
                  notify(`${e}`);
                }
              }}
            >
              Sync Tax Buckets
            </button>
            <button
              className="btn btn-sm btn-primary"
              onClick={async () => {
                try {
                  const n = await api.syncInvestmentPortfolios();
                  await onRefresh();
                  notify(n > 0 ? `Auto-built ${n} investment portfolio position(s).` : 'Investment portfolios are already synced.');
                } catch (e) {
                  notify(`${e}`);
                }
              }}
            >
              Sync Portfolios from Accounts
            </button>
          </div>
        </div>

        {showNewInvAcct && (
          <div className="surface-tint" style={{ padding: 10, marginBottom: 12, display: 'flex', flexWrap: 'wrap', gap: 8, alignItems: 'center' }}>
            <input
              placeholder="New Investment Account Name (e.g. Brokerage, 401k)"
              value={newInvName}
              onChange={(e) => setNewInvName(e.target.value)}
              style={{ width: 260 }}
            />
            <select value={newInvParentId} onChange={(e) => setNewInvParentId(e.target.value)}>
              <option value="">Parent: Investments (default)</option>
              {assetAccounts.map((a) => (
                <option key={a.account.id} value={a.account.id}>Parent: {a.full_path}</option>
              ))}
            </select>
            <select value={newInvBucket} onChange={(e) => setNewInvBucket(e.target.value)}>
              {TAX_BUCKETS.map((b) => (
                <option key={b} value={b}>Bucket: {b}</option>
              ))}
            </select>
            <button className="btn btn-sm btn-primary" onClick={createInvestmentAccount}>Create Account</button>
          </div>
        )}

        {visibleRollups.length === 0 ? (
          <p style={{ color: 'var(--muted)', fontSize: 13 }}>
            No investment rollups yet. Assign an Asset account to <b>Investments</b> below or add a security position.
          </p>
        ) : (
          <table>
            <thead>
              <tr>
                <th>Account Path</th>
                <th className="right">Positions</th>
                <th className="right">Market Value</th>
                <th className="right">Unrealized Gain</th>
                <th className="right">Est. Div/yr</th>
                <th className="right">Weighted ER</th>
                <th>Actions</th>
              </tr>
            </thead>
            <tbody>
              {visibleRollups.map((r) => {
                const hasKids = (rollupChildren.get(r.account_id) ?? 0) > 0;
                const isCollapsed = collapsedIds.has(r.account_id);
                const acctNode = accounts.find((a) => a.account.id === r.account_id);
                const acctDirectHoldings = holdings.filter((h) => h.account_id === r.account_id);
                const isEditing = editingAccountId === r.account_id;
                return (
                  <React.Fragment key={r.account_id}>
                    <tr style={{ fontWeight: r.depth === 0 ? 600 : 400 }}>
                      <td style={{ paddingLeft: 8 + r.depth * 16 }}>
                        {hasKids ? (
                          <button
                            className="btn btn-sm"
                            style={{ padding: '1px 6px', marginRight: 6 }}
                            onClick={() => toggleCollapse(r.account_id)}
                            title={isCollapsed ? 'Expand sub-accounts' : 'Collapse sub-accounts'}
                          >
                            {isCollapsed ? '▸' : '▾'}
                          </button>
                        ) : (
                          <span style={{ display: 'inline-block', width: 24 }} />
                        )}
                        {r.account_name}
                        {acctDirectHoldings.length === 1 && (
                          <span className="pill" style={{ marginLeft: 8, fontSize: 11 }}>
                            {acctDirectHoldings[0].ticker} · {Number(acctDirectHoldings[0].shares).toLocaleString()} sh @ {fmtUsd(acctDirectHoldings[0].current_price)}
                          </span>
                        )}
                        <span style={{ fontSize: 11, color: 'var(--muted)', marginLeft: 6 }}>({r.full_path})</span>
                      </td>
                      <td className="right tabular">
                        <button
                          className="btn btn-sm"
                          title="Edit position counts directly for this account"
                          onClick={() => {
                            if (positionsAcctId === r.account_id) {
                              setPositionsAcctId(null);
                              setShowInlineAddPos(false);
                            } else {
                              const isCashAcct = r.account_name.toLowerCase().includes('cash');
                              const acctHoldings = holdings.filter((x) => x.account_id === r.account_id);
                              const next: Record<string, string> = {};
                              for (const h of acctHoldings) {
                                next[h.id] = h.shares;
                              }
                              setInlineShares(next);
                              setInlineTicker('');
                              setInlineAssetClass(isCashAcct ? 'Cash / Core' : 'Stock');
                              setInlineNewShares('');
                              setInlineNewPrice(isCashAcct ? '1.00' : '');
                              setInlineNewCostBasis('');
                              setShowInlineAddPos(acctHoldings.length === 0);
                              setPositionsAcctId(r.account_id);
                            }
                          }}
                        >
                          {r.holding_count} {positionsAcctId === r.account_id ? '▴' : '▾'}
                        </button>
                      </td>
                      <td className="right tabular">{fmtUsd(r.market_value)}</td>
                      <td className={`right tabular ${parseFloat(r.unrealized_gain) < 0 ? 'neg' : 'pos'}`}>
                        {fmtUsd(r.unrealized_gain)}
                      </td>
                      <td className="right tabular pos">{fmtUsd(r.est_annual_dividend)}</td>
                      <td className="right tabular">{r.weighted_expense_ratio_pct.toFixed(2)}%</td>
                      <td>
                        {acctNode && (
                          <div style={{ display: 'flex', gap: 6 }}>
                            <button
                              className="btn btn-sm"
                              title={`Reconcile ${acctNode.account.name} from statement`}
                              onClick={() => {
                                setReconcileAcctId(acctNode.account.id);
                                setReconcileOpen(true);
                              }}
                            >
                              Reconcile
                            </button>
                            <button className="btn btn-sm" onClick={() => (isEditing ? setEditingAccountId(null) : startEditAccount(acctNode))}>
                              {isEditing ? 'Cancel' : 'Edit'}
                            </button>
                            <button
                              className="btn btn-sm btn-danger"
                              title={`Delete ${acctNode.account.name} and its transactions`}
                              onClick={() =>
                                setConfirmDlg({
                                  title: 'Delete Investment Account',
                                  message: `Delete account "${acctNode.account.name}" and all its transactions? This cannot be undone.`,
                                  confirmLabel: 'Delete Account',
                                  danger: true,
                                  onConfirm: async () => {
                                    try {
                                      const msg = await api.deleteAccount(acctNode.account.id, true);
                                      if (editingAccountId === acctNode.account.id) setEditingAccountId(null);
                                      setConfirmDlg(null);
                                      await onRefresh();
                                      notify(msg);
                                    } catch (e) {
                                      notify(`${e}`);
                                    }
                                  },
                                })
                              }
                            >
                              Delete
                            </button>
                          </div>
                        )}
                      </td>
                    </tr>
                    {positionsAcctId === r.account_id && (
                      <tr>
                        <td colSpan={7} style={{ background: 'var(--sky-soft)', padding: 10 }}>
                          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 8 }}>
                            <strong style={{ fontSize: 12 }}>Edit Position Counts — {r.account_name}</strong>
                            <div style={{ display: 'flex', gap: 6 }}>
                              <button
                                className="btn btn-sm btn-primary"
                                onClick={() => setShowInlineAddPos((v) => !v)}
                              >
                                {showInlineAddPos ? 'Hide Add Form' : '+ Add Position'}
                              </button>
                              <button
                                className="btn btn-sm"
                                onClick={() => {
                                  setPositionsAcctId(null);
                                  setShowInlineAddPos(false);
                                }}
                              >
                                Close
                              </button>
                            </div>
                          </div>
                          {holdings.filter((h) => h.account_id === r.account_id).length === 0 ? (
                            <div style={{ fontSize: 12, color: 'var(--muted)', marginBottom: showInlineAddPos ? 8 : 0 }}>
                              No positions in this account yet.
                            </div>
                          ) : (
                            <table style={{ width: '100%', marginBottom: showInlineAddPos ? 10 : 0 }}>
                              <thead>
                                <tr>
                                  <th>Ticker</th>
                                  <th className="right">Shares</th>
                                  <th className="right">Price</th>
                                  <th className="right">Market Value</th>
                                  <th className="right">Action</th>
                                </tr>
                              </thead>
                              <tbody>
                                {holdings
                                  .filter((h) => h.account_id === r.account_id)
                                  .map((h) => {
                                    const shVal = inlineShares[h.id] ?? h.shares;
                                    const mv = (parseFloat(shVal) || 0) * (parseFloat(h.current_price) || 0);
                                    return (
                                      <tr key={h.id}>
                                        <td><strong>{h.ticker}</strong></td>
                                        <td className="right">
                                          <input
                                            className="tabular"
                                            value={shVal}
                                            onChange={(e) => setInlineShares((prev) => ({ ...prev, [h.id]: e.target.value }))}
                                            style={{ width: 110, textAlign: 'right' }}
                                          />
                                        </td>
                                        <td className="right tabular">{fmtUsd(h.current_price)}</td>
                                        <td className="right tabular">{fmtUsd(mv)}</td>
                                        <td className="right">
                                          <div style={{ display: 'flex', gap: 4, justifyContent: 'flex-end' }}>
                                            <button
                                              className="btn btn-sm btn-primary"
                                              onClick={async () => {
                                                try {
                                                  await api.updateHolding({
                                                    id: h.id,
                                                    accountId: h.account_id,
                                                    ticker: h.ticker,
                                                    assetClass: h.asset_class,
                                                    sector: h.sector,
                                                    shares: shVal || '0',
                                                    costBasis: h.cost_basis,
                                                    currentPrice: h.current_price,
                                                    expenseRatioPct: h.expense_ratio_pct,
                                                    dividendYieldPct: h.dividend_yield_pct,
                                                  });
                                                  notify(`Updated ${h.ticker} shares to ${shVal}.`);
                                                  await onRefresh();
                                                } catch (e) {
                                                  notify(`${e}`);
                                                }
                                              }}
                                            >
                                              Save
                                            </button>
                                            <button
                                              className="btn btn-sm btn-danger"
                                              title={`Delete ${h.ticker} from this account`}
                                              onClick={async () => {
                                                try {
                                                  await api.deleteHolding(h.id);
                                                  notify(`Deleted ${h.ticker}.`);
                                                  await onRefresh();
                                                } catch (e) {
                                                  notify(`${e}`);
                                                }
                                              }}
                                            >
                                              Del
                                            </button>
                                          </div>
                                        </td>
                                      </tr>
                                    );
                                  })}
                              </tbody>
                            </table>
                          )}
                          {showInlineAddPos && (
                            <div
                              className="surface-tint"
                              style={{ padding: 8, display: 'flex', flexWrap: 'wrap', gap: 8, alignItems: 'flex-end' }}
                            >
                              <label style={{ fontSize: 11 }}>
                                Ticker
                                <input
                                  value={inlineTicker}
                                  onChange={(e) => setInlineTicker(e.target.value.toUpperCase())}
                                  placeholder="e.g. SPAXX, VTI"
                                  style={{ width: 110, display: 'block' }}
                                />
                              </label>
                              <label style={{ fontSize: 11 }}>
                                Type
                                <select
                                  value={inlineAssetClass}
                                  onChange={(e) => setInlineAssetClass(e.target.value)}
                                  style={{ display: 'block' }}
                                >
                                  {SECURITY_TYPES.map((t) => (
                                    <option key={t} value={t}>{t}</option>
                                  ))}
                                </select>
                              </label>
                              <label style={{ fontSize: 11 }}>
                                Shares
                                <input
                                  type="number"
                                  step="0.0001"
                                  value={inlineNewShares}
                                  onChange={(e) => setInlineNewShares(e.target.value)}
                                  placeholder="0"
                                  style={{ width: 100, display: 'block' }}
                                />
                              </label>
                              <label style={{ fontSize: 11 }}>
                                Price ($)
                                <input
                                  type="number"
                                  step="0.01"
                                  value={inlineNewPrice}
                                  onChange={(e) => setInlineNewPrice(e.target.value)}
                                  placeholder="0.00"
                                  style={{ width: 95, display: 'block' }}
                                />
                              </label>
                              <label style={{ fontSize: 11 }}>
                                Cost Basis ($)
                                <input
                                  type="number"
                                  step="0.01"
                                  value={inlineNewCostBasis}
                                  onChange={(e) => setInlineNewCostBasis(e.target.value)}
                                  placeholder="Auto (Shares × Price)"
                                  style={{ width: 135, display: 'block' }}
                                />
                              </label>
                              <button
                                className="btn btn-sm btn-primary"
                                onClick={() => saveInlinePosition(r.account_id, r.account_name)}
                              >
                                Add Position
                              </button>
                              <button
                                className="btn btn-sm"
                                title="Open full security position form pre-selected to this account"
                                onClick={() => openNewHolding(r.account_id)}
                              >
                                Full Form...
                              </button>
                            </div>
                          )}
                        </td>
                      </tr>
                    )}
                    {isEditing && acctNode && (
                      <tr>
                        <td colSpan={7} style={{ background: 'var(--surface-tint)', padding: 10 }}>
                          <div style={{ display: 'flex', flexWrap: 'wrap', gap: 8, alignItems: 'center' }}>
                            <input
                              value={acctName}
                              onChange={(e) => setAcctName(e.target.value)}
                              placeholder="Account Name"
                              style={{ width: 180 }}
                            />
                            <select value={acctParentId} onChange={(e) => setAcctParentId(e.target.value)}>
                              <option value="">(Top-Level Investment Parent)</option>
                              {assetAccounts
                                .filter((a) => a.account.id !== acctNode.account.id)
                                .map((a) => (
                                  <option key={a.account.id} value={a.account.id}>
                                    Parent: {a.full_path}
                                  </option>
                                ))}
                            </select>
                            <select value={acctCategory} onChange={(e) => setAcctCategory(e.target.value)}>
                              <option value="Investments">Category: Investments</option>
                              <option value="Cash">Category: Cash</option>
                              <option value="Real Estate">Category: Real Estate</option>
                              <option value="Crypto">Category: Crypto</option>
                              <option value="Other">Category: Other</option>
                            </select>
                            <select value={acctBucket} onChange={(e) => setAcctBucket(e.target.value)}>
                              {TAX_BUCKETS.map((b) => (
                                <option key={b} value={b}>Bucket: {b}</option>
                              ))}
                            </select>
                            {editPosShares !== '' && (
                              <>
                                <input
                                  type="number"
                                  step="any"
                                  value={editPosShares}
                                  onChange={(e) => setEditPosShares(e.target.value)}
                                  placeholder="Shares"
                                  title="Shares Held"
                                  style={{ width: 95 }}
                                />
                                <input
                                  type="number"
                                  step="any"
                                  value={editPosCostBasis}
                                  onChange={(e) => setEditPosCostBasis(e.target.value)}
                                  placeholder="Cost Basis ($)"
                                  title="Cost Basis ($)"
                                  style={{ width: 110 }}
                                />
                                <input
                                  type="number"
                                  step="any"
                                  value={editPosPrice}
                                  onChange={(e) => setEditPosPrice(e.target.value)}
                                  placeholder="Price ($)"
                                  title="Price per Share ($)"
                                  style={{ width: 95 }}
                                />
                              </>
                            )}
                            <button className="btn btn-sm btn-primary" onClick={() => saveEditAccount(acctNode)}>
                              Save Account
                            </button>
                          </div>
                        </td>
                      </tr>
                    )}
                  </React.Fragment>
                );
              })}
            </tbody>
          </table>
        )}

        {showHoldingForm && (
          <div className="surface-tint" style={{ padding: 12, marginTop: 12 }}>
            <div className="header-row" style={{ marginBottom: 8, flexWrap: 'wrap', gap: 8 }}>
              <strong>{editHoldingId ? `Edit Position (${hTicker})` : 'Add New Security Position'}</strong>
              <div style={{ display: 'flex', alignItems: 'center', gap: 8, fontSize: 12, flexWrap: 'wrap' }}>
                <span className="tabular" style={{ color: 'var(--sky)', fontWeight: 600 }}>
                  Live Market Value: {fmtUsd((parseFloat(hShares) || 0) * (parseFloat(hPrice) || 0))}
                  {' '}({parseFloat(hShares) || 0} × {fmtUsd(parseFloat(hPrice) || 0)})
                </span>
                <input
                  placeholder="Target Market Value ($)"
                  value={hTargetMv}
                  onChange={(e) => setHTargetMv(e.target.value)}
                  style={{ width: 150 }}
                />
                <button
                  className="btn btn-sm"
                  type="button"
                  onClick={() => {
                    const mv = parseFloat(hTargetMv) || 0;
                    const px = parseFloat(hPrice) || 0;
                    if (mv > 0 && px > 0) {
                      setHShares((mv / px).toFixed(4));
                    } else {
                      notify('Enter both a positive Current Price and Target Market Value.');
                    }
                  }}
                >
                  Calc Shares = MV ÷ Price
                </button>
              </div>
            </div>
            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(150px, 1fr))', gap: 8 }}>
              <label style={{ fontSize: 11 }}>
                Investment Account
                <select value={hAccountId} onChange={(e) => setHAccountId(e.target.value)} style={{ width: '100%' }}>
                  <option value="">Select Account...</option>
                  {assetAccounts.map((a) => (
                    <option key={a.account.id} value={a.account.id}>{a.full_path}</option>
                  ))}
                </select>
              </label>
              <label style={{ fontSize: 11 }}>
                Ticker Symbol
                <input value={hTicker} onChange={(e) => setHTicker(e.target.value.toUpperCase())} placeholder="e.g. VTI, FXAIX, AAPL" style={{ width: '100%' }} />
              </label>
              <label style={{ fontSize: 11 }}>
                Security Type
                <select value={hAssetClass} onChange={(e) => setHAssetClass(e.target.value)} style={{ width: '100%' }}>
                  {SECURITY_TYPES.map((t) => <option key={t} value={t}>{t}</option>)}
                </select>
              </label>
              <label style={{ fontSize: 11 }}>
                Sector / Category
                <input value={hSector} onChange={(e) => setHSector(e.target.value)} placeholder="e.g. US Equity" style={{ width: '100%' }} />
              </label>
              <label style={{ fontSize: 11 }}>
                Shares Held
                <input type="number" step="0.0001" value={hShares} onChange={(e) => setHShares(e.target.value)} style={{ width: '100%' }} />
              </label>
              <label style={{ fontSize: 11 }}>
                Price / Share ($)
                <input type="number" step="0.01" value={hPrice} onChange={(e) => setHPrice(e.target.value)} style={{ width: '100%' }} />
              </label>
              <label style={{ fontSize: 11 }}>
                Total Cost Basis ($)
                <input type="number" step="0.01" value={hCostBasis} onChange={(e) => setHCostBasis(e.target.value)} style={{ width: '100%' }} />
              </label>
              <label style={{ fontSize: 11 }}>
                Expense Ratio (%)
                <input type="number" step="0.01" value={hEr} onChange={(e) => setHEr(e.target.value)} style={{ width: '100%' }} />
              </label>
              <label style={{ fontSize: 11 }}>
                Dividend Yield (%)
                <input type="number" step="0.01" value={hDivYield} onChange={(e) => setHDivYield(e.target.value)} style={{ width: '100%' }} />
              </label>
            </div>
            <div style={{ display: 'flex', gap: 8, marginTop: 10 }}>
              <button className="btn btn-sm btn-primary" onClick={saveHolding}>Save Position</button>
              <button className="btn btn-sm" onClick={() => { setShowHoldingForm(false); setEditHoldingId(null); }}>Cancel</button>
            </div>
          </div>
        )}
      </div>

      <ConfirmDialog dialog={confirmDlg} onCancel={() => setConfirmDlg(null)} onConfirm={() => { void confirmDlg?.onConfirm(); }} />
      <StatementReconcileModal
        open={reconcileOpen}
        tree={accounts}
        initialAccountId={reconcileAcctId}
        title="Reconcile Investment Account from Statement"
        notify={notify}
        onClose={() => setReconcileOpen(false)}
        onReconciled={onRefresh}
      />
    </div>
  );
};
