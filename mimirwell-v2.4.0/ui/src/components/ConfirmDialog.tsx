import React, { useEffect } from 'react';

export interface ConfirmDialogState {
  title: string;
  message: string;
  confirmLabel?: string;
  danger?: boolean;
  onConfirm: () => Promise<void> | void;
}

export function ConfirmDialog({
  dialog,
  busy = false,
  onCancel,
  onConfirm,
}: {
  dialog: ConfirmDialogState | null;
  busy?: boolean;
  onCancel: () => void;
  onConfirm: () => void;
}) {
  useEffect(() => {
    if (!dialog) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && !busy) onCancel();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [dialog, busy, onCancel]);

  if (!dialog) return null;

  return (
    <div
      className="modal-backdrop"
      role="alertdialog"
      aria-modal="true"
      aria-labelledby="confirm-dialog-title"
      aria-describedby="confirm-dialog-msg"
      onClick={() => !busy && onCancel()}
    >
      <div className="modal-dialog" style={{ width: 'min(440px, 92vw)' }} onClick={(e) => e.stopPropagation()}>
        <h2 id="confirm-dialog-title" style={{ marginTop: 0 }}>{dialog.title}</h2>
        <p id="confirm-dialog-msg" style={{ fontSize: 13, color: 'var(--muted)', marginBottom: 18 }}>
          {dialog.message}
        </p>
        <div className="row" style={{ justifyContent: 'flex-end' }}>
          <button type="button" className="btn" disabled={busy} onClick={onCancel}>
            Cancel
          </button>
          <button
            type="button"
            className={`btn ${dialog.danger ? 'btn-danger' : 'btn-primary'}`}
            disabled={busy}
            onClick={onConfirm}
          >
            {busy ? 'Working...' : (dialog.confirmLabel || 'Confirm')}
          </button>
        </div>
      </div>
    </div>
  );
}
