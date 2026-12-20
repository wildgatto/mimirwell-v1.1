import { CpaClosingBinderPanel } from '../V23BacklogPanels';
import React, { useEffect, useState } from 'react';
import {
  Account,
  AccountTreeNode,
  AiCategorySuggestion,
  AlertRule,
  api,
  CoverageGapWarning,
  CsvColumnMapping,
  CsvPreview,
  CustomCategory,
  EstateDocument,
  fmtUsd,
  FxRateRow,
  InsurancePolicy,
  LedgerAccountCandidate,
  LedgerAuditEntry,
  OfxAccountMetadata,
  SimpleFinMapping,
  SmartRule,
  StatementImportPreview,
} from '../../api';
import { AiSettingsPanel } from '../AiSettingsPanel';
import { ConfirmDialog, ConfirmDialogState } from '../ConfirmDialog';
import { SearchableAccountCombobox } from '../SearchableAccountCombobox';
import { StatementImportModal } from '../StatementImportModal';
import { StatementReconcileModal } from '../StatementReconcileModal';
import { BeneficiaryEstatePanel } from '../BeneficiaryEstatePanel';
import { EstateTrustPanel } from '../EstateTrustPanel';
import { HsaVaultPanel } from '../HsaVaultPanel';
import { autoMatchTargetAccount } from '../../utils/accountMatch';
import { Hub } from './CommandCenterHub';

export function VaultHub({
  tree,
  standardCategories,
  estateDocs,
  customCategories,
  setCustomCategories,
  sfMappings,
  setSfMappings,
  policies,
  setPolicies,
  coverageGaps,
  setCoverageGaps,
  alertRules,
  fxRates,
  setFxRates,
  reportYear,
  setReportYear,
  setVaultLocked,
  setHub,
  notify,
  onRefresh,
}: {
  tree: AccountTreeNode[];
  standardCategories: [string, string][];
  estateDocs: EstateDocument[];
  customCategories: CustomCategory[];
  setCustomCategories: (c: CustomCategory[]) => void;
  sfMappings: SimpleFinMapping[];
  setSfMappings: (m: SimpleFinMapping[]) => void;
  policies: InsurancePolicy[];
  setPolicies: (p: InsurancePolicy[]) => void;
  coverageGaps: CoverageGapWarning[];
  setCoverageGaps: (g: CoverageGapWarning[]) => void;
  alertRules: AlertRule[];
  fxRates: FxRateRow[];
  setFxRates: (r: FxRateRow[]) => void;
  reportYear: number;
  setReportYear: (y: number) => void;
  setVaultLocked: (v: boolean) => void;
  setHub: (h: Hub) => void;
  notify: (msg: string) => void;
  onRefresh: () => Promise<void>;
}) {
  const [vaultSection, setVaultSection] = useState<'all' | 'imports' | 'backups' | 'estate' | 'system'>('all');
  const [stmtReconcileOpen, setStmtReconcileOpen] = useState(false);
  const [confirmDlg, setConfirmDlg] = useState<ConfirmDialogState | null>(null);

  const [sfToken, setSfToken] = useState('');
  const [sfNewExtId, setSfNewExtId] = useState('');
  const [sfNewExtName, setSfNewExtName] = useState('');
  const [sfNewExtOrg, setSfNewExtOrg] = useState('');
  const [sfNewLocalId, setSfNewLocalId] = useState('');

  const [gncPath, setGncPath] = useState('');
  const [skipHidden, setSkipHidden] = useState(true);
  const [skipClosed, setSkipClosed] = useState(true);

  const [stmtPath, setStmtPath] = useState('');
  const [stmtTargetAcct, setStmtTargetAcct] = useState('');
  const [stmtOffsetAcct, setStmtOffsetAcct] = useState('');
  const [stmtMeta, setStmtMeta] = useState<OfxAccountMetadata | null>(null);
  const [stmtEndingBal, setStmtEndingBal] = useState('');
  const [stmtApplyBal, setStmtApplyBal] = useState(true);
  const [csvPreview, setCsvPreview] = useState<CsvPreview | null>(null);
  const [csvSplitCols, setCsvSplitCols] = useState(false);
  const [csvMap, setCsvMap] = useState<CsvColumnMapping>({
    date_col: 0,
    desc_col: 1,
    amount_col: 2,
    debit_col: null,
    credit_col: null,
    memo_col: null,
    negate_amount: false,
    has_header: true,
  });
  const [stmtDatePreset, setStmtDatePreset] = useState<'all' | '3m' | '6m' | '9m' | 'custom'>('all');
  const [stmtDateFrom, setStmtDateFrom] = useState('');
  const [stmtDateTo, setStmtDateTo] = useState('');
  const [stmtImportPreview, setStmtImportPreview] = useState<StatementImportPreview | null>(null);
  const [stmtImportActions, setStmtImportActions] = useState<Record<number, 'import' | 'match' | 'skip'>>({});
  const [stmtManualMatches, setStmtManualMatches] = useState<Record<number, string>>({});
  const [stmtMatchCandidates, setStmtMatchCandidates] = useState<LedgerAccountCandidate[]>([]);
  const [stmtAiSuggestions, setStmtAiSuggestions] = useState<Record<number, AiCategorySuggestion>>({});
  const [stmtRowOverrides, setStmtRowOverrides] = useState<
    Record<number, { offsetAccountId: string; createName: string; createType: string }>
  >({});
  const [stmtImportBusy, setStmtImportBusy] = useState(false);
  const [stmtImportNote, setStmtImportNote] = useState<string | null>(null);

  const [estateForm, setEstateForm] = useState<EstateDocument>({
    id: '',
    title: '',
    category: 'Will / Trust',
    location: '',
    notes: '',
    verified: false,
  });

  const [encBackupPass, setEncBackupPass] = useState('');
  const [encRestorePass, setEncRestorePass] = useState('');
  const [backupBusy, setBackupBusy] = useState<null | 'backup' | 'restore' | 'enc_export' | 'enc_restore'>(null);
  const [syncDir, setSyncDir] = useState('');
  const [syncDevice, setSyncDevice] = useState('Desktop');
  const [syncPass, setSyncPass] = useState('');
  const [syncManifest, setSyncManifest] = useState<{
    device_name: string;
    exported_at: string;
    schema_version: number;
    tx_count: number;
    account_count: number;
    net_worth: string;
    snapshot_file: string;
  } | null>(null);
  const [newVaultPass, setNewVaultPass] = useState('');
  const [alertType, setAlertType] = useState('low_checking');
  const [alertThresh, setAlertThresh] = useState('2500');
  const [alertLabel, setAlertLabel] = useState('');

  const [fxCurr, setFxCurr] = useState('EUR');
  const [fxRateInput, setFxRateInput] = useState('1.08');
  const [fxHistory, setFxHistory] = useState<[string, string, number][]>([]);

  const [newCatName, setNewCatName] = useState('');
  const [newCatKind, setNewCatKind] = useState<'Asset' | 'Liability'>('Asset');

  const [imbalanceCount, setImbalanceCount] = useState<number | null>(null);
  const [auditEntries, setAuditEntries] = useState<LedgerAuditEntry[]>([]);
  const [auditSearch, setAuditSearch] = useState('');
  const [auditAction, setAuditAction] = useState('all');

  const loadAuditAndHealth = async () => {
    api.getLedgerImbalanceCount().then(setImbalanceCount).catch(() => {});
    api.listLedgerAuditLog(auditSearch || null, auditAction, 100).then(setAuditEntries).catch(() => {});
  };

  useEffect(() => {
    void loadAuditAndHealth();
  }, [auditSearch, auditAction]);

  const [polForm, setPolForm] = useState<InsurancePolicy>({
    id: '',
    policy_type: 'Homeowners',
    provider: '',
    policy_number: '',
    insured_person: 'Joint',
    coverage_amount: '500000',
    deductible: '2500',
    annual_premium: '2400',
    renewal_date: '2027-06-01',
    notes: '',
  });

  useEffect(() => {
    api.listFxRateHistory(null).then(setFxHistory).catch(() => {});
  }, [fxRates]);

  const applyStmtDatePreset = (preset: 'all' | '3m' | '6m' | '9m' | 'custom') => {
    setStmtDatePreset(preset);
    const today = new Date().toISOString().slice(0, 10);
    const ago = (m: number) => {
      const d = new Date();
      d.setMonth(d.getMonth() - m);
      return d.toISOString().slice(0, 10);
    };
    if (preset === 'all') {
      setStmtDateFrom('');
      setStmtDateTo('');
    } else if (preset === '3m') {
      setStmtDateFrom(ago(3));
      setStmtDateTo(today);
    } else if (preset === '6m') {
      setStmtDateFrom(ago(6));
      setStmtDateTo(today);
    } else if (preset === '9m') {
      setStmtDateFrom(ago(9));
      setStmtDateTo(today);
    }
  };

  const [showRulesDrawer, setShowRulesDrawer] = useState(false);
  const [smartRules, setSmartRules] = useState<SmartRule[]>([]);
  const [ruleFilter, setRuleFilter] = useState('');
  const [editRuleId, setEditRuleId] = useState<string | null>(null);
  const [rulePattern, setRulePattern] = useState('');
  const [rulePayee, setRulePayee] = useState('');
  const [ruleTargetAcct, setRuleTargetAcct] = useState('');
  const [rulePriority, setRulePriority] = useState('100');

  const loadRules = async () => {
    try {
      const list = await api.listSmartRules();
      setSmartRules(list);
    } catch (e) {
      notify(`Failed to load rules: ${e}`);
    }
  };

  const loadCsvPreview = async (path: string): Promise<CsvPreview | null> => {
    if (!path.toLowerCase().endsWith('.csv')) {
      setCsvPreview(null);
      return null;
    }
    try {
      const prev = await api.previewCsv(path);
      setCsvPreview(prev);
      if (prev.suggested_mapping) {
        const sm = prev.suggested_mapping;
        setCsvSplitCols(sm.amount_col === null && sm.debit_col !== null && sm.credit_col !== null);
        setCsvMap(sm);
        if (prev.detected_preset) {
          notify(`Detected CSV preset: ${prev.detected_preset}`);
        }
        return prev;
      }
      const lower = prev.headers.map((h) => h.toLowerCase());
      const findIdx = (keys: string[], fallback: number) => {
        const i = lower.findIndex((h) => keys.some((k) => h.includes(k)));
        return i >= 0 ? i : fallback;
      };
      const debitIdx = lower.findIndex((h) => h.includes('debit') || h.includes('withdraw'));
      const creditIdx = lower.findIndex((h) => h.includes('credit') || h.includes('deposit'));
      const amtIdx = lower.findIndex((h) => h.includes('amount'));
      const memoIdx = lower.findIndex((h) => h.includes('memo') || h.includes('note') || h.includes('category'));
      const useSplit = amtIdx < 0 && debitIdx >= 0 && creditIdx >= 0;
      setCsvSplitCols(useSplit);
      setCsvMap({
        date_col: findIdx(['date', 'posted'], 0),
        desc_col: findIdx(['desc', 'payee', 'merchant', 'name'], Math.min(1, Math.max(0, prev.headers.length - 1))),
        amount_col: useSplit ? null : amtIdx >= 0 ? amtIdx : Math.min(2, Math.max(0, prev.headers.length - 1)),
        debit_col: useSplit ? debitIdx : null,
        credit_col: useSplit ? creditIdx : null,
        memo_col: memoIdx >= 0 ? memoIdx : null,
        negate_amount: false,
        has_header: true,
      });
      return prev;
    } catch (e) {
      notify(`CSV preview failed: ${e}`);
      setCsvPreview(null);
      return null;
    }
  };

  const flatAccts = tree.map((n) => ({
    id: n.account.id,
    name: n.full_path,
    type: String(n.account.account_type || 'Account'),
  }));
  const activeTarget =
    stmtTargetAcct ||
    tree.find((n) => !n.has_children && !n.account.closed && (n.account.account_type === 'Asset' || n.account.account_type === 'Liability') && /check|bank|card/i.test(n.full_path))?.account.id ||
    tree.find((n) => !n.has_children && !n.account.closed && (n.account.account_type === 'Asset' || n.account.account_type === 'Liability'))?.account.id ||
    flatAccts[0]?.id ||
    '';
  const activeOffset =
    stmtOffsetAcct ||
    flatAccts.find((a) => a.type === 'Expense' && /uncat|misc/i.test(a.name))?.id ||
    flatAccts.find((a) => a.type === 'Expense')?.id ||
    flatAccts[flatAccts.length - 1]?.id ||
    '';

  return (
    <>
      <div style={{ marginBottom: 14 }}>
        <h1 style={{ margin: 0, fontSize: 22, color: 'var(--text-strong)' }}>Vault, Connectivity &amp; Estate Hub</h1>
        <div style={{ fontSize: 12.5, color: 'var(--muted)' }}>
          Local-First Bank Sync · Statement &amp; GnuCash Import · Encrypted Backups · FX, AI &amp; Estate Binder
        </div>
      </div>

      <div className="subtabs" role="tablist" aria-label="Vault sections">
        {([
          ['all', 'All Sections'],
          ['imports', 'Bank Sync & Imports'],
          ['backups', 'Backups, Encrypted .mwbak & Tax'],
          ['estate', 'Estate, ICE & Insurance'],
          ['system', 'System, AI, Alerts, FX & Categories'],
        ] as const).map(([key, label]) => (
          <button
            key={key}
            role="tab"
            aria-selected={vaultSection === key}
            className={`subtab ${vaultSection === key ? 'active' : ''}`}
            onClick={() => setVaultSection(key)}
          >
            {label}
          </button>
        ))}
      </div>

      <div className={vaultSection === 'all' ? 'grid-eq' : ''}>
        {(vaultSection === 'all' || vaultSection === 'imports') && (
          <div className="card">
            <h2>SimpleFIN Bridge (Local-First Bank Sync)</h2>
            <p style={{ fontSize: 12, color: 'var(--muted)', marginTop: 0 }}>
              Paste a one-time Setup Token from <code>bridge.simplefin.org</code> to sync banks directly to local SQLite.
            </p>
            <div className="row" style={{ marginBottom: 10 }}>
              <input placeholder="Base64 SimpleFIN Setup Token" value={sfToken} onChange={(e) => setSfToken(e.target.value)} style={{ flex: 1 }} />
              <button
                className="btn btn-primary"
                onClick={async () => {
                  if (!sfToken.trim()) return;
                  try {
                    notify(await api.claimSimpleFin(sfToken));
                    setSfToken('');
                  } catch (e) {
                    notify(`${e}`);
                  }
                }}
              >
                Claim Token
              </button>
            </div>
            <button
              className="btn"
              onClick={async () => {
                try {
                  const r = await api.syncSimpleFinNow(30);
                  notify(r.message);
                  await onRefresh();
                } catch (e) {
                  notify(`${e}`);
                }
              }}
            >
              Sync Last 30 Days Now
            </button>

            <hr style={{ borderColor: 'var(--border)', margin: '18px 0' }} />
            <h2>GnuCash Book Importer</h2>
            <div className="row" style={{ marginBottom: 10 }}>
              <input placeholder="/path/to/finances.gnucash" value={gncPath} onChange={(e) => setGncPath(e.target.value)} style={{ flex: 1 }} />
              <button
                className="btn"
                onClick={async () => {
                  const p = await api.pickFile('Select GnuCash File');
                  if (p) setGncPath(p);
                }}
              >
                Browse...
              </button>
            </div>
            <div className="row" style={{ marginBottom: 10 }}>
              <label style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
                <input type="checkbox" checked={skipHidden} onChange={(e) => setSkipHidden(e.target.checked)} /> Skip hidden
              </label>
              <label style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
                <input type="checkbox" checked={skipClosed} onChange={(e) => setSkipClosed(e.target.checked)} /> Skip closed
              </label>
            </div>
            <button
              className="btn btn-primary"
              onClick={async () => {
                if (!gncPath.trim()) return;
                try {
                  const r = await api.importGnuCash(gncPath, skipHidden, skipClosed);
                  notify(r.message);
                  await onRefresh();
                } catch (e) {
                  notify(`${e}`);
                }
              }}
            >
              Import GnuCash
            </button>

            <hr style={{ borderColor: 'var(--border)', margin: '18px 0' }} />
            <h2>Guided Statement &amp; Book Import Wizard</h2>
            <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
              <div className="surface-tint" style={{ padding: 10 }}>
                <div style={{ fontWeight: 600, marginBottom: 4 }}>Accounts ({flatAccts.length} in book)</div>
                <div style={{ fontSize: 12, color: 'var(--muted)', marginBottom: 8 }}>
                  {flatAccts.length === 0
                    ? 'Your book is empty. Import GnuCash above or create starter accounts below.'
                    : 'Accounts ready for statement matching and CSV/QFX import.'}
                </div>
                <div className="row">
                  <button
                    className="btn"
                    onClick={async () => {
                      notify(await api.createStarterAccounts());
                      await onRefresh();
                    }}
                  >
                    Create Starter Accounts
                  </button>
                  <button className="btn" onClick={() => setHub('cash')}>Open Cash &amp; Flow Register</button>
                </div>
              </div>

              <div className="surface-tint" style={{ padding: 10 }}>
                <div style={{ fontWeight: 600, marginBottom: 4 }}>Select Statement (.QFX / .OFX / .QIF / .CSV / .PDF)</div>
                <div className="row" style={{ marginBottom: 10 }}>
                  <input placeholder="/path/to/statement.qfx" value={stmtPath} onChange={(e) => setStmtPath(e.target.value)} style={{ flex: 1 }} />
                  <button
                    className="btn"
                    onClick={async () => {
                      const p = await api.pickFile('Select QFX, OFX, QIF, CSV, or PDF Statement');
                      if (p) {
                        setStmtPath(p);
                        const prev = await loadCsvPreview(p);
                        try {
                          const m = await api.inspectStatementMetadata(p);
                          setStmtMeta(m);
                          if (m.ledger_balance) setStmtEndingBal(m.ledger_balance);
                          const matchedId = autoMatchTargetAccount(m, p, tree, prev);
                          if (matchedId) {
                            setStmtTargetAcct(matchedId);
                            const matchedNode = tree.find((n) => n.account.id === matchedId);
                            if (matchedNode) notify(`Auto-matched Target Account: ${matchedNode.full_path}`);
                          } else {
                            setStmtTargetAcct('');
                          }
                        } catch {
                          setStmtMeta(null);
                          const matchedId = autoMatchTargetAccount(null, p, tree, prev);
                          setStmtTargetAcct(matchedId ?? '');
                        }
                      }
                    }}
                  >
                    Browse...
                  </button>
                  {stmtPath.toLowerCase().endsWith('.csv') && (
                    <button className="btn" onClick={() => void loadCsvPreview(stmtPath)}>Preview CSV</button>
                  )}
                </div>

                {stmtPath.toLowerCase().endsWith('.csv') && csvPreview && (
                  <div style={{ padding: 10, marginBottom: 10, borderRadius: 6, border: '1px solid var(--sky)', background: 'var(--sky-soft)' }}>
                    <div className="row" style={{ justifyContent: 'space-between', marginBottom: 8, flexWrap: 'wrap', gap: 6 }}>
                      <div className="row" style={{ gap: 6, alignItems: 'center' }}>
                        <strong style={{ fontSize: 12 }}>CSV Column Mapping ({csvPreview.headers.length} columns)</strong>
                        {csvPreview.detected_preset && (
                          <span className="badge" style={{ background: 'var(--emerald-soft)', color: 'var(--emerald)' }}>
                            Preset: {csvPreview.detected_preset}
                          </span>
                        )}
                      </div>
                      <div className="row" style={{ fontSize: 12, gap: 8, flexWrap: 'wrap' }}>
                        <button
                          type="button"
                          className="btn btn-sm"
                          title="Install predefined Smart Rules for Fidelity, Schwab, Vanguard, and common banks"
                          onClick={async () => {
                            try {
                              const n = await api.installPredefinedFirmRules();
                              await loadRules();
                              await onRefresh();
                              setShowRulesDrawer(true);
                              notify(n > 0 ? `Installed ${n} predefined firm/bank Smart Rule(s).` : 'All predefined firm/bank rules are already installed.');
                            } catch (e) {
                              notify(`${e}`);
                            }
                          }}
                        >
                          + Firm/Bank Rules
                        </button>
                        {csvPreview.csv_kind !== 'positions' && (
                          <button
                            type="button"
                            className="btn btn-sm"
                            title="Generate Smart Rules from this CSV using AI (or offline heuristic)"
                            onClick={async () => {
                              try {
                                const n = await api.generateAiRulesFromCsv(stmtPath, csvMap.desc_col);
                                await loadRules();
                                await onRefresh();
                                setShowRulesDrawer(true);
                                notify(n > 0 ? `Generated ${n} Smart Rule(s) from CSV.` : 'No new Smart Rules needed for this CSV.');
                              } catch (e) {
                                notify(`${e}`);
                              }
                            }}
                          >
                            AI Rules from CSV
                          </button>
                        )}
                        <button
                          type="button"
                          className={`btn btn-sm ${showRulesDrawer ? 'btn-primary' : ''}`}
                          onClick={async () => {
                            const next = !showRulesDrawer;
                            setShowRulesDrawer(next);
                            if (next) await loadRules();
                          }}
                        >
                          {showRulesDrawer ? 'Hide Rules' : `Manage Rules (${smartRules.length || 'View/Edit'})`}
                        </button>
                        {csvPreview.csv_kind === 'positions' && (
                          <button
                            type="button"
                            className="btn btn-sm btn-primary"
                            onClick={async () => {
                              if (!stmtTargetAcct) {
                                notify('Select a Target Investment Account below first.');
                                return;
                              }
                              try {
                                const res = await api.importPositionsCsv(stmtPath, stmtTargetAcct);
                                await onRefresh();
                                notify(`Positions imported: ${res.imported_count} added, ${res.updated_count} updated, ${res.skipped_count} skipped.`);
                              } catch (e) {
                                notify(`${e}`);
                              }
                            }}
                          >
                            Import Positions CSV
                          </button>
                        )}
                        <label style={{ flexDirection: 'row', alignItems: 'center', gap: 4 }}>
                          <input type="checkbox" checked={csvMap.has_header} onChange={(e) => setCsvMap({ ...csvMap, has_header: e.target.checked })} /> Header Row
                        </label>
                        <label style={{ flexDirection: 'row', alignItems: 'center', gap: 4 }}>
                          <input type="checkbox" checked={csvMap.negate_amount} onChange={(e) => setCsvMap({ ...csvMap, negate_amount: e.target.checked })} /> Flip Sign
                        </label>
                        <label style={{ flexDirection: 'row', alignItems: 'center', gap: 4 }}>
                          <input
                            type="checkbox"
                            checked={csvSplitCols}
                            onChange={(e) => {
                              const on = e.target.checked;
                              setCsvSplitCols(on);
                              setCsvMap({
                                ...csvMap,
                                amount_col: on ? null : 2,
                                debit_col: on ? 2 : null,
                                credit_col: on ? Math.min(3, csvPreview.headers.length - 1) : null,
                              });
                            }}
                          />{' '}
                          Split Debit/Credit
                        </label>
                      </div>
                    </div>
                    <div className="form-grid" style={{ gridTemplateColumns: 'repeat(auto-fit, minmax(135px, 1fr))' }}>
                      <label>
                        Date Col
                        <select value={csvMap.date_col} onChange={(e) => setCsvMap({ ...csvMap, date_col: Number(e.target.value) })}>
                          {csvPreview.headers.map((h, i) => <option key={i} value={i}>{i}: {h}</option>)}
                        </select>
                      </label>
                      <label>
                        Description Col
                        <select value={csvMap.desc_col} onChange={(e) => setCsvMap({ ...csvMap, desc_col: Number(e.target.value) })}>
                          {csvPreview.headers.map((h, i) => <option key={i} value={i}>{i}: {h}</option>)}
                        </select>
                      </label>
                      {!csvSplitCols ? (
                        <label>
                          Amount Col
                          <select value={csvMap.amount_col ?? 0} onChange={(e) => setCsvMap({ ...csvMap, amount_col: Number(e.target.value) })}>
                            {csvPreview.headers.map((h, i) => <option key={i} value={i}>{i}: {h}</option>)}
                          </select>
                        </label>
                      ) : (
                        <>
                          <label>
                            Debit Col
                            <select value={csvMap.debit_col ?? 0} onChange={(e) => setCsvMap({ ...csvMap, debit_col: Number(e.target.value) })}>
                              {csvPreview.headers.map((h, i) => <option key={i} value={i}>{i}: {h}</option>)}
                            </select>
                          </label>
                          <label>
                            Credit Col
                            <select value={csvMap.credit_col ?? 0} onChange={(e) => setCsvMap({ ...csvMap, credit_col: Number(e.target.value) })}>
                              {csvPreview.headers.map((h, i) => <option key={i} value={i}>{i}: {h}</option>)}
                            </select>
                          </label>
                        </>
                      )}
                      <label>
                        Memo (Optional)
                        <select value={csvMap.memo_col ?? -1} onChange={(e) => { const v = Number(e.target.value); setCsvMap({ ...csvMap, memo_col: v < 0 ? null : v }); }}>
                          <option value={-1}>(None)</option>
                          {csvPreview.headers.map((h, i) => <option key={i} value={i}>{i}: {h}</option>)}
                        </select>
                      </label>
                    </div>

                    {showRulesDrawer && (
                      <div className="surface-tint" style={{ marginTop: 10, padding: 10, borderRadius: 6 }}>
                        <div className="row" style={{ justifyContent: 'space-between', marginBottom: 8, flexWrap: 'wrap', gap: 6 }}>
                          <strong style={{ fontSize: 12 }}>Smart Categorization Rules ({smartRules.length})</strong>
                          <input
                            placeholder="Filter rules by pattern, payee, or account..."
                            value={ruleFilter}
                            onChange={(e) => setRuleFilter(e.target.value)}
                            style={{ width: 240 }}
                          />
                        </div>
                        <div className="form-grid" style={{ gridTemplateColumns: '1.2fr 1.2fr 1.6fr 75px auto', alignItems: 'end', marginBottom: 10 }}>
                          <label>
                            Match Pattern *
                            <input
                              placeholder="e.g. DIVIDEND RECEIVED"
                              value={rulePattern}
                              onChange={(e) => setRulePattern(e.target.value)}
                            />
                          </label>
                          <label>
                            Normalized Payee
                            <input
                              placeholder="e.g. Dividend Income"
                              value={rulePayee}
                              onChange={(e) => setRulePayee(e.target.value)}
                            />
                          </label>
                          <label>
                            Target Account / Category *
                            <SearchableAccountCombobox
                              nodes={tree}
                              value={ruleTargetAcct}
                              onChange={setRuleTargetAcct}
                              placeholder="Select account..."
                            />
                          </label>
                          <label>
                            Priority
                            <input
                              type="number"
                              value={rulePriority}
                              onChange={(e) => setRulePriority(e.target.value)}
                            />
                          </label>
                          <div style={{ display: 'flex', gap: 4 }}>
                            <button
                              type="button"
                              className="btn btn-sm btn-primary"
                              onClick={async () => {
                                if (!rulePattern.trim() || !ruleTargetAcct) {
                                  notify('Match Pattern and Target Account are required.');
                                  return;
                                }
                                try {
                                  await api.upsertSmartRule(
                                    editRuleId,
                                    rulePattern.trim(),
                                    rulePayee.trim() || rulePattern.trim(),
                                    ruleTargetAcct,
                                    parseInt(rulePriority || '100', 10)
                                  );
                                  setEditRuleId(null);
                                  setRulePattern('');
                                  setRulePayee('');
                                  setRulePriority('100');
                                  await loadRules();
                                  await onRefresh();
                                  notify(editRuleId ? 'Updated Smart Rule.' : 'Added Smart Rule.');
                                } catch (e) {
                                  notify(`${e}`);
                                }
                              }}
                            >
                              {editRuleId ? 'Save' : '+ Add'}
                            </button>
                            {editRuleId && (
                              <button
                                type="button"
                                className="btn btn-sm"
                                onClick={() => {
                                  setEditRuleId(null);
                                  setRulePattern('');
                                  setRulePayee('');
                                  setRulePriority('100');
                                }}
                              >
                                Cancel
                              </button>
                            )}
                          </div>
                        </div>
                        <div style={{ maxHeight: 220, overflowY: 'auto' }}>
                          <table>
                            <thead>
                              <tr>
                                <th>Pattern</th>
                                <th>Payee</th>
                                <th>Target Account</th>
                                <th className="right">Priority</th>
                                <th className="right">Actions</th>
                              </tr>
                            </thead>
                            <tbody>
                              {smartRules
                                .filter((r) => {
                                  const q = ruleFilter.trim().toLowerCase();
                                  if (!q) return true;
                                  return (
                                    r.pattern.toLowerCase().includes(q) ||
                                    r.normalized_payee.toLowerCase().includes(q) ||
                                    r.target_account_name.toLowerCase().includes(q)
                                  );
                                })
                                .map((r) => (
                                  <tr key={r.id}>
                                    <td><code>{r.pattern}</code></td>
                                    <td>{r.normalized_payee || '—'}</td>
                                    <td>{r.target_account_name}</td>
                                    <td className="right tabular">{r.priority}</td>
                                    <td className="right" style={{ whiteSpace: 'nowrap' }}>
                                      <button
                                        type="button"
                                        className="btn btn-sm"
                                        onClick={() => {
                                          setEditRuleId(r.id);
                                          setRulePattern(r.pattern);
                                          setRulePayee(r.normalized_payee);
                                          setRuleTargetAcct(r.target_account_id);
                                          setRulePriority(String(r.priority));
                                        }}
                                      >
                                        Edit
                                      </button>{' '}
                                      <button
                                        type="button"
                                        className="btn btn-sm btn-danger"
                                        onClick={async () => {
                                          await api.deleteSmartRule(r.id);
                                          await loadRules();
                                          await onRefresh();
                                          notify(`Deleted rule "${r.pattern}".`);
                                        }}
                                      >
                                        Del
                                      </button>
                                    </td>
                                  </tr>
                                ))}
                            </tbody>
                          </table>
                        </div>
                      </div>
                    )}
                  </div>
                )}

                {stmtMeta && (
                  <div style={{ padding: 10, marginBottom: 10, borderRadius: 6, border: '1px solid var(--sky)', background: 'var(--sky-soft)' }}>
                    <div className="row" style={{ justifyContent: 'space-between' }}>
                      <div style={{ fontSize: 12 }}>
                        <b>Detected Account:</b> {stmtMeta.suggested_name} ({stmtMeta.account_type} / {stmtMeta.asset_category})
                        {stmtMeta.ledger_balance ? ` · Balance: ${fmtUsd(stmtMeta.ledger_balance)}` : ''}
                      </div>
                      <button
                        className="btn btn-primary"
                        onClick={async () => {
                          const newId = `stmt_${Date.now()}`;
                          await api.upsertAccount({
                            id: newId,
                            parent_id: null,
                            name: stmtMeta.suggested_name,
                            account_type: stmtMeta.account_type as Account['account_type'],
                            tax_bucket: stmtMeta.asset_category === 'Investments' ? 'Taxable' : 'Exempt',
                            currency: stmtMeta.currency || 'USD',
                            owner: 'Joint',
                            is_liquid: true,
                            asset_category: stmtMeta.asset_category || 'Cash',
                            linked_asset_id: null,
                            hidden: false,
                            closed: false,
                            beneficiary: '',
                          });
                          setStmtTargetAcct(newId);
                          await onRefresh();
                          notify(`Created account "${stmtMeta.suggested_name}".`);
                        }}
                      >
                        + Create Account from Statement
                      </button>
                    </div>
                    <div className="row" style={{ marginTop: 8 }}>
                      <label style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
                        <input type="checkbox" checked={stmtApplyBal} onChange={(e) => setStmtApplyBal(e.target.checked)} />
                        Set final balance after import:
                      </label>
                      <input placeholder="Ending Balance" value={stmtEndingBal} onChange={(e) => setStmtEndingBal(e.target.value)} style={{ width: 170 }} />
                      <button
                        className="btn"
                        disabled={!activeTarget || !stmtEndingBal.trim()}
                        onClick={async () => {
                          await api.setAccountEndingBalance(activeTarget, stmtEndingBal.trim(), stmtMeta.balance_as_of ?? null, Boolean(stmtMeta.ledger_balance));
                          await onRefresh();
                          notify('Account ending balance aligned via Opening Balances.');
                        }}
                      >
                        Apply Balance Now
                      </button>
                    </div>
                  </div>
                )}

                <div className="grid-eq" style={{ marginBottom: 10 }}>
                  <label>
                    Target Account (Bank / Card)
                    <SearchableAccountCombobox nodes={tree} value={activeTarget} onChange={setStmtTargetAcct} ariaLabel="Target import account" />
                  </label>
                  <label>
                    Default Offset / Category
                    <SearchableAccountCombobox nodes={tree} value={activeOffset} onChange={setStmtOffsetAcct} ariaLabel="Default offset import account" />
                  </label>
                </div>

                <div className="row" style={{ marginBottom: 10 }}>
                  <span style={{ fontSize: 12, color: 'var(--muted)' }}>Import Date Filter:</span>
                  {(['all', '3m', '6m', '9m', 'custom'] as const).map((p) => (
                    <button key={p} className={`btn ${stmtDatePreset === p ? 'btn-primary' : ''}`} onClick={() => applyStmtDatePreset(p)}>
                      {p === 'all' ? 'All Dates' : p.toUpperCase()}
                    </button>
                  ))}
                  <input type="date" value={stmtDateFrom} onChange={(e) => { setStmtDatePreset('custom'); setStmtDateFrom(e.target.value); }} />
                  <input type="date" value={stmtDateTo} onChange={(e) => { setStmtDatePreset('custom'); setStmtDateTo(e.target.value); }} />
                </div>

                <button
                  className="btn btn-primary"
                  disabled={flatAccts.length === 0 || stmtImportBusy}
                  onClick={async () => {
                    if (!stmtPath.trim() || !activeTarget || !activeOffset) {
                      notify('Select a statement file and accounts first.');
                      return;
                    }
                    setStmtImportBusy(true);
                    try {
                      const isCsv = stmtPath.toLowerCase().endsWith('.csv');
                      const preview = await api.previewStatementImport(stmtPath, activeTarget, isCsv ? csvMap : null, stmtDateFrom || null, stmtDateTo || null);
                      if (preview.total_rows === 0) {
                        notify(`No transactions found in ${preview.file_name}.`);
                      } else {
                        const initActions: Record<number, 'import' | 'match' | 'skip'> = {};
                        preview.candidates.forEach((c) => {
                          initActions[c.row_index] = c.default_action === 'match' || c.default_action === 'skip' ? c.default_action : 'import';
                        });
                        setStmtImportActions(initActions);
                        setStmtAiSuggestions({});
                        setStmtRowOverrides({});
                        setStmtImportNote(null);
                        setStmtImportPreview(preview);
                      }
                    } catch (e) {
                      notify(`${e}`);
                    } finally {
                      setStmtImportBusy(false);
                    }
                  }}
                >
                  {stmtImportBusy ? 'Scanning Statement...' : 'Review & Import Statement'}
                </button>
                <button
                  type="button"
                  className="btn"
                  onClick={() => setStmtReconcileOpen(true)}
                >
                  Reconcile from Statement
                </button>
              </div>
            </div>

            <hr style={{ borderColor: 'var(--border)', margin: '18px 0' }} />
            <h2>Book Management</h2>
            <div className="row">
              <button
                className="btn btn-danger"
                onClick={() =>
                  setConfirmDlg({
                    title: 'Clear All Book Data',
                    message: 'Delete ALL accounts, transactions, holdings, tax lots, and budgets? Currency FX seeds will be preserved.',
                    confirmLabel: 'Clear Entire Database',
                    danger: true,
                    onConfirm: async () => {
                      notify(await api.clearDatabase());
                      setConfirmDlg(null);
                      await onRefresh();
                    },
                  })
                }
              >
                Start Empty Book (Clear All Data)
              </button>
              <button
                className="btn"
                onClick={async () => {
                  notify(await api.loadDemoData());
                  await onRefresh();
                }}
              >
                Load Demo Book
              </button>
            </div>
          </div>
        )}

        {(vaultSection === 'all' || vaultSection === 'estate' || vaultSection === 'backups') && (
          <div className="card">
            {(vaultSection === 'all' || vaultSection === 'estate') && (
              <>
                <h2>Estate &amp; Insurance Checklist + ICE Binder</h2>
                <div className="row" style={{ marginBottom: 8 }}>
                  <input placeholder="Document title (e.g., Will, Life Insurance Policy)" value={estateForm.title} onChange={(e) => setEstateForm({ ...estateForm, title: e.target.value })} style={{ flex: '2 1 260px', minWidth: 0 }} />
                  <input placeholder="Category" value={estateForm.category} onChange={(e) => setEstateForm({ ...estateForm, category: e.target.value })} style={{ flex: '1 1 140px', width: undefined, maxWidth: 220, minWidth: 0 }} />
                </div>
                <div className="row" style={{ marginBottom: 10 }}>
                  <input placeholder="Location (e.g., Safe deposit box)" value={estateForm.location} onChange={(e) => setEstateForm({ ...estateForm, location: e.target.value })} style={{ flex: '2 1 260px', minWidth: 0 }} />
                  <label style={{ flexDirection: 'row', alignItems: 'center', gap: 4 }}>
                    <input type="checkbox" checked={estateForm.verified} onChange={(e) => setEstateForm({ ...estateForm, verified: e.target.checked })} /> Verified
                  </label>
                  <button
                    className="btn btn-primary"
                    onClick={async () => {
                      if (!estateForm.title.trim()) {
                        notify('Document title required.');
                        return;
                      }
                      await api.upsertEstateDoc(estateForm.id || null, estateForm.title, estateForm.category, estateForm.location, estateForm.notes, estateForm.verified);
                      setEstateForm({ id: '', title: '', category: 'Will / Trust', location: '', notes: '', verified: false });
                      notify('Estate document saved.');
                      await onRefresh();
                    }}
                  >
                    {estateForm.id ? 'Update' : '+ Doc'}
                  </button>
                </div>
                <table>
                  <thead>
                    <tr><th>Document / Policy</th><th>Category</th><th>Status</th><th className="num">Actions</th></tr>
                  </thead>
                  <tbody>
                    {estateDocs.map((d) => (
                      <tr key={d.id}>
                        <td><b>{d.title}</b><div style={{ fontSize: 11, color: 'var(--muted)' }}>{d.location}</div></td>
                        <td>{d.category}</td>
                        <td>
                          <button
                            className={`badge ${d.verified ? 'badge-strong' : 'badge-watch'}`}
                            style={{ border: 0, cursor: 'pointer' }}
                            onClick={async () => {
                              await api.upsertEstateDoc(d.id, d.title, d.category, d.location, d.notes, !d.verified);
                              await onRefresh();
                            }}
                          >
                            {d.verified ? 'Verified' : 'Review'}
                          </button>
                        </td>
                        <td className="num" style={{ whiteSpace: 'nowrap' }}>
                          <button className="btn" onClick={() => setEstateForm(d)}>Edit</button>{' '}
                          <button
                            className="btn btn-danger"
                            onClick={() =>
                              setConfirmDlg({
                                title: 'Delete Estate Document',
                                message: `Delete "${d.title}"?`,
                                confirmLabel: 'Delete',
                                danger: true,
                                onConfirm: async () => {
                                  await api.deleteEstateDoc(d.id);
                                  setConfirmDlg(null);
                                  await onRefresh();
                                },
                              })
                            }
                          >
                            Del
                          </button>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
                <div className="row" style={{ marginTop: 14 }}>
                  <button className="btn btn-primary" onClick={async () => { const p = await api.saveFile('Export Advisor Snapshot', 'MimirWell_Advisor_Snapshot.html'); if (p) notify(await api.exportAdvisorHtmlSnapshot(p)); }}>Advisor Snapshot (.html)</button>
                  <button className="btn" onClick={async () => { const p = await api.saveFile('Export Bills (.ics)', 'MimirWell_Bills.ics'); if (p) notify(await api.exportBillsIcs(p)); }}>Export Bills (.ics)</button>
                  <button className="btn btn-primary" onClick={async () => { const p = await api.saveFile('Export ICE Binder', 'MimirWell_ICE_Binder.md'); if (p) notify(await api.exportIceBinder(p)); }}>Export ICE Binder (.md)</button>
                </div>
              </>
            )}

            {(vaultSection === 'all' || vaultSection === 'backups') && (
              <>
                {vaultSection === 'all' && <hr style={{ borderColor: 'var(--border)', margin: '18px 0' }} />}
                <h2>Backups, Snapshots &amp; Archival Export</h2>
                <div className="row" style={{ marginTop: 10, flexWrap: 'wrap', gap: 8 }}>
                  <button className="btn" onClick={async () => { const p = await api.saveFile('Export CSV', 'mimirwell_export.csv'); if (p) notify(await api.exportCsv(p)); }}>Export CSV</button>
                  <button className="btn" onClick={async () => { const p = await api.saveFile('Export Beancount Archive', 'mimirwell_ledger.beancount'); if (p) notify(await api.exportBeancount(p)); }}>Export Beancount (.beancount)</button>
                  <button className="btn" onClick={async () => { const p = await api.saveFile('Export Audit Log CSV', 'mimirwell_audit_log.csv'); if (p) notify(await api.exportLedgerAuditCsv(p)); }}>Export Audit Log (.csv)</button>
                  <button
                    className="btn"
                    disabled={backupBusy !== null}
                    onClick={async () => {
                      try {
                        const d = await api.pickFolder('Select Backup Folder');
                        if (!d) return;
                        setBackupBusy('backup');
                        const msg = await api.runBackup(d);
                        notify(msg);
                      } catch (err) {
                        notify(`Backup failed: ${err instanceof Error ? err.message : String(err)}`);
                      } finally {
                        setBackupBusy(null);
                      }
                    }}
                  >
                    {backupBusy === 'backup' ? 'Backing up...' : 'Backup Now'}
                  </button>
                  <button
                    className="btn"
                    disabled={backupBusy !== null}
                    onClick={async () => {
                      try {
                        const p = await api.pickFile('Restore SQLite Backup (.db)');
                        if (!p) return;
                        setConfirmDlg({
                          title: 'Restore SQLite Backup',
                          message: `Restore database from "${p}"? Current database will be replaced.`,
                          confirmLabel: 'Restore Database',
                          danger: true,
                          onConfirm: async () => {
                            setConfirmDlg(null);
                            setBackupBusy('restore');
                            try {
                              notify(await api.restoreBackup(p));
                              await onRefresh();
                            } catch (err) {
                              notify(`Restore failed: ${err instanceof Error ? err.message : String(err)}`);
                            } finally {
                              setBackupBusy(null);
                            }
                          },
                        });
                      } catch (err) {
                        notify(`Restore failed: ${err instanceof Error ? err.message : String(err)}`);
                      }
                    }}
                  >
                    {backupBusy === 'restore' ? 'Restoring...' : 'Restore Backup...'}
                  </button>
                  <button className="btn" onClick={async () => { notify(await api.recordDailyNetWorthSnapshot()); await onRefresh(); }}>Record Daily Snapshot</button>
                </div>

                <div className="surface-tint" style={{ marginTop: 12, padding: 12 }}>
                  <strong style={{ fontSize: 13 }}>Authenticated Encrypted Backup (.mwbak — DB + Receipts Archive)</strong>
                  <div className="muted" style={{ fontSize: 12 }}>Encryption passphrase (minimum 4 characters)</div>
                  <div className="row" style={{ marginTop: 8 }}>
                    <input type="password" placeholder="Enter encryption passphrase" value={encBackupPass} onChange={(e) => setEncBackupPass(e.target.value)} style={{ flex: 1, minWidth: 200 }} />
                    <button
                      className="btn btn-primary"
                      disabled={backupBusy !== null}
                      onClick={async () => {
                        if (encBackupPass.length < 4) {
                          notify('Enter an encryption passphrase (min 4 chars).');
                          return;
                        }
                        try {
                          const p = await api.saveFile('Export Encrypted Backup (.mwbak)', 'mimirwell_backup.mwbak');
                          if (!p) return;
                          setBackupBusy('enc_export');
                          notify(await api.exportEncryptedBackup(p, encBackupPass));
                          setEncBackupPass('');
                        } catch (err) {
                          notify(`Encrypted backup failed: ${err instanceof Error ? err.message : String(err)}`);
                        } finally {
                          setBackupBusy(null);
                        }
                      }}
                    >
                      {backupBusy === 'enc_export' ? 'Exporting...' : 'Export Encrypted (.mwbak)'}
                    </button>
                  </div>
                  <div className="row" style={{ marginTop: 8 }}>
                    <input type="password" placeholder="Restore decryption passphrase" value={encRestorePass} onChange={(e) => setEncRestorePass(e.target.value)} style={{ flex: 1, minWidth: 200 }} />
                    <button
                      className="btn btn-danger"
                      disabled={backupBusy !== null}
                      onClick={async () => {
                        if (encRestorePass.length < 4) {
                          notify('Enter the backup decryption passphrase.');
                          return;
                        }
                        try {
                          const p = await api.pickFile('Select Encrypted Backup (.mwbak)');
                          if (!p) return;
                          setConfirmDlg({
                            title: 'Decrypt & Restore .mwbak Archive',
                            message: `Decrypt and restore database and receipts from "${p}"? Current data will be replaced.`,
                            confirmLabel: 'Restore Archive',
                            danger: true,
                            onConfirm: async () => {
                              setConfirmDlg(null);
                              setBackupBusy('enc_restore');
                              try {
                                notify(await api.restoreEncryptedBackup(p, encRestorePass));
                                setEncRestorePass('');
                                await onRefresh();
                              } catch (err) {
                                notify(`Encrypted restore failed: ${err instanceof Error ? err.message : String(err)}`);
                              } finally {
                                setBackupBusy(null);
                              }
                            },
                          });
                        } catch (err) {
                          notify(`Encrypted restore failed: ${err instanceof Error ? err.message : String(err)}`);
                        }
                      }}
                    >
                      {backupBusy === 'enc_restore' ? 'Restoring...' : 'Restore Encrypted Backup'}
                    </button>
                  </div>
                </div>

                <div style={{ marginTop: 14, padding: 12, borderRadius: 8, background: 'var(--bg-elevated)', border: '1px solid var(--border)' }}>
                  <strong style={{ fontSize: 13 }}>Household Multi-Device Sync &amp; Mobile Companion Snapshot</strong>
                  <div style={{ fontSize: 12, color: 'var(--muted)', marginTop: 4, marginBottom: 8, whiteSpace: 'normal', overflowWrap: 'anywhere', lineHeight: 1.45 }}>
                    Sync an encrypted <code>.mwbak</code> snapshot via a shared folder (Google Drive / Syncthing / LAN) with automatic pre-sync safety backup, or export a read-only mobile HTML dashboard.
                  </div>
                  <div className="row" style={{ gap: 8, marginBottom: 8, flexWrap: 'wrap' }}>
                    <input
                      placeholder="Sync folder path (e.g. ~/GoogleDrive/mimirwell_sync)"
                      value={syncDir}
                      onChange={(e) => setSyncDir(e.target.value)}
                      style={{ flex: 2, minWidth: 220 }}
                    />
                    <button
                      className="btn"
                      onClick={async () => {
                        const d = await api.pickFolder('Select Sync Folder');
                        if (d) {
                          setSyncDir(d);
                          const m = await api.inspectSyncSnapshot(d).catch(() => null);
                          setSyncManifest(m);
                        }
                      }}
                    >
                      Browse...
                    </button>
                    <input
                      placeholder="Device name"
                      value={syncDevice}
                      onChange={(e) => setSyncDevice(e.target.value)}
                      style={{ width: 130 }}
                    />
                    <input
                      type="password"
                      placeholder="Sync passphrase"
                      value={syncPass}
                      onChange={(e) => setSyncPass(e.target.value)}
                      style={{ width: 150 }}
                    />
                  </div>
                  <div className="row" style={{ gap: 8, flexWrap: 'wrap' }}>
                    <button
                      className="btn btn-primary"
                      onClick={async () => {
                        if (!syncDir.trim() || syncPass.length < 4) {
                          notify('Enter a sync folder and a passphrase (min 4 chars).');
                          return;
                        }
                        const m = await api.pushSyncSnapshot(syncDir, syncPass, syncDevice);
                        setSyncManifest(m);
                        notify(`Pushed encrypted sync snapshot from ${m.device_name} (${m.tx_count} txs).`);
                      }}
                    >
                      Push Sync Snapshot
                    </button>
                    <button
                      className="btn"
                      onClick={async () => {
                        if (!syncDir.trim()) return;
                        const m = await api.inspectSyncSnapshot(syncDir);
                        setSyncManifest(m);
                        notify(m ? `Found snapshot from ${m.device_name} (${m.exported_at})` : 'No sync_manifest.json in that folder.');
                      }}
                    >
                      Check Remote
                    </button>
                    <button
                      className="btn btn-danger"
                      onClick={() => {
                        if (!syncDir.trim() || syncPass.length < 4) {
                          notify('Enter a sync folder and passphrase (min 4 chars).');
                          return;
                        }
                        setConfirmDlg({
                          title: 'Pull & Replace Local Ledger',
                          message: 'A local VACUUM INTO safety backup will be created automatically before restoring the remote encrypted snapshot. Continue?',
                          confirmLabel: 'Pull & Restore',
                          danger: true,
                          onConfirm: async () => {
                            const msg = await api.pullSyncSnapshot(syncDir, syncPass);
                            setConfirmDlg(null);
                            await onRefresh();
                            notify(msg);
                          },
                        });
                      }}
                    >
                      Pull &amp; Restore
                    </button>
                    <button
                      className="btn"
                      onClick={async () => {
                        const p = await api.saveFile('Export Mobile Companion HTML', 'MimirWell_Mobile.html');
                        if (p) notify(await api.exportMobileCompanionHtml(p));
                      }}
                    >
                      Export Mobile HTML Snapshot
                    </button>
                  </div>
                  {syncManifest && (
                    <div style={{ marginTop: 8, fontSize: 12, color: 'var(--muted)' }}>
                      Remote: <b>{syncManifest.device_name}</b> · {syncManifest.exported_at} · Schema v{syncManifest.schema_version} · {syncManifest.account_count} accounts · {syncManifest.tx_count} txs
                    </div>
                  )}
                </div>

                <hr style={{ borderColor: 'var(--border)', margin: '18px 0' }} />
                <h2>Tax, Form 8949 &amp; Financial Statements</h2>
                <div className="row" style={{ marginBottom: 10 }}>
                  <label style={{ flexDirection: 'row', alignItems: 'center', gap: 6 }}>
                    Tax Year:
                    <input type="number" value={reportYear} onChange={(e) => setReportYear(Number(e.target.value))} style={{ width: 84 }} />
                  </label>
                </div>
                <div className="row">
                  <button className="btn" onClick={async () => { const p = await api.saveFile('Net Worth Statement', 'MimirWell_NetWorth.html'); if (p) notify(await api.exportFinancialReport('net_worth', 'html', reportYear, p)); }}>Net Worth (HTML)</button>
                  <button className="btn" onClick={async () => { const p = await api.saveFile('Net Worth CSV', 'MimirWell_NetWorth.csv'); if (p) notify(await api.exportFinancialReport('net_worth', 'csv', reportYear, p)); }}>Net Worth (CSV)</button>
                  <button className="btn" onClick={async () => { const p = await api.saveFile('P&L HTML', 'MimirWell_PnL.html'); if (p) notify(await api.exportFinancialReport('pnl', 'html', reportYear, p)); }}>P&amp;L (HTML)</button>
                  <button className="btn" onClick={async () => { const p = await api.saveFile('P&L CSV', 'MimirWell_PnL.csv'); if (p) notify(await api.exportFinancialReport('pnl', 'csv', reportYear, p)); }}>P&amp;L (CSV)</button>
                  <button className="btn btn-primary" onClick={async () => { const p = await api.saveFile('Tax Summary', `MimirWell_Tax_${reportYear}.html`); if (p) notify(await api.exportFinancialReport('tax', 'html', reportYear, p)); }}>Tax Summary (HTML)</button>
                  <button className="btn" onClick={async () => { const p = await api.saveFile('Form 8949 CSV', `MimirWell_Form8949_${reportYear}.csv`); if (p) notify(await api.exportForm8949(reportYear, 'csv', p)); }}>Form 8949 (CSV)</button>
                  <button className="btn" onClick={async () => { const p = await api.saveFile('Form 8949 HTML', `MimirWell_Form8949_${reportYear}.html`); if (p) notify(await api.exportForm8949(reportYear, 'html', p)); }}>Form 8949 (HTML)</button>
                </div>
              </>
            )}
          </div>
        )}
      </div>

      <div className={vaultSection === 'all' ? 'grid-eq' : ''} style={{ marginTop: 14 }}>
        {(vaultSection === 'all' || vaultSection === 'imports') && (
          <div className="card">
            <h2>SimpleFIN Account Mapping</h2>
            <div className="form-grid" style={{ gridTemplateColumns: '1fr 1fr 1fr 1fr auto' }}>
              <input placeholder="External ID" value={sfNewExtId} onChange={(e) => setSfNewExtId(e.target.value)} />
              <input placeholder="External Name" value={sfNewExtName} onChange={(e) => setSfNewExtName(e.target.value)} />
              <input placeholder="Bank / Org" value={sfNewExtOrg} onChange={(e) => setSfNewExtOrg(e.target.value)} />
              <select value={sfNewLocalId} onChange={(e) => setSfNewLocalId(e.target.value)}>
                <option value="">(Auto-create)</option>
                {tree.map((n) => <option key={n.account.id} value={n.account.id}>{n.full_path}</option>)}
              </select>
              <button
                className="btn btn-primary"
                onClick={async () => {
                  if (!sfNewExtId.trim() || !sfNewExtName.trim()) return;
                  await api.upsertSimpleFinMapping(sfNewExtId.trim(), sfNewExtName.trim(), sfNewExtOrg.trim(), sfNewLocalId || null);
                  setSfNewExtId('');
                  setSfNewExtName('');
                  setSfNewExtOrg('');
                  api.listSimpleFinMappings().then(setSfMappings).catch(() => {});
                  notify('SimpleFIN mapping saved.');
                }}
              >
                Save
              </button>
            </div>
            <table>
              <thead>
                <tr><th>External Account</th><th>Org</th><th>Mapped Local Account</th><th className="num"></th></tr>
              </thead>
              <tbody>
                {sfMappings.map((m) => (
                  <tr key={m.external_id}>
                    <td><b>{m.external_name}</b> <span style={{ fontSize: 11, color: 'var(--muted)' }}>({m.external_id})</span></td>
                    <td>{m.external_org || '—'}</td>
                    <td>
                      <select
                        value={m.local_account_id ?? ''}
                        onChange={async (e) => {
                          await api.upsertSimpleFinMapping(m.external_id, m.external_name, m.external_org, e.target.value || null);
                          api.listSimpleFinMappings().then(setSfMappings).catch(() => {});
                        }}
                      >
                        <option value="">(Auto-create sf_*)</option>
                        {tree.map((n) => <option key={n.account.id} value={n.account.id}>{n.full_path}</option>)}
                      </select>
                    </td>
                    <td className="num">
                      <button
                        className="btn btn-danger"
                        onClick={() =>
                          setConfirmDlg({
                            title: 'Delete SimpleFIN Mapping',
                            message: `Delete SimpleFIN mapping "${m.external_name}"?`,
                            confirmLabel: 'Delete',
                            danger: true,
                            onConfirm: async () => {
                              await api.deleteSimpleFinMapping(m.external_id);
                              api.listSimpleFinMappings().then(setSfMappings).catch(() => {});
                              setConfirmDlg(null);
                            },
                          })
                        }
                      >
                        Del
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}

        {(vaultSection === 'all' || vaultSection === 'system') && (
          <div className="card">
            <AiSettingsPanel notify={notify} />
            <h2>Vault Passphrase Lock, Alerts &amp; Multi-Currency FX</h2>
            <div className="row" style={{ marginBottom: 12 }}>
              <input type="password" placeholder="Startup passphrase (min 4 chars)" value={newVaultPass} onChange={(e) => setNewVaultPass(e.target.value)} style={{ flex: 1 }} />
              <button className="btn btn-primary" onClick={async () => { await api.setVaultPassphrase(newVaultPass); setNewVaultPass(''); notify('Vault passphrase lock enabled.'); }}>Set Lock</button>
              <button className="btn" onClick={async () => { if (await api.lockVault()) { setVaultLocked(true); notify('Vault locked.'); } else notify('Set a passphrase before locking.'); }}>Lock Now</button>
              <button className="btn" onClick={async () => { await api.clearVaultPassphrase(); notify('Vault passphrase lock removed.'); }}>Remove Lock</button>
            </div>

            <div className="row" style={{ marginBottom: 8 }}>
              <select value={alertType} onChange={(e) => setAlertType(e.target.value)}>
                <option value="low_checking">Low Cash Below ($)</option>
                <option value="bill_due_days">Bill Due Within (Days)</option>
                <option value="spending_spike">MoM Spend Spike (%)</option>
              </select>
              <input value={alertThresh} onChange={(e) => setAlertThresh(e.target.value)} style={{ width: 90 }} />
              <input placeholder="Label" value={alertLabel} onChange={(e) => setAlertLabel(e.target.value)} style={{ flex: 1 }} />
              <button
                className="btn btn-primary"
                onClick={async () => {
                  await api.upsertAlertRule(null, alertType, alertThresh, true, alertLabel);
                  setAlertLabel('');
                  await onRefresh();
                  notify('Alert rule added.');
                }}
              >
                + Alert
              </button>
            </div>
            {alertRules.length > 0 && (
              <div style={{ fontSize: 12, marginBottom: 12 }}>
                {alertRules.map((r) => (
                  <div key={r.id} className="row" style={{ justifyContent: 'space-between', padding: '3px 0' }}>
                    <span><b>{r.rule_type}</b> ({r.threshold}) {r.label}</span>
                    <button
                      className="btn btn-danger"
                      onClick={() =>
                        setConfirmDlg({
                          title: 'Delete Alert Rule',
                          message: `Remove alert rule "${r.label || r.rule_type}"?`,
                          confirmLabel: 'Delete',
                          danger: true,
                          onConfirm: async () => {
                            await api.deleteAlertRule(r.id);
                            setConfirmDlg(null);
                            await onRefresh();
                          },
                        })
                      }
                    >
                      Del
                    </button>
                  </div>
                ))}
              </div>
            )}

            <hr style={{ borderColor: 'var(--border)', margin: '14px 0' }} />
            <div className="row" style={{ justifyContent: 'space-between', marginBottom: 8 }}>
              <strong style={{ fontSize: 12.5 }}>
                Active FX Rates ({fxRates.map((f) => `${f.currency}:${f.usd_rate}`).join(' · ')})
              </strong>
              <button
                className="btn"
                onClick={async () => {
                  const n = await api.refreshFxRates();
                  api.listFxRates().then(setFxRates).catch(() => {});
                  notify(`Updated ${n} live FX rate(s).`);
                }}
              >
                Refresh Live FX
              </button>
            </div>
            <div className="row" style={{ marginBottom: 10 }}>
              <input placeholder="Currency (e.g. EUR)" value={fxCurr} onChange={(e) => setFxCurr(e.target.value.toUpperCase())} style={{ width: 95 }} />
              <input type="number" step="0.0001" placeholder="USD per 1 unit" value={fxRateInput} onChange={(e) => setFxRateInput(e.target.value)} style={{ width: 130 }} />
              <button
                className="btn btn-primary"
                onClick={async () => {
                  const r = parseFloat(fxRateInput);
                  if (!fxCurr.trim() || !Number.isFinite(r) || r <= 0) {
                    notify('Enter a currency code and positive USD rate.');
                    return;
                  }
                  await api.upsertFxRate(fxCurr.trim().toUpperCase(), r);
                  setFxRates(await api.listFxRates());
                  setFxHistory(await api.listFxRateHistory(null));
                  notify(`Saved manual FX rate 1 ${fxCurr.trim().toUpperCase()} = $${r} USD.`);
                }}
              >
                Save Manual FX
              </button>
            </div>
            {fxHistory.length > 0 && (
              <div style={{ fontSize: 11.5, color: 'var(--muted)' }}>
                Recent FX audit log: {fxHistory.slice(0, 6).map(([c, dt, rate]) => `${c}=${rate} (${dt.slice(0, 10)})`).join(' · ')}
              </div>
            )}
          </div>
        )}
      </div>

      {(vaultSection === 'all' || vaultSection === 'system') && (
        <div className="card" style={{ marginTop: 14 }}>
          <h2>Custom Asset &amp; Liability Categories</h2>
          <div className="row" style={{ marginBottom: 10 }}>
            <input placeholder="Category name (e.g. Precious Metals, HELOC)" value={newCatName} onChange={(e) => setNewCatName(e.target.value)} style={{ flex: 1, minWidth: 200 }} />
            <select value={newCatKind} onChange={(e) => setNewCatKind(e.target.value as 'Asset' | 'Liability')}>
              <option value="Asset">Asset</option>
              <option value="Liability">Liability</option>
            </select>
            <button
              className="btn btn-primary"
              onClick={async () => {
                if (!newCatName.trim()) return;
                await api.upsertCustomCategory(newCatName.trim(), newCatKind);
                setNewCatName('');
                api.listCustomCategories().then(setCustomCategories).catch(() => {});
                notify('Custom category saved.');
              }}
            >
              + Add Category
            </button>
          </div>
          {customCategories.length === 0 ? (
            <p style={{ fontSize: 12, color: 'var(--muted)', margin: 0 }}>No custom categories added yet.</p>
          ) : (
            <div className="row">
              {customCategories.map((c) => (
                <span key={c.id} className="badge badge-hold">
                  <b>{c.name}</b> ({c.kind})
                  <button
                    style={{ background: 'none', border: 0, color: 'inherit', cursor: 'pointer', padding: '0 0 0 4px' }}
                    onClick={() =>
                      setConfirmDlg({
                        title: 'Delete Custom Category',
                        message: `Delete custom category "${c.name}"?`,
                        confirmLabel: 'Delete',
                        danger: true,
                        onConfirm: async () => {
                          await api.deleteCustomCategory(c.id);
                          api.listCustomCategories().then(setCustomCategories).catch(() => {});
                          setConfirmDlg(null);
                        },
                      })
                    }
                  >
                    ×
                  </button>
                </span>
              ))}
            </div>
          )}
        </div>
      )}

      {(vaultSection === 'all' || vaultSection === 'system' || vaultSection === 'backups') && (
        <div className="card" style={{ marginTop: 14 }}>
          <div className="header-row" style={{ marginBottom: 10, flexWrap: 'wrap', gap: 8 }}>
            <div>
              <h2 style={{ margin: 0 }}>Ledger Integrity Health &amp; Append-Only Audit Trail</h2>
              <div style={{ fontSize: 12, color: 'var(--muted)' }}>
                Verifies double-entry invariant (<code>SUM(splits) == 0</code>) and records immutable ledger mutations.
              </div>
            </div>
            <div className="row" style={{ gap: 8 }}>
              {imbalanceCount !== null && (
                <span className={`badge ${imbalanceCount === 0 ? 'badge-buy' : 'badge-sell'}`}>
                  {imbalanceCount === 0
                    ? '0 Imbalances (SUM(splits) == 0 Verified)'
                    : `${imbalanceCount} Imbalanced Txns Detected`}
                </span>
              )}
              <button
                className="btn btn-sm"
                onClick={async () => {
                  const n = await api.getLedgerImbalanceCount();
                  setImbalanceCount(n);
                  await loadAuditAndHealth();
                  notify(n === 0 ? 'Ledger integrity verified: 0 imbalances.' : `Warning: ${n} imbalanced transactions found.`);
                }}
              >
                Re-Verify Ledger
              </button>
              <button
                className="btn btn-sm"
                onClick={async () => {
                  const p = await api.saveFile('Export Audit Log CSV', 'mimirwell_audit_log.csv');
                  if (p) notify(await api.exportLedgerAuditCsv(p));
                }}
              >
                Export Audit CSV
              </button>
            </div>
          </div>

          <div className="row" style={{ gap: 8, marginBottom: 10, flexWrap: 'wrap' }}>
            <input
              placeholder="Search audit summary or entity ID..."
              value={auditSearch}
              onChange={(e) => setAuditSearch(e.target.value)}
              style={{ flex: 1, minWidth: 200 }}
            />
            <select value={auditAction} onChange={(e) => setAuditAction(e.target.value)}>
              <option value="all">All Actions</option>
              <option value="tx_created">tx_created</option>
              <option value="tx_updated">tx_updated</option>
              <option value="tx_deleted">tx_deleted</option>
              <option value="reconciled">reconciled</option>
              <option value="account_updated">account_updated</option>
              <option value="equity_grant_updated">equity_grant_updated</option>
            </select>
          </div>

          {auditEntries.length === 0 ? (
            <div className="empty-state">
              <p style={{ margin: 0 }}>No matching audit log entries yet.</p>
            </div>
          ) : (
            <div style={{ maxHeight: 280, overflowY: 'auto' }}>
              <table className="table">
                <thead>
                  <tr>
                    <th>Timestamp</th>
                    <th>Action</th>
                    <th>Entity</th>
                    <th>Summary</th>
                  </tr>
                </thead>
                <tbody>
                  {auditEntries.map((e) => (
                    <tr key={e.id}>
                      <td className="tabular" style={{ fontSize: 12, whiteSpace: 'nowrap' }}>
                        {e.created_at.slice(0, 19).replace('T', ' ')}
                      </td>
                      <td>
                        <span className="badge badge-hold">{e.action}</span>
                      </td>
                      <td style={{ fontSize: 12 }}>{e.entity_type}</td>
                      <td style={{ fontSize: 13 }}>{e.summary}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </div>
      )}

      {(vaultSection === 'all' || vaultSection === 'estate') && (
        <div className="card" style={{ marginTop: 14 }}>
          <h2>Insurance Policy &amp; Coverage Gap Tracker</h2>
          <div className="form-grid" style={{ gridTemplateColumns: 'repeat(auto-fit, minmax(130px, 1fr))' }}>
            <select value={polForm.policy_type} onChange={(e) => setPolForm({ ...polForm, policy_type: e.target.value })}>
              {['Homeowners', 'Auto', 'Umbrella', 'Term Life', 'Long-Term Care', 'Health'].map((t) => (
                <option key={t} value={t}>{t}</option>
              ))}
            </select>
            <input placeholder="Provider" value={polForm.provider} onChange={(e) => setPolForm({ ...polForm, provider: e.target.value })} />
            <input placeholder="Policy #" value={polForm.policy_number} onChange={(e) => setPolForm({ ...polForm, policy_number: e.target.value })} />
            <input placeholder="Coverage ($)" value={polForm.coverage_amount} onChange={(e) => setPolForm({ ...polForm, coverage_amount: e.target.value })} />
            <input placeholder="Annual Premium ($)" value={polForm.annual_premium} onChange={(e) => setPolForm({ ...polForm, annual_premium: e.target.value })} />
            <input type="date" value={polForm.renewal_date} onChange={(e) => setPolForm({ ...polForm, renewal_date: e.target.value })} />
            <button
              className="btn btn-primary"
              onClick={async () => {
                if (!polForm.provider.trim()) {
                  notify('Enter an insurance provider.');
                  return;
                }
                await api.upsertInsurancePolicy({ ...polForm, id: '' });
                setPolForm({ ...polForm, provider: '', policy_number: '' });
                api.listInsurancePolicies().then(setPolicies).catch(() => {});
                api.checkInsuranceCoverageGaps().then(setCoverageGaps).catch(() => {});
                notify('Insurance policy saved.');
              }}
            >
              + Add Policy
            </button>
          </div>
          {coverageGaps.length > 0 && (
            <div style={{ marginBottom: 10, fontSize: 12 }}>
              {coverageGaps.map((g, i) => (
                <div key={i} className="warn" style={{ padding: '2px 0' }}>• [{g.category}] {g.message}</div>
              ))}
            </div>
          )}
          <table>
            <thead>
              <tr><th>Type</th><th>Provider</th><th>Policy #</th><th className="num">Coverage</th><th className="num">Premium/yr</th><th>Renewal</th><th className="num"></th></tr>
            </thead>
            <tbody>
              {policies.map((pol) => (
                <tr key={pol.id}>
                  <td><b>{pol.policy_type}</b></td>
                  <td>{pol.provider}</td>
                  <td>{pol.policy_number || '—'}</td>
                  <td className="num">{fmtUsd(pol.coverage_amount)}</td>
                  <td className="num">{fmtUsd(pol.annual_premium)}</td>
                  <td>{pol.renewal_date || '—'}</td>
                  <td className="num">
                    <button
                      className="btn btn-danger"
                      onClick={() =>
                        setConfirmDlg({
                          title: 'Delete Insurance Policy',
                          message: `Delete ${pol.policy_type} policy with ${pol.provider}?`,
                          confirmLabel: 'Delete',
                          danger: true,
                          onConfirm: async () => {
                            await api.deleteInsurancePolicy(pol.id);
                            api.listInsurancePolicies().then(setPolicies).catch(() => {});
                            api.checkInsuranceCoverageGaps().then(setCoverageGaps).catch(() => {});
                            setConfirmDlg(null);
                          },
                        })
                      }
                    >
                      Del
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {(vaultSection === 'all' || vaultSection === 'estate') && (
        <>
          <BeneficiaryEstatePanel notify={notify} />
          <EstateTrustPanel />
          <HsaVaultPanel notify={notify} />
        </>
      )}

      <StatementImportModal
        preview={stmtImportPreview}
        tree={tree}
        standardCategories={standardCategories}
        activeTarget={activeTarget}
        activeOffset={activeOffset}
        stmtEndingBal={stmtEndingBal}
        stmtApplyBal={stmtApplyBal}
        stmtMeta={stmtMeta}
        actions={stmtImportActions}
        setActions={setStmtImportActions}
        manualMatches={stmtManualMatches}
        setManualMatches={setStmtManualMatches}
        matchCandidates={stmtMatchCandidates}
        setMatchCandidates={setStmtMatchCandidates}
        aiSuggestions={stmtAiSuggestions}
        setAiSuggestions={setStmtAiSuggestions}
        rowOverrides={stmtRowOverrides}
        setRowOverrides={setStmtRowOverrides}
        note={stmtImportNote}
        setNote={setStmtImportNote}
        notify={notify}
        onClose={() => setStmtImportPreview(null)}
        onApplied={onRefresh}
      />

      <ConfirmDialog dialog={confirmDlg} onCancel={() => setConfirmDlg(null)} onConfirm={() => { void confirmDlg?.onConfirm(); }} />
      <StatementReconcileModal
        open={stmtReconcileOpen}
        tree={tree}
        initialAccountId={stmtTargetAcct || undefined}
        title="Reconcile Any Account from Statement"
        notify={notify}
        onClose={() => setStmtReconcileOpen(false)}
        onReconciled={onRefresh}
      />
      <CpaClosingBinderPanel />
    </>
  );
}
