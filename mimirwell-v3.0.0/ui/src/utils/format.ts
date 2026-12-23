import { fmtUsd } from '../api';

export type SplitSide = 'DR' | 'CR';
export type SplitDisplayTone = 'pos' | 'neg' | 'neutral' | 'amber';

export interface SplitDisplay {
  /** Signed formatted currency string, e.g. "+$2,560.01" or "-$45.00" */
  text: string;
  /** Underlying double-entry side: DR when raw amount >= 0, CR when raw amount < 0 */
  side: SplitSide;
  /** Visual color tone */
  tone: SplitDisplayTone;
  /** Whether the account is credit-normal (Income, Liability, Equity) */
  creditNormal: boolean;
}

const CREDIT_NORMAL_TYPES = new Set(['income', 'liability', 'equity']);

export function isCreditNormalAccountType(accountType?: string | null): boolean {
  if (!accountType) return false;
  return CREDIT_NORMAL_TYPES.has(accountType.trim().toLowerCase());
}

/**
 * Formats a double-entry split leg for display without altering the underlying
 * signed amount stored in `splits.amount`.
 */
export function formatSplitDisplay(
  rawAmount: string | number | null | undefined,
  accountType?: string | null,
  formatCurrency: (value: number) => string = fmtUsd,
): SplitDisplay {
  const parsed = Number(rawAmount ?? 0);
  const amount = Number.isFinite(parsed) ? parsed : 0;
  const side: SplitSide = amount >= 0 ? 'DR' : 'CR';
  const absText = formatCurrency(Math.abs(amount));
  const normType = (accountType ?? '').trim().toLowerCase();
  const creditNormal = CREDIT_NORMAL_TYPES.has(normType);

  if (amount === 0) {
    return { text: absText, side, tone: 'neutral', creditNormal };
  }

  if (creditNormal) {
    if (amount < 0) {
      // Normal credit: Income inflow is green; Liability/Equity credit is amber/neutral
      const tone: SplitDisplayTone = normType === 'income' ? 'pos' : 'amber';
      return { text: `+${absText}`, side: 'CR', tone, creditNormal: true };
    }
    // Debit reducing a credit-normal account: Liability paydown is green; Income/Equity debit is red
    const tone: SplitDisplayTone = normType === 'liability' ? 'pos' : 'neg';
    return { text: `-${absText}`, side: 'DR', tone, creditNormal: true };
  }

  // Debit-normal (Asset, Expense, or unknown)
  if (amount > 0) {
    return { text: `+${absText}`, side: 'DR', tone: 'pos', creditNormal: false };
  }
  return { text: `-${absText}`, side: 'CR', tone: 'neg', creditNormal: false };
}

export function splitToneColor(tone: SplitDisplayTone): string | undefined {
  if (tone === 'amber') return 'var(--amber, #f59e0b)';
  if (tone === 'neutral') return 'var(--muted)';
  return undefined;
}
