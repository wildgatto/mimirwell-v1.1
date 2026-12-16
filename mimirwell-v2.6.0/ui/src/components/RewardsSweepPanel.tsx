import React, { useEffect, useState } from 'react';
import { AccountTreeNode, api, CreditCardRoiItem, fmtUsd, SweepRuleEvaluation } from '../api';

export function RewardsSweepPanel({
  tree,
  onRefresh,
  notify,
}: {
  tree: AccountTreeNode[];
  onRefresh: () => Promise<void>;
  notify: (msg: string) => void;
}) {
  const [cardRois, setCardRois] = useState<CreditCardRoiItem[]>([]);
  const [sweeps, setSweeps] = useState<SweepRuleEvaluation[]>([]);

  // Card form
  const [cardName, setCardName] = useState('');
  const [cardAcctId, setCardAcctId] = useState('');
  const [annualFee, setAnnualFee] = useState('95');
  const [creditsUsed, setCreditsUsed] = useState('50');
  const [baseRate, setBaseRate] = useState('1.5');
  const [diningRate, setDiningRate] = useState('3.0');
  const [travelRate, setTravelRate] = useState('3.0');
  const [groceryRate, setGroceryRate] = useState('3.0');
  const [cpp, setCpp] = useState('1.25');

  // Sweep form
  const [sweepName, setSweepName] = useState('');
  const [srcAcctId, setSrcAcctId] = useState('');
  const [tgtAcctId, setTgtAcctId] = useState('');
  const [threshold, setThreshold] = useState('5000');
  const [sweepPct, setSweepPct] = useState('100');
  const [minSweep, setMinSweep] = useState('100');

  const liabilityAccts = tree.filter((n) => n.account.account_type === 'Liability' && !n.has_children);
  const assetAccts = tree.filter((n) => n.account.account_type === 'Asset' && !n.has_children);

  const load = async () => {
    try {
      const [c, s] = await Promise.all([api.evaluateCreditCardRoi(), api.evaluateSweepRules()]);
      setCardRois(c);
      setSweeps(s);
    } catch {
      // ignore
    }
  };

  useEffect(() => {
    load();
  }, [tree]);

  const addCard = async () => {
    if (!cardName.trim()) {
      notify('Card name is required.');
      return;
    }
    try {
      await api.upsertCreditCardProfile({
        id: '',
        account_id: cardAcctId,
        card_name: cardName.trim(),
        issuer: '',
        annual_fee: annualFee || '0',
        statement_credits_used: creditsUsed || '0',
        base_rate_pct: parseFloat(baseRate) || 1.5,
        dining_rate_pct: parseFloat(diningRate) || 3.0,
        travel_rate_pct: parseFloat(travelRate) || 3.0,
        grocery_rate_pct: parseFloat(groceryRate) || 3.0,
        point_value_cents: parseFloat(cpp) || 1.0,
        notes: '',
      });
      setCardName('');
      await load();
      notify('Credit card rewards profile saved.');
    } catch (e) {
      notify(`${e}`);
    }
  };

  const addSweep = async () => {
    if (!sweepName.trim() || !srcAcctId || !tgtAcctId) {
      notify('Sweep name, source account, and target account are required.');
      return;
    }
    try {
      await api.upsertSweepRule({
        id: '',
        name: sweepName.trim(),
        source_account_id: srcAcctId,
        target_account_id: tgtAcctId,
        threshold_balance: threshold || '5000',
        sweep_pct: parseFloat(sweepPct) || 100,
        min_sweep_amount: minSweep || '100',
        active: true,
        last_run_at: '',
      });
      setSweepName('');
      await load();
      notify('Sweep rule saved.');
    } catch (e) {
      notify(`${e}`);
    }
  };

  return (
    <div className="card" style={{ marginTop: 16 }}>
      <h2 style={{ margin: '0 0 4px 0' }}>Credit Card Rewards ROI &amp; Automated Cash Sweep Rules</h2>
      <div style={{ fontSize: 12, color: 'var(--muted)', marginBottom: 12 }}>
        Evaluate annual fees vs. ledger category rewards &amp; statement credits, and sweep excess checking cash into HYSA or brokerage accounts.
      </div>

      {/* Part 1: Credit Card ROI */}
      <h3 style={{ margin: '8px 0' }}>Credit Card Annual Fee &amp; Rewards ROI</h3>
      <div className="form-grid" style={{ marginBottom: 10 }}>
        <label>Card Name <input value={cardName} onChange={(e) => setCardName(e.target.value)} placeholder="Sapphire / Cash Back" /></label>
        <label>
          Linked Ledger Card
          <select value={cardAcctId} onChange={(e) => setCardAcctId(e.target.value)}>
            <option value="">-- Optional --</option>
            {liabilityAccts.map((n) => (
              <option key={n.account.id} value={n.account.id}>{n.full_path}</option>
            ))}
          </select>
        </label>
        <label>Annual Fee ($) <input className="tabular" value={annualFee} onChange={(e) => setAnnualFee(e.target.value)} /></label>
        <label>Credits Used ($) <input className="tabular" value={creditsUsed} onChange={(e) => setCreditsUsed(e.target.value)} /></label>
        <label>Base % <input className="tabular" value={baseRate} onChange={(e) => setBaseRate(e.target.value)} /></label>
        <label>Dining % <input className="tabular" value={diningRate} onChange={(e) => setDiningRate(e.target.value)} /></label>
        <label>Travel % <input className="tabular" value={travelRate} onChange={(e) => setTravelRate(e.target.value)} /></label>
        <label>Grocery % <input className="tabular" value={groceryRate} onChange={(e) => setGroceryRate(e.target.value)} /></label>
        <label>Point Val (¢) <input className="tabular" value={cpp} onChange={(e) => setCpp(e.target.value)} /></label>
      </div>
      <div className="row" style={{ justifyContent: 'flex-end', marginBottom: 12 }}>
        <button className="btn btn-primary" onClick={addCard}>+ Add Card Profile</button>
      </div>

      {cardRois.length > 0 && (
        <table style={{ marginBottom: 18 }}>
          <thead>
            <tr>
              <th>Card</th>
              <th className="num">12m Spend</th>
              <th className="num">Est. Rewards</th>
              <th className="num">Credits − Fee</th>
              <th className="num">Net Annual ROI</th>
              <th>Verdict</th>
              <th></th>
            </tr>
          </thead>
          <tbody>
            {cardRois.map((c) => (
              <tr key={c.profile.id}>
                <td><strong>{c.profile.card_name}</strong></td>
                <td className="num tabular">{fmtUsd(c.trailing_12m_spend)}</td>
                <td className="num tabular">{fmtUsd(c.est_rewards_value)}</td>
                <td className="num tabular">{fmtUsd(parseFloat(c.profile.statement_credits_used) - parseFloat(c.profile.annual_fee))}</td>
                <td className={`num tabular ${parseFloat(c.net_annual_value) >= 0 ? 'pos' : 'neg'}`}>
                  <strong>{fmtUsd(c.net_annual_value)}</strong>
                </td>
                <td style={{ fontSize: 12 }}>{c.verdict}</td>
                <td className="num">
                  <button
                    className="btn btn-sm btn-danger"
                    onClick={async () => {
                      await api.deleteCreditCardProfile(c.profile.id);
                      await load();
                    }}
                  >
                    Del
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}

      {/* Part 2: Sweep Rules */}
      <h3 style={{ margin: '8px 0' }}>Automated Internal Cash Sweep Rules</h3>
      <div className="form-grid" style={{ marginBottom: 10 }}>
        <label>Rule Name <input value={sweepName} onChange={(e) => setSweepName(e.target.value)} placeholder="Checking Excess → HYSA" /></label>
        <label>
          Source Account
          <select value={srcAcctId} onChange={(e) => setSrcAcctId(e.target.value)}>
            <option value="">-- Select Source --</option>
            {assetAccts.map((n) => (
              <option key={n.account.id} value={n.account.id}>{n.full_path}</option>
            ))}
          </select>
        </label>
        <label>
          Target Account
          <select value={tgtAcctId} onChange={(e) => setTgtAcctId(e.target.value)}>
            <option value="">-- Select Target --</option>
            {assetAccts.map((n) => (
              <option key={n.account.id} value={n.account.id}>{n.full_path}</option>
            ))}
          </select>
        </label>
        <label>Checking Floor ($) <input className="tabular" value={threshold} onChange={(e) => setThreshold(e.target.value)} /></label>
        <label>Sweep Excess % <input className="tabular" value={sweepPct} onChange={(e) => setSweepPct(e.target.value)} /></label>
        <label>Min Sweep ($) <input className="tabular" value={minSweep} onChange={(e) => setMinSweep(e.target.value)} /></label>
      </div>
      <div className="row" style={{ justifyContent: 'flex-end', marginBottom: 12 }}>
        <button className="btn btn-primary" onClick={addSweep}>+ Add Sweep Rule</button>
      </div>

      {sweeps.length > 0 && (
        <table>
          <thead>
            <tr>
              <th>Rule</th>
              <th>Route</th>
              <th className="num">Source Bal</th>
              <th className="num">Floor</th>
              <th className="num">Recommended Sweep</th>
              <th>Action</th>
            </tr>
          </thead>
          <tbody>
            {sweeps.map((ev) => (
              <tr key={ev.rule.id}>
                <td><strong>{ev.rule.name}</strong></td>
                <td style={{ fontSize: 12 }}>{ev.source_account_name} → {ev.target_account_name}</td>
                <td className="num tabular">{fmtUsd(ev.current_source_balance)}</td>
                <td className="num tabular">{fmtUsd(ev.rule.threshold_balance)}</td>
                <td className="num tabular pos"><strong>{fmtUsd(ev.recommended_sweep)}</strong></td>
                <td>
                  <div style={{ display: 'flex', gap: 6 }}>
                    <button
                      className="btn btn-sm btn-primary"
                      disabled={!ev.ready_to_sweep}
                      onClick={async () => {
                        try {
                          await api.executeSweepRule(ev.rule.id);
                          await onRefresh();
                          await load();
                          notify(`Executed sweep: ${fmtUsd(ev.recommended_sweep)} moved to ${ev.target_account_name}.`);
                        } catch (e) {
                          notify(`${e}`);
                        }
                      }}
                    >
                      Execute Sweep
                    </button>
                    <button
                      className="btn btn-sm btn-danger"
                      onClick={async () => {
                        await api.deleteSweepRule(ev.rule.id);
                        await load();
                      }}
                    >
                      Del
                    </button>
                  </div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}
