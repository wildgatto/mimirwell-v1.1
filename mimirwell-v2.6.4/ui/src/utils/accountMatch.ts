import type { AccountTreeNode, CsvPreview, OfxAccountMetadata } from '../api';

const STOPWORDS = new Set([
  'history', 'for', 'account', 'statement', 'transactions', 'transaction',
  'export', 'activity', 'download', 'data', 'report', 'csv', 'ofx', 'qfx',
  'qif', 'pdf', 'the', 'and', 'bank', 'card', 'acct',
]);

/**
 * Scores accounts in `tree` against statement metadata, file path, and optional
 * CSV preview rows to automatically select the best matching Target Account.
 */
export function autoMatchTargetAccount(
  meta: OfxAccountMetadata | null,
  filePath: string,
  tree: AccountTreeNode[],
  csvPrev?: CsvPreview | null,
): string | null {
  if (tree.length === 0) return null;

  const baseName = filePath.split(/[\\/]/).pop()?.replace(/\.[^.]+$/, '') ?? '';
  const combinedHint = `${meta?.suggested_name ?? ''} ${meta?.org ?? ''} ${baseName} ${csvPrev?.detected_preset ?? ''}`;

  // Extract account number tokens (4+ chars with at least 3 digits, e.g. Z35662034, 7766)
  const acctTokens = new Set<string>();
  const addAcctToken = (raw: string) => {
    const clean = raw.replace(/[^a-zA-Z0-9]/g, '').toLowerCase();
    if (clean.length >= 4 && (clean.match(/\d/g)?.length ?? 0) >= 3) {
      acctTokens.add(clean);
      acctTokens.add(clean.slice(-4));
    }
  };

  if (meta?.acct_id_masked) addAcctToken(meta.acct_id_masked);
  for (const m of combinedHint.matchAll(/[a-zA-Z0-9]{4,}/g)) {
    addAcctToken(m[0]);
  }
  if (csvPrev && csvPrev.headers.length > 0 && csvPrev.sample_rows.length > 0) {
    const acctColIdx = csvPrev.headers.findIndex((h) => /^account(\s*(number|#|id|name))?$/i.test(h.trim()));
    if (acctColIdx >= 0) {
      for (const row of csvPrev.sample_rows.slice(0, 3)) {
        const val = row[acctColIdx];
        if (val) addAcctToken(val);
      }
    }
  }

  // Meaningful name words
  const words = combinedHint
    .toLowerCase()
    .split(/[^a-z0-9]+/)
    .filter((w) => w.length >= 3 && !STOPWORDS.has(w) && !/^\d+$/.test(w));

  const orgWords = (meta?.org ?? '')
    .toLowerCase()
    .split(/[^a-z0-9]+/)
    .filter((w) => w.length >= 3 && !STOPWORDS.has(w));
  if (orgWords.includes('gwrs') && !orgWords.includes('empower')) {
    orgWords.push('empower');
  }

  const presetWords = (csvPrev?.detected_preset ?? '')
    .toLowerCase()
    .split(/[^a-z0-9]+/)
    .filter((w) => w.length >= 3 && !STOPWORDS.has(w));

  let bestId: string | null = null;
  let bestScore = -Infinity;

  for (const node of tree) {
    const acct = node.account;
    if (acct.closed) continue;
    const nameLower = acct.name.toLowerCase();
    const pathLower = node.full_path.toLowerCase();
    let score = 0;

    if (meta?.suggested_name && nameLower === meta.suggested_name.toLowerCase()) {
      score += 1000;
    }

    // Account number / last-4 match
    let matchedToken = false;
    for (const tok of acctTokens) {
      if (tok.length > 4 && (nameLower.includes(tok) || pathLower.includes(tok))) {
        score += 600;
        matchedToken = true;
      } else if (tok.length === 4) {
        const re = new RegExp(`(^|[^0-9])${tok}($|[^0-9])`);
        if (re.test(nameLower) || re.test(pathLower)) {
          score += 450;
          matchedToken = true;
        }
      }
    }

    // Institution / preset match
    for (const ow of [...orgWords, ...presetWords]) {
      if (nameLower.includes(ow)) score += 120;
      else if (pathLower.includes(ow)) score += 80;
    }

    // Word overlap
    for (const w of words) {
      if (nameLower.includes(w)) score += 60;
      else if (pathLower.includes(w)) score += 35;
    }

    // Account type & category alignment
    if (meta?.account_type) {
      if (acct.account_type === meta.account_type) score += 40;
      else if (acct.account_type === 'Income' || acct.account_type === 'Expense' || acct.account_type === 'Equity') score -= 200;
      else score -= 60;
    } else if (acct.account_type === 'Income' || acct.account_type === 'Expense' || acct.account_type === 'Equity') {
      score -= 150;
    }

    if (meta?.asset_category && acct.asset_category.toLowerCase() === meta.asset_category.toLowerCase()) {
      score += 30;
    }

    // Prefer leaf accounts over root category placeholders
    if (!node.has_children) score += 25;
    if (node.depth === 0) score -= 200;

    if (score > bestScore && (matchedToken || score >= 80)) {
      bestScore = score;
      bestId = acct.id;
    }
  }

  return bestId;
}
