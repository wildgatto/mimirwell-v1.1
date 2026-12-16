import React, { useEffect, useMemo, useRef, useState } from 'react';
import { AccountTreeNode, fmtUsd } from '../api';

export function SearchableAccountCombobox({
  nodes,
  value,
  onChange,
  placeholder = 'Search account path or type...',
  allowEmpty = false,
  emptyLabel = '(None / Unlinked)',
  filterFn,
  ariaLabel = 'Select account',
}: {
  nodes: AccountTreeNode[];
  value: string;
  onChange: (accountId: string) => void;
  placeholder?: string;
  allowEmpty?: boolean;
  emptyLabel?: string;
  filterFn?: (node: AccountTreeNode) => boolean;
  ariaLabel?: string;
}) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState('');
  const [activeIdx, setActiveIdx] = useState(0);
  const wrapRef = useRef<HTMLDivElement>(null);

  const selected = useMemo(
    () => nodes.find((n) => n.account.id === value) ?? null,
    [nodes, value],
  );

  const options = useMemo(() => {
    const base = filterFn ? nodes.filter(filterFn) : nodes;
    const q = query.trim().toLowerCase();
    const filtered = q
      ? base.filter(
          (n) =>
            n.full_path.toLowerCase().includes(q) ||
            n.account.name.toLowerCase().includes(q) ||
            n.account.account_type.toLowerCase().includes(q) ||
            n.account.currency.toLowerCase().includes(q),
        )
      : base;
    return filtered.slice(0, 500);
  }, [nodes, filterFn, query]);

  useEffect(() => {
    const onDocClick = (e: MouseEvent) => {
      if (wrapRef.current && !wrapRef.current.contains(e.target as Node)) {
        setOpen(false);
        setQuery('');
      }
    };
    document.addEventListener('mousedown', onDocClick);
    return () => document.removeEventListener('mousedown', onDocClick);
  }, []);

  const totalCount = (allowEmpty ? 1 : 0) + options.length;

  const commitIdx = (idx: number) => {
    if (allowEmpty && idx === 0) {
      onChange('');
    } else {
      const target = options[allowEmpty ? idx - 1 : idx];
      if (target) onChange(target.account.id);
    }
    setOpen(false);
    setQuery('');
  };

  return (
    <div ref={wrapRef} className="combobox-wrap">
      <input
        type="text"
        role="combobox"
        aria-label={ariaLabel}
        aria-expanded={open}
        aria-autocomplete="list"
        value={open ? query : (selected ? `${selected.full_path} (${selected.account.account_type})` : (value === '' && allowEmpty ? emptyLabel : ''))}
        title={
          selected
            ? `${selected.full_path} (${selected.account.account_type}) — ${fmtUsd(selected.rolled_up_balance)}`
            : (value === '' && allowEmpty ? emptyLabel : undefined)
        }
        placeholder={selected ? selected.full_path : placeholder}
        onFocus={() => {
          setOpen(true);
          setQuery('');
          setActiveIdx(0);
        }}
        onChange={(e) => {
          setOpen(true);
          setQuery(e.target.value);
          setActiveIdx(0);
        }}
        onKeyDown={(e) => {
          if (!open && (e.key === 'ArrowDown' || e.key === 'Enter')) {
            setOpen(true);
            e.preventDefault();
            return;
          }
          if (!open) return;
          if (e.key === 'ArrowDown') {
            e.preventDefault();
            setActiveIdx((prev) => Math.min(Math.max(0, totalCount - 1), prev + 1));
          } else if (e.key === 'ArrowUp') {
            e.preventDefault();
            setActiveIdx((prev) => Math.max(0, prev - 1));
          } else if (e.key === 'Enter') {
            e.preventDefault();
            commitIdx(activeIdx);
          } else if (e.key === 'Escape') {
            setOpen(false);
            setQuery('');
          }
        }}
        style={{ width: '100%' }}
      />
      {open && (
        <div className="combobox-list" role="listbox">
          {allowEmpty && (
            <button
              type="button"
              role="option"
              aria-selected={value === ''}
              title={emptyLabel}
              className={`combobox-opt ${activeIdx === 0 ? 'active' : ''}`}
              onMouseDown={(e) => {
                e.preventDefault();
                commitIdx(0);
              }}
            >
              <span>{emptyLabel}</span>
            </button>
          )}
          {options.length === 0 && !allowEmpty && (
            <div style={{ padding: 8, fontSize: 12, color: 'var(--muted)' }}>No matching accounts</div>
          )}
          {options.map((n, i) => {
            const listIdx = allowEmpty ? i + 1 : i;
            const fullLabel = `${n.full_path} (${n.account.account_type}) — ${fmtUsd(n.rolled_up_balance)}`;
            return (
              <button
                key={n.account.id}
                type="button"
                role="option"
                aria-selected={n.account.id === value}
                title={fullLabel}
                className={`combobox-opt ${activeIdx === listIdx ? 'active' : ''}`}
                onMouseDown={(e) => {
                  e.preventDefault();
                  commitIdx(listIdx);
                }}
              >
                <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                  {n.full_path}{' '}
                  <span style={{ color: 'var(--muted)', fontSize: 11 }}>({n.account.account_type})</span>
                </span>
                <span className="tabular" style={{ fontSize: 11, color: 'var(--muted)', flexShrink: 0 }}>
                  {fmtUsd(n.rolled_up_balance)}
                </span>
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
}
