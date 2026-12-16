import React, { useState } from 'react';
import { open as openDialog } from '@tauri-apps/plugin-dialog';
import { Account, ReceiptAttachment, api, fmtUsd } from '../api';
import { ConfirmDialog, ConfirmDialogState } from './ConfirmDialog';

interface Props {
  accounts: Account[];
  receipts: ReceiptAttachment[];
  onRefresh: () => Promise<void>;
  onToast: (msg: string) => void;
}

export const ReceiptsPanel: React.FC<Props> = ({ accounts, receipts, onRefresh, onToast }) => {
  const today = new Date().toISOString().slice(0, 10);
  const payAccounts = accounts.filter((a) => !a.closed && (a.account_type === 'Asset' || a.account_type === 'Liability'));
  const expAccounts = accounts.filter((a) => !a.closed && a.account_type === 'Expense');

  const [filePath, setFilePath] = useState('');
  const [accountId, setAccountId] = useState(payAccounts[0]?.id ?? '');
  const [categoryId, setCategoryId] = useState(expAccounts[0]?.id ?? '');
  const [date, setDate] = useState(today);
  const [merchant, setMerchant] = useState('');
  const [amount, setAmount] = useState('');
  const [notes, setNotes] = useState('');
  const [busy, setBusy] = useState(false);
  const [confirmDlg, setConfirmDlg] = useState<ConfirmDialogState | null>(null);

  const pickFile = async () => {
    try {
      const selected = await openDialog({
        multiple: false,
        filters: [{ name: 'Receipts (Images / PDF)', extensions: ['png', 'jpg', 'jpeg', 'webp', 'pdf'] }],
      });
      if (typeof selected === 'string') {
        setFilePath(selected);
      }
    } catch (e) {
      onToast(`File picker error: ${String(e)}`);
    }
  };

  const handleImport = async () => {
    if (!filePath.trim()) return onToast('Select a receipt image or PDF first.');
    if (!accountId || !categoryId) return onToast('Select both a payment account and expense category.');
    if (!amount.trim() || Number(amount) <= 0) return onToast('Enter a valid positive receipt amount.');
    setBusy(true);
    try {
      await api.importReceiptToLedger(filePath, accountId, categoryId, date, merchant.trim() || 'Receipt Expense', amount.trim(), notes.trim());
      setFilePath('');
      setMerchant('');
      setAmount('');
      setNotes('');
      await onRefresh();
      onToast('Receipt imported and balanced transaction posted to ledger.');
    } catch (e) {
      onToast(`Receipt import failed: ${String(e)}`);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
      <div className="card">
        <h2 style={{ marginTop: 0 }}>Import Receipt Image / PDF &amp; Post to Ledger</h2>
        <div className="grid-2" style={{ gap: 10 }}>
          <div>
            <label style={{ fontSize: 12, color: 'var(--muted)' }}>Receipt File (PNG / JPG / PDF)</label>
            <div style={{ display: 'flex', gap: 6, marginTop: 4 }}>
              <input value={filePath} onChange={(e) => setFilePath(e.target.value)} placeholder="/path/to/receipt.jpg" style={{ flex: 1 }} />
              <button className="btn btn-sm" onClick={pickFile}>Browse...</button>
              <button
                className="btn btn-sm"
                disabled={busy || !filePath.trim()}
                onClick={async () => {
                  setBusy(true);
                  try {
                    const res = await api.extractReceiptPreview(filePath.trim());
                    if (res.merchant) setMerchant(res.merchant);
                    if (res.total && res.total !== '0.00' && res.total !== '0') setAmount(res.total);
                    if (res.notes) setNotes(res.notes);
                    onToast(`Extracted receipt fields (${res.source}).`);
                  } catch (e) {
                    onToast(`Receipt extraction failed: ${String(e)}`);
                  } finally {
                    setBusy(false);
                  }
                }}
              >
                AI / OCR Extract
              </button>
            </div>
          </div>
          <div>
            <label style={{ fontSize: 12, color: 'var(--muted)' }}>Date</label>
            <input type="date" value={date} onChange={(e) => setDate(e.target.value)} style={{ width: '100%', marginTop: 4 }} />
          </div>
          <div>
            <label style={{ fontSize: 12, color: 'var(--muted)' }}>Merchant / Payee</label>
            <input value={merchant} onChange={(e) => setMerchant(e.target.value)} placeholder="e.g., Corner Market" style={{ width: '100%', marginTop: 4 }} />
          </div>
          <div>
            <label style={{ fontSize: 12, color: 'var(--muted)' }}>Total Amount (USD)</label>
            <input value={amount} onChange={(e) => setAmount(e.target.value)} placeholder="42.50" style={{ width: '100%', marginTop: 4 }} />
          </div>
          <div>
            <label style={{ fontSize: 12, color: 'var(--muted)' }}>Paid From (Asset / Card)</label>
            <select value={accountId} onChange={(e) => setAccountId(e.target.value)} style={{ width: '100%', marginTop: 4 }}>
              {payAccounts.map((a) => <option key={a.id} value={a.id}>{a.name} ({a.currency})</option>)}
            </select>
          </div>
          <div>
            <label style={{ fontSize: 12, color: 'var(--muted)' }}>Expense Category</label>
            <select value={categoryId} onChange={(e) => setCategoryId(e.target.value)} style={{ width: '100%', marginTop: 4 }}>
              {expAccounts.map((a) => <option key={a.id} value={a.id}>{a.name}</option>)}
            </select>
          </div>
        </div>
        <div style={{ marginTop: 10 }}>
          <label style={{ fontSize: 12, color: 'var(--muted)' }}>Notes</label>
          <input value={notes} onChange={(e) => setNotes(e.target.value)} placeholder="Optional memo or tax note" style={{ width: '100%', marginTop: 4 }} />
        </div>
        <div style={{ marginTop: 12 }}>
          <button className="btn btn-primary" disabled={busy} onClick={handleImport}>
            {busy ? 'Importing...' : '+ Import Receipt & Add to Ledger'}
          </button>
        </div>
      </div>

      <div className="card">
        <h2 style={{ marginTop: 0 }}>Stored Receipts ({receipts.length})</h2>
        {receipts.length === 0 ? (
          <p style={{ color: 'var(--muted)', fontSize: 13 }}>No receipts attached yet.</p>
        ) : (
          <table className="table">
            <thead>
              <tr>
                <th>Date</th>
                <th>Merchant</th>
                <th>Amount</th>
                <th>File</th>
                <th>Notes</th>
                <th></th>
              </tr>
            </thead>
            <tbody>
              {receipts.map((r) => (
                <tr key={r.id}>
                  <td className="tabular">{r.created_at}</td>
                  <td>{r.merchant}</td>
                  <td className="tabular">${r.extracted_total}</td>
                  <td style={{ fontSize: 12 }}>{r.file_name}</td>
                  <td style={{ fontSize: 12, color: 'var(--muted)' }}>{r.notes}</td>
                  <td>
                    <button
                      className="btn btn-sm"
                      onClick={() =>
                        setConfirmDlg({
                          title: 'Delete Receipt Attachment',
                          message: `Remove "${r.file_name}" from receipt storage? The ledger transaction will remain intact.`,
                          confirmLabel: 'Delete Receipt',
                          danger: true,
                          onConfirm: async () => {
                            await api.deleteReceipt(r.id);
                            setConfirmDlg(null);
                            await onRefresh();
                            onToast('Receipt deleted.');
                          },
                        })
                      }
                    >Delete</button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
      <ConfirmDialog dialog={confirmDlg} onCancel={() => setConfirmDlg(null)} onConfirm={() => { void confirmDlg?.onConfirm(); }} />
    </div>
  );
};
