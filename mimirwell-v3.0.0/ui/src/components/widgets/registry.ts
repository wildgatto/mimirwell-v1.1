import type { DashboardWidgetRecord } from '../../api';
import type { WidgetCategory, WidgetSpec } from './types';

const _registry = new Map<string, WidgetSpec>();

export function registerWidget(spec: WidgetSpec): void {
  _registry.set(spec.type, spec);
}

export function registerWidgets(specs: WidgetSpec[]): void {
  for (const spec of specs) {
    _registry.set(spec.type, spec);
  }
}

export function getWidgetSpec(type: string): WidgetSpec | undefined {
  return _registry.get(type);
}

export function getAllWidgetSpecs(): WidgetSpec[] {
  return Array.from(_registry.values());
}

export function getWidgetsByCategory(category: WidgetCategory | 'all'): WidgetSpec[] {
  const all = getAllWidgetSpecs();
  if (category === 'all') return all;
  return all.filter((w) => w.category === category);
}

export function filterWidgetCatalog(
  specs: WidgetSpec[],
  query: string,
  category: WidgetCategory | 'all',
): WidgetSpec[] {
  const q = query.trim().toLowerCase();
  return specs.filter((spec) => {
    if (category !== 'all' && spec.category !== category) return false;
    if (!q) return true;
    return (
      spec.label.toLowerCase().includes(q) ||
      spec.description.toLowerCase().includes(q) ||
      spec.type.toLowerCase().includes(q) ||
      spec.category.toLowerCase().includes(q)
    );
  });
}

/**
 * Safely parse a widget's config_json string and merge it over the spec's defaultConfig.
 * Invalid JSON or non-object payloads gracefully fall back to defaults.
 */
export function parseWidgetConfig(
  configJson: string | null | undefined,
  defaults: Record<string, any> = {},
): Record<string, any> {
  if (!configJson) return { ...defaults };
  try {
    const parsed = JSON.parse(configJson);
    if (parsed && typeof parsed === 'object' && !Array.isArray(parsed)) {
      return { ...defaults, ...parsed };
    }
    return { ...defaults };
  } catch {
    return { ...defaults };
  }
}

/**
 * Reorder a widget list by moving the item at fromIdx to toIdx and reassigning
 * sequential sort_order values (0..n-1). Returns a new array without mutating input.
 */
export function reorderWidgets(
  widgets: DashboardWidgetRecord[],
  fromIdx: number,
  toIdx: number,
): DashboardWidgetRecord[] {
  if (
    fromIdx < 0 ||
    toIdx < 0 ||
    fromIdx >= widgets.length ||
    toIdx >= widgets.length ||
    fromIdx === toIdx
  ) {
    return widgets.map((w, i) => ({ ...w, sort_order: i }));
  }
  const copy = [...widgets];
  const [moved] = copy.splice(fromIdx, 1);
  copy.splice(toIdx, 0, moved);
  return copy.map((w, i) => ({ ...w, sort_order: i }));
}

export const WIDGET_REGISTRY = _registry;
