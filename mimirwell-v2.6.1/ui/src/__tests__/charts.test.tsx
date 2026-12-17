import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import { DonutChart } from '../components/Charts';

describe('DonutChart', () => {
  const fmtUsd = (n: number) => `$${n.toFixed(0)}`;

  it('renders empty state when all slice values are zero', () => {
    render(<DonutChart slices={[{ label: 'Food', value: 0 }]} fmtUsd={fmtUsd} />);
    expect(screen.getByText('No chart values yet.')).toBeTruthy();
  });

  it('renders slices and fires onSliceClick', () => {
    const onSliceClick = vi.fn();
    render(
      <DonutChart
        slices={[
          { label: 'Housing', value: 2000 },
          { label: 'Groceries', value: 500 },
        ]}
        centerLabel="Total"
        centerValue="$2,500"
        fmtUsd={fmtUsd}
        onSliceClick={onSliceClick}
      />,
    );
    expect(screen.getByText('Total')).toBeTruthy();
    expect(screen.getByText('$2,500')).toBeTruthy();
    const housingLabel = screen.getByText('Housing');
    fireEvent.click(housingLabel);
    expect(onSliceClick).toHaveBeenCalledWith(
      expect.objectContaining({ label: 'Housing', value: 2000 }),
    );
  });
});
