import React, { useEffect, useState } from 'react';
import { api, AccountIssue, AccountTreeNode } from '../api';

interface Props {
  accounts: AccountTreeNode[];
  onClose: () => void;
  onRefresh: () => Promise<void>;
  notify: (msg: string) => void;
}

export const AccountOrganizerModal: React.FC<Props> = ({ accounts, onClose, onRefresh, notify }) => {
  const [issues, setIssues] = useState<AccountIssue[]>([]);
  const [loading, setLoading] = useState(true);
  const [targetMap, setTargetMap] = useState<Record<string, string>>({});

  const scan = async () => {
    setLoading(true);
    try {
      const res = await api.scanAccountIssues();
      setIssues(res);
      const defaults: Record<string, string> = {};
      for (const i of res) {
        if (i.suggested_target_id) defaults[i.account_id] = i.suggested_target_id;
      }
      setTargetMap(defaults);
    } catch (e) {
      notify(`${e}`);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => { scan(); }, []);

  const handleMerge = async (issue: AccountIssue) => {
    const targetId = targetMap[issue.account_id];
    if (!targetId) {
      notify('Select a target account to merge into.');
      return;
    }
    try {
      const moved = await api.mergeAccounts(issue.account_id, targetId);
      await onRefresh();
      await scan();
      notify(`Merged "${issue.account_name}" (${moved} split(s) reassigned, double-entry preserved).`);
    } catch (e) {
      notify(`${e}`);
    }
  };

  const handleDeleteEmpty = async (issue: AccountIssue) => {
    try {
      await api.deleteAccount(issue.account_id, false);
      await onRefresh();
      await scan();
      notify(`Deleted empty account "${issue.account_name}".`);
    } catch (e) {
      notify(`${e}`);
    }
  };

  return (
    <div style={{ position: 'fixed', inset: 0, background: 'rgba(0,0,0,0.65)', zIndex: 1500, display: 'flex', alignItems: 'center', justifyContent: 'center', padding: 20 }}>
      <div className="card" style={{ width: 'min(980px, 95vw)', maxHeight: '85vh', overflowY: 'auto' }}>
        <div className="header-row" style={{ marginBottom: 12 }}>
          <div>
            <h2 style={{ margin: 0 }}>Smart Account Organizer</h2>
            <div style={{ fontSize: 12, color: 'var(--muted)' }}>
              Detects duplicate accounts (including GnuCash imports), Imbalance/Orphan placeholders, broken parents, and empty unused accounts.
            </div>
          </div>
          <div style={{ display: 'flex', gap: 6 }}>
            <button className="btn btn-sm" onClick={scan}>Re-Scan</button>
            <button className="btn btn-sm btn-primary" onClick={onClose}>Close</button>
          </div>
        </div>

        {loading ? (
          <p style={{ color: 'var(--muted)' }}>Scanning account tree...</p>
        ) : issues.length === 0 ? (
          <p className="pos">No duplicate, invalid, or empty accounts detected.</p>
        ) : (
          <table>
            <thead>
              <tr>
                <th>Issue</th>
                <th>Account Path</th>
                <th className="right">Splits</th>
                <th>Details</th>
                <th>Action</th>
              </tr>
            </thead>
            <tbody>
              {issues.map((i) => (
                <tr key={`${i.issue_type}-${i.account_id}`}>
                  <td>
                    <span className={`badge ${i.severity === 'high' ? 'badge-sell' : i.severity === 'medium' ? 'badge-hold' : 'badge-buy'}`}>
                      {i.issue_type}
                    </span>
                  </td>
                  <td><b>{i.full_path}</b></td>
                  <td className="right tabular">{i.split_count}</td>
                  <td style={{ fontSize: 12, color: 'var(--muted)' }}>{i.reason}</td>
                  <td>
                    <div style={{ display: 'flex', gap: 6, alignItems: 'center', flexWrap: 'wrap' }}>
                      {i.issue_type === 'duplicate' && (
                        <>
                          <select
                            value={targetMap[i.account_id] ?? ''}
                            onChange={(e) => setTargetMap((p) => ({ ...p, [i.account_id]: e.target.value }))}
                            style={{ maxWidth: 190 }}
                          >
                            <option value="">Merge into...</option>
                            {accounts
                              .filter((a) => a.account.id !== i.account_id)
                              .map((a) => (
                                <option key={a.account.id} value={a.account.id}>{a.full_path}</option>
                              ))}
                          </select>
                          <button className="btn btn-sm btn-primary" onClick={() => handleMerge(i)}>Merge</button>
                        </>
                      )}
                      {i.split_count === 0 && (
                        <button className="btn btn-sm" onClick={() => handleDeleteEmpty(i)}>Delete Empty</button>
                      )}
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
};
