import { LEGACY_WIDGET_SPECS } from './legacyWidgets';
import { PHASE1_WIDGET_SPECS } from './phase1Widgets';
import { PHASE2_WIDGET_SPECS } from './phase2Widgets';
import { PHASE3_WIDGET_SPECS } from './phase3Widgets';
import { PHASE4_WIDGET_SPECS } from './phase4Widgets';
import { registerWidgets } from './registry';

registerWidgets(LEGACY_WIDGET_SPECS);
registerWidgets(PHASE1_WIDGET_SPECS);
registerWidgets(PHASE2_WIDGET_SPECS);
registerWidgets(PHASE3_WIDGET_SPECS);
registerWidgets(PHASE4_WIDGET_SPECS);

export {
  WIDGET_REGISTRY,
  filterWidgetCatalog,
  getAllWidgetSpecs,
  getWidgetSpec,
  getWidgetsByCategory,
  parseWidgetConfig,
  reorderWidgets,
} from './registry';
export { WidgetCard } from './WidgetCard';
export { WidgetCatalogDrawer } from './WidgetCatalogDrawer';
export type {
  ConfigFieldSchema,
  WidgetCategory,
  WidgetRenderProps,
  WidgetSpec,
} from './types';
export { WIDGET_CATEGORY_LABELS } from './types';
