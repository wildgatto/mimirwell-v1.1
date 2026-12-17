import { describe, it, expect, vi, beforeEach } from 'vitest';

const invokeMock = vi.fn();

vi.mock('@tauri-apps/api/core', () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
}));

vi.mock('@tauri-apps/plugin-dialog', () => ({
  open: vi.fn(),
  save: vi.fn(),
}));

import { api } from '../api';

describe('api Tauri IPC bridge (mocked)', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it('calls get_ledger_imbalance_count and returns 0 when balanced', async () => {
    invokeMock.mockResolvedValueOnce(0);
    const count = await api.getLedgerImbalanceCount();
    expect(invokeMock).toHaveBeenCalledWith('get_ledger_imbalance_count');
    expect(count).toBe(0);
  });

  it('calls simulate_trade with PreTradeRequest payload', async () => {
    const mockSim = {
      ticker: 'VTI',
      wash_sale_risk: false,
      wash_sale_note: '',
      est_gain: '1250.00',
    };
    invokeMock.mockResolvedValueOnce(mockSim);
    const req = {
      account_id: 'acct-1',
      ticker: 'VTI',
      action: 'sell',
      shares: '10',
      price: '280.00',
      estimated_magi_before: 120000,
    };
    const res = await api.simulateTrade(req);
    expect(invokeMock).toHaveBeenCalledWith('simulate_trade', { req });
    expect(res.wash_sale_risk).toBe(false);
  });

  it('calls get_account_tree with includeHidden and owner filters', async () => {
    invokeMock.mockResolvedValueOnce([]);
    await api.getAccountTree(false, 'All');
    expect(invokeMock).toHaveBeenCalledWith('get_account_tree', {
      includeHidden: false,
      ownerFilter: null,
    });
  });

  it('calls export_beancount and returns archival text', async () => {
    invokeMock.mockResolvedValueOnce('2026-01-01 * "Opening"\n');
    const out = await api.exportBeancount('/tmp/out.beancount');
    expect(invokeMock).toHaveBeenCalledWith('export_beancount', { path: '/tmp/out.beancount' });
    expect(out).toContain('Opening');
  });
});
