import { describe, expect, it } from 'vitest';
import { formatSplitDisplay } from '../format';

const usd = (v: number) =>
  v.toLocaleString('en-US', { style: 'currency', currency: 'USD' });

describe('formatSplitDisplay', () => {
  it('formats Income credits as green +CR and Income debits as red -DR', () => {
    const credit = formatSplitDisplay('-2560.01', 'Income', usd);
    expect(credit).toEqual({
      text: '+$2,560.01',
      side: 'CR',
      tone: 'pos',
      creditNormal: true,
    });

    const debit = formatSplitDisplay('125.50', 'Income', usd);
    expect(debit).toEqual({
      text: '-$125.50',
      side: 'DR',
      tone: 'neg',
      creditNormal: true,
    });
  });

  it('formats Liability credits as amber +CR and Liability paydowns as green -DR', () => {
    const charge = formatSplitDisplay('-89.99', 'Liability', usd);
    expect(charge).toEqual({
      text: '+$89.99',
      side: 'CR',
      tone: 'amber',
      creditNormal: true,
    });

    const payment = formatSplitDisplay('500.00', 'Liability', usd);
    expect(payment).toEqual({
      text: '-$500.00',
      side: 'DR',
      tone: 'pos',
      creditNormal: true,
    });
  });

  it('formats Equity credits as amber +CR and Equity debits as red -DR', () => {
    const credit = formatSplitDisplay('-10000', 'Equity', usd);
    expect(credit).toEqual({
      text: '+$10,000.00',
      side: 'CR',
      tone: 'amber',
      creditNormal: true,
    });

    const debit = formatSplitDisplay('250', 'Equity', usd);
    expect(debit).toEqual({
      text: '-$250.00',
      side: 'DR',
      tone: 'neg',
      creditNormal: true,
    });
  });

  it('formats Asset and Expense debit-normal splits consistently', () => {
    expect(formatSplitDisplay('2560.01', 'Asset', usd)).toEqual({
      text: '+$2,560.01',
      side: 'DR',
      tone: 'pos',
      creditNormal: false,
    });
    expect(formatSplitDisplay('-45.00', 'Asset', usd)).toEqual({
      text: '-$45.00',
      side: 'CR',
      tone: 'neg',
      creditNormal: false,
    });
    expect(formatSplitDisplay('45.00', 'Expense', usd)).toEqual({
      text: '+$45.00',
      side: 'DR',
      tone: 'pos',
      creditNormal: false,
    });
    expect(formatSplitDisplay('-12.00', 'Expense', usd)).toEqual({
      text: '-$12.00',
      side: 'CR',
      tone: 'neg',
      creditNormal: false,
    });
  });

  it('handles zero and unknown account types cleanly', () => {
    expect(formatSplitDisplay('0', 'Income', usd)).toEqual({
      text: '$0.00',
      side: 'DR',
      tone: 'neutral',
      creditNormal: true,
    });
    expect(formatSplitDisplay('-10', undefined, usd)).toEqual({
      text: '-$10.00',
      side: 'CR',
      tone: 'neg',
      creditNormal: false,
    });
  });
});
