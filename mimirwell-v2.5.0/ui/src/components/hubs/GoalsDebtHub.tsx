import React, { useState } from 'react';
import { DebtVsInvestPanel } from '../V25EnginesPanel';
import {
  AccountTreeNode,
  api,
  DebtItem,
  DebtPayoffComparison,
  fmtUsd,
  MortgageRefiInput,
  MortgageRefiResult,
  RentVsBuyInput,
  RentVsBuyResult,
  SavingsGoal,
} from '../../api';
import { DebtAmortizationChart } from '../Charts';
import { ConfirmDialog, ConfirmDialogState } from '../ConfirmDialog';
import { SearchableAccountCombobox } from '../SearchableAccountCombobox';
import { Education529Panel } from '../Education529Panel';
import { FiTrackerPanel } from '../FiTrackerPanel';

export function GoalsDebtHub({
  tree,
  goals,
  debtItems,
  debtCmp,
  extraDebtPay,
  setExtraDebtPay,
  setDebtCmp,
  notify,
  onRefresh,
}: {
  tree: AccountTreeNode[];
  goals: SavingsGoal[];
  debtItems: DebtItem[];
  debtCmp: DebtPayoffComparison | null;
  extraDebtPay: number;
  setExtraDebtPay: (v: number) => void;
  setDebtCmp: (d: DebtPayoffComparison | null) => void;
  notify: (msg: string) => void;
  onRefresh: () => Promise<void>;
}) {
  const [confirmDlg, setConfirmDlg] = useState<ConfirmDialogState | null>(null);

  const [goalEditId, setGoalEditId] = useState<string | null>(null);
  const [goalName, setGoalName] = useState('');
  const [goalCat, setGoalCat] = useState('Savings');
  const [goalTarget, setGoalTarget] = useState('10000');
  const [goalCurrent, setGoalCurrent] = useState('0');
  const [goalDate, setGoalDate] = useState('2027-12-31');
  const [goalPriority, setGoalPriority] = useState(1);
  const [goalLinkedAcct, setGoalLinkedAcct] = useState('');

  const [debtEditId, setDebtEditId] = useState<string | null>(null);
  const [debtName, setDebtName] = useState('');
  const [debtBal, setDebtBal] = useState('5000');
  const [debtApr, setDebtApr] = useState('6.5');
  const [debtMinPay, setDebtMinPay] = useState('150');
  const [debtLinkedAcct, setDebtLinkedAcct] = useState('');

  const [refiIn, setRefiIn] = useState<MortgageRefiInput>({
    current_balance: 300000,
    current_rate_pct: 6.75,
    remaining_months: 300,
    new_rate_pct: 5.5,
    new_term_months: 300,
    closing_costs: 4500,
  });
  const [refiOut, setRefiOut] = useState<MortgageRefiResult | null>(null);

  const [rvbIn, setRvbIn] = useState<RentVsBuyInput>({
    home_price: 450000,
    down_payment_pct: 20,
    mortgage_rate_pct: 6.25,
    term_years: 30,
    property_tax_pct: 1.1,
    maintenance_pct: 1.0,
    home_appreciation_pct: 3.5,
    monthly_rent: 2600,
    rent_growth_pct: 3.0,
    investment_return_pct: 7.0,
    horizon_years: 10,
  });
  const [rvbOut, setRvbOut] = useState<RentVsBuyResult | null>(null);

  return (
    <>
      <div style={{ marginBottom: 14 }}>
        <h1 style={{ margin: 0, fontSize: 22, color: 'var(--text-strong)' }}>Goals, Debt Payoff &amp; Real Estate Decisions</h1>
        <div style={{ fontSize: 12.5, color: 'var(--muted)' }}>
          Account-Linked Funding Goals · Snowball vs Avalanche Amortization · Refi &amp; Rent-vs-Buy Modeling
        </div>
      </div>

      <div className="grid-eq">
        <div className="card">
          <h2>Savings Goals &amp; Milestones</h2>
          <div className="form-grid">
            <label>Goal Name <input value={goalName} onChange={(e) => setGoalName(e.target.value)} placeholder="e.g. Emergency Reserve" /></label>
            <label>Category <input value={goalCat} onChange={(e) => setGoalCat(e.target.value)} /></label>
            <label>Target ($) <input value={goalTarget} onChange={(e) => setGoalTarget(e.target.value)} /></label>
            <label>Current ($) <input value={goalCurrent} onChange={(e) => setGoalCurrent(e.target.value)} /></label>
            <label>Target Date <input type="date" value={goalDate} onChange={(e) => setGoalDate(e.target.value)} /></label>
            <label>
              Linked Funding Account
              <SearchableAccountCombobox
                nodes={tree.filter((n) => n.account.account_type === 'Asset')}
                value={goalLinkedAcct}
                onChange={setGoalLinkedAcct}
                allowEmpty
                emptyLabel="Manual balance"
                ariaLabel="Linked goal account"
              />
            </label>
          </div>
          <div className="row" style={{ marginBottom: 14 }}>
            <button
              className="btn btn-primary"
              onClick={async () => {
                if (!goalName.trim()) {
                  notify('Goal name required.');
                  return;
                }
                notify(
                  await api.upsertGoal(
                    goalEditId,
                    goalName.trim(),
                    goalCat,
                    goalTarget,
                    goalCurrent,
                    goalDate,
                    goalPriority,
                    goalLinkedAcct || null,
                  ),
                );
                setGoalEditId(null);
                setGoalName('');
                await onRefresh();
              }}
            >
              {goalEditId ? 'Update Goal' : '+ Save Goal'}
            </button>
            {goalEditId && (
              <button
                className="btn"
                onClick={() => {
                  setGoalEditId(null);
                  setGoalName('');
                }}
              >
                Cancel Edit
              </button>
            )}
          </div>

          {goals.length === 0 ? (
            <div className="empty-state"><p style={{ margin: 0 }}>No savings goals yet. Create your first milestone above.</p></div>
          ) : (
            goals.map((g) => (
              <div key={g.id} style={{ marginBottom: 14 }}>
                <div className="row" style={{ justifyContent: 'space-between' }}>
                  <span>
                    <b>{g.name}</b> <span className="badge badge-hold">{g.category}</span>
                    {g.linked_account_name && (
                      <span className="badge badge-buy" style={{ marginLeft: 4 }}>↳ {g.linked_account_name}</span>
                    )}
                  </span>
                  <div className="row">
                    <span className="tabular">{fmtUsd(g.current_amount)} / {fmtUsd(g.target_amount)} ({g.progress_pct.toFixed(0)}%)</span>
                    <button
                      className="btn"
                      onClick={() => {
                        setGoalEditId(g.id);
                        setGoalName(g.name);
                        setGoalCat(g.category);
                        setGoalTarget(g.target_amount);
                        setGoalCurrent(g.current_amount);
                        setGoalDate(g.target_date);
                        setGoalPriority(g.priority);
                        setGoalLinkedAcct(g.linked_account_id ?? '');
                      }}
                    >
                      Edit
                    </button>
                    <button
                      className="btn btn-danger"
                      onClick={() =>
                        setConfirmDlg({
                          title: 'Delete Savings Goal',
                          message: `Delete goal "${g.name}"?`,
                          confirmLabel: 'Delete',
                          danger: true,
                          onConfirm: async () => {
                            await api.deleteGoal(g.id);
                            setConfirmDlg(null);
                            await onRefresh();
                          },
                        })
                      }
                    >
                      Del
                    </button>
                  </div>
                </div>
                <div className="gauge-bar" style={{ marginTop: 6 }}>
                  <div className="gauge-fill" style={{ width: `${Math.min(100, g.progress_pct)}%`, background: 'var(--emerald)' }} />
                </div>
                <div style={{ fontSize: 11.5, color: 'var(--muted)', marginTop: 4 }}>
                  Target: {g.target_date} · Monthly needed: {fmtUsd(g.monthly_needed)}/mo
                </div>
              </div>
            ))
          )}
        </div>

        <div className="card">
          <h2>Debt Payoff (Snowball vs Avalanche)</h2>
          <div className="form-grid">
            <label>Debt Name <input value={debtName} onChange={(e) => setDebtName(e.target.value)} placeholder="e.g. Auto Loan" /></label>
            <label>Balance ($) <input value={debtBal} onChange={(e) => setDebtBal(e.target.value)} /></label>
            <label>APR (%) <input value={debtApr} onChange={(e) => setDebtApr(e.target.value)} /></label>
            <label>Min Pay ($) <input value={debtMinPay} onChange={(e) => setDebtMinPay(e.target.value)} /></label>
            <label style={{ gridColumn: '1 / -1' }}>
              Linked Liability Account (Optional Live Balance)
              <SearchableAccountCombobox
                nodes={tree.filter((n) => n.account.account_type === 'Liability')}
                value={debtLinkedAcct}
                onChange={setDebtLinkedAcct}
                allowEmpty
                emptyLabel="Manual balance"
                ariaLabel="Linked liability account"
              />
            </label>
          </div>
          <div className="row" style={{ marginBottom: 12 }}>
            <button
              className="btn btn-primary"
              onClick={async () => {
                if (!debtName.trim()) {
                  notify('Debt name required.');
                  return;
                }
                notify(
                  await api.upsertDebtItem(
                    debtEditId,
                    debtName.trim(),
                    debtBal,
                    parseFloat(debtApr) || 0,
                    debtMinPay,
                    debtLinkedAcct || null,
                  ),
                );
                setDebtEditId(null);
                setDebtName('');
                await onRefresh();
              }}
            >
              {debtEditId ? 'Update Debt' : '+ Add Debt'}
            </button>
            <label style={{ marginLeft: 'auto' }}>
              Extra Monthly ($):
              <input
                type="number"
                value={extraDebtPay}
                onChange={(e) => setExtraDebtPay(Number(e.target.value))}
                style={{ width: 95 }}
              />
            </label>
            <button
              className="btn"
              onClick={async () => {
                if (debtItems.length === 0) return;
                setDebtCmp(
                  await api.compareDebts(
                    debtItems.map((d) => ({
                      name: d.name,
                      balance: parseFloat(d.balance) || 0,
                      apr_pct: d.apr_pct,
                      min_payment: parseFloat(d.min_payment) || 0,
                    })),
                    extraDebtPay,
                  ),
                );
              }}
            >
              Recalculate
            </button>
          </div>

          {debtItems.length === 0 ? (
            <div className="empty-state"><p style={{ margin: 0 }}>No debts tracked yet.</p></div>
          ) : (
            <table style={{ marginBottom: 12 }}>
              <thead>
                <tr>
                  <th>Debt</th>
                  <th className="num">Balance</th>
                  <th className="num">APR</th>
                  <th className="num">Min Pay</th>
                  <th className="num">Actions</th>
                </tr>
              </thead>
              <tbody>
                {debtItems.map((d) => (
                  <tr key={d.id}>
                    <td>{d.name}</td>
                    <td className="num">{fmtUsd(d.balance)}</td>
                    <td className="num">{d.apr_pct}%</td>
                    <td className="num">{fmtUsd(d.min_payment)}</td>
                    <td className="num">
                      <button
                        className="btn"
                        onClick={() => {
                          setDebtEditId(d.id);
                          setDebtName(d.name);
                          setDebtBal(d.balance);
                          setDebtApr(String(d.apr_pct));
                          setDebtMinPay(d.min_payment);
                          setDebtLinkedAcct(d.linked_account_id ?? '');
                        }}
                      >
                        Edit
                      </button>{' '}
                      <button
                        className="btn btn-danger"
                        onClick={() =>
                          setConfirmDlg({
                            title: 'Delete Debt Item',
                            message: `Remove "${d.name}" from debt payoff tracker?`,
                            confirmLabel: 'Delete',
                            danger: true,
                            onConfirm: async () => {
                              await api.deleteDebtItem(d.id);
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
          )}

          {debtCmp && (
            <div>
              <div className="grid-eq">
                <div className="kpi">
                  <div className="label">Snowball Payoff</div>
                  <div className="val">{debtCmp.snowball_months} mo</div>
                  <div className="sub">Interest: {fmtUsd(debtCmp.snowball_interest)}</div>
                </div>
                <div className="kpi">
                  <div className="label">Avalanche Payoff</div>
                  <div className="val pos">{debtCmp.avalanche_months} mo</div>
                  <div className="sub">Saves {fmtUsd(debtCmp.interest_saved_by_avalanche)}</div>
                </div>
              </div>
              <DebtAmortizationChart schedule={debtCmp.schedule ?? []} fmtUsd={fmtUsd} />
            </div>
          )}
        </div>
      </div>

      <div className="grid-eq">
        <div className="card">
          <h2>Mortgage Refinance Breakeven Calculator</h2>
          <div className="form-grid">
            <label>Balance ($) <input type="number" value={refiIn.current_balance} onChange={(e) => setRefiIn({ ...refiIn, current_balance: Number(e.target.value) })} /></label>
            <label>Current APR (%) <input type="number" step="0.125" value={refiIn.current_rate_pct} onChange={(e) => setRefiIn({ ...refiIn, current_rate_pct: Number(e.target.value) })} /></label>
            <label>Remaining Mo <input type="number" value={refiIn.remaining_months} onChange={(e) => setRefiIn({ ...refiIn, remaining_months: Number(e.target.value) })} /></label>
            <label>New APR (%) <input type="number" step="0.125" value={refiIn.new_rate_pct} onChange={(e) => setRefiIn({ ...refiIn, new_rate_pct: Number(e.target.value) })} /></label>
            <label>New Term Mo <input type="number" value={refiIn.new_term_months} onChange={(e) => setRefiIn({ ...refiIn, new_term_months: Number(e.target.value) })} /></label>
            <label>Closing Costs ($) <input type="number" value={refiIn.closing_costs} onChange={(e) => setRefiIn({ ...refiIn, closing_costs: Number(e.target.value) })} /></label>
          </div>
          <button
            className="btn btn-primary"
            onClick={async () => {
              try {
                setRefiOut(await api.calculateMortgageRefi(refiIn));
              } catch (e) {
                notify(`${e}`);
              }
            }}
          >
            Calculate Refinance
          </button>
          {refiOut && (
            <div className="surface-tint" style={{ marginTop: 12, padding: 12 }}>
              <div>
                Current P&amp;I: <b>{fmtUsd(refiOut.current_monthly_payment)}/mo</b> → New: <b className="pos">{fmtUsd(refiOut.new_monthly_payment)}/mo</b>
              </div>
              <div>
                Monthly Savings: <b className={refiOut.monthly_savings >= 0 ? 'pos' : 'neg'}>{fmtUsd(refiOut.monthly_savings)}</b> · Break-even:{' '}
                <b>{refiOut.break_even_months ? `${refiOut.break_even_months} months` : 'N/A'}</b>
              </div>
              <div>Net Lifetime Interest Savings: <b>{fmtUsd(refiOut.net_lifetime_savings)}</b></div>
            </div>
          )}
        </div>

        <div className="card">
          <h2>Rent vs. Buy Wealth Analyzer</h2>
          <div className="form-grid">
            <label>Home Price ($) <input type="number" value={rvbIn.home_price} onChange={(e) => setRvbIn({ ...rvbIn, home_price: Number(e.target.value) })} /></label>
            <label>Down Payment (%) <input type="number" value={rvbIn.down_payment_pct} onChange={(e) => setRvbIn({ ...rvbIn, down_payment_pct: Number(e.target.value) })} /></label>
            <label>Mortgage APR (%) <input type="number" step="0.125" value={rvbIn.mortgage_rate_pct} onChange={(e) => setRvbIn({ ...rvbIn, mortgage_rate_pct: Number(e.target.value) })} /></label>
            <label>Monthly Rent ($) <input type="number" value={rvbIn.monthly_rent} onChange={(e) => setRvbIn({ ...rvbIn, monthly_rent: Number(e.target.value) })} /></label>
            <label>Appreciation (%) <input type="number" step="0.5" value={rvbIn.home_appreciation_pct} onChange={(e) => setRvbIn({ ...rvbIn, home_appreciation_pct: Number(e.target.value) })} /></label>
            <label>Horizon (Years) <input type="number" value={rvbIn.horizon_years} onChange={(e) => setRvbIn({ ...rvbIn, horizon_years: Number(e.target.value) })} /></label>
          </div>
          <button
            className="btn btn-primary"
            onClick={async () => {
              try {
                setRvbOut(await api.calculateRentVsBuy(rvbIn));
              } catch (e) {
                notify(`${e}`);
              }
            }}
          >
            Compare Rent vs. Buy
          </button>
          {rvbOut && (
            <div className="surface-tint" style={{ marginTop: 12, padding: 12 }}>
              <div>
                Buy Net Equity: <b>{fmtUsd(rvbOut.buy_net_wealth)}</b> vs. Rent Invested Portfolio: <b>{fmtUsd(rvbOut.rent_net_wealth)}</b>
              </div>
              <div className={rvbOut.buy_advantage >= 0 ? 'pos' : 'neg'} style={{ fontWeight: 700, marginTop: 4 }}>
                {rvbOut.buy_advantage >= 0
                  ? `Buying leads by +${fmtUsd(rvbOut.buy_advantage)}`
                  : `Renting + Investing leads by +${fmtUsd(Math.abs(rvbOut.buy_advantage))}`}
              </div>
            </div>
          )}
        </div>
      </div>

      <Education529Panel notify={notify} />
      <FiTrackerPanel />
      <DebtVsInvestPanel />

      <ConfirmDialog dialog={confirmDlg} onCancel={() => setConfirmDlg(null)} onConfirm={() => { void confirmDlg?.onConfirm(); }} />
    </>
  );
}
