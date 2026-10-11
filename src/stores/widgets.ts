import { defineStore } from 'pinia';
import { computed, ref } from 'vue';
import { WIDGETS } from '../widgets/registry';
import { findSlot, isValidLayout, type Layout, type Limits } from '../widgets/layout';

const LOCAL_STORAGE_KEY = 'nexus-desk-widgets-config';

const LIMITS: Limits = Object.fromEntries(WIDGETS.map((widget) => [widget.id, widget.limits]));
const defaultLayout = (): Layout =>
  Object.fromEntries(WIDGETS.map((widget) => [widget.id, { ...widget.defaultRect }]));

interface SavedConfig {
  disabled: string[];
  layout: Layout;
}

// Display preferences, kept per machine on purpose (not part of the synced data)
const loadConfig = (): SavedConfig => {
  let saved: Partial<SavedConfig> | null = null;
  try {
    saved = JSON.parse(localStorage.getItem(LOCAL_STORAGE_KEY) ?? 'null');
  } catch {
    saved = null;
  }

  const disabled = Array.isArray(saved?.disabled)
    ? saved.disabled.filter((id) => WIDGETS.some((widget) => widget.id === id))
    : [];

  // A widget added since the last save takes its default place; anything incoherent
  // (overlap after such an addition, edited storage) falls back to the default layout
  const layout = { ...defaultLayout(), ...(typeof saved?.layout === 'object' ? saved.layout : null) };
  const visible = Object.fromEntries(Object.entries(layout).filter(([id]) => !disabled.includes(id)));
  const known = Object.keys(layout).every((id) => LIMITS[id] !== undefined);
  return { disabled, layout: known && isValidLayout(visible, LIMITS) ? layout : defaultLayout() };
};

export const useWidgetStore = defineStore('widgets', () => {
  const config = loadConfig();
  const disabledIds = ref<string[]>(config.disabled);
  // Place of every widget, hidden ones included so they can come back where they were
  const layout = ref<Layout>(config.layout);
  const isEditingLayout = ref(false);

  const persist = () => {
    localStorage.setItem(
      LOCAL_STORAGE_KEY,
      JSON.stringify({ disabled: disabledIds.value, layout: layout.value }),
    );
  };

  const isEnabled = (id: string) => !disabledIds.value.includes(id);

  const enabledWidgets = computed(() => WIDGETS.filter((widget) => isEnabled(widget.id)));

  /** Places of the widgets currently displayed. */
  const visibleLayout = computed<Layout>(() =>
    Object.fromEntries(enabledWidgets.value.map((widget) => [widget.id, layout.value[widget.id]])),
  );

  /** Applies the result of a move, a swap or a resize computed by widgets/layout.ts. */
  const applyLayout = (next: Layout) => {
    layout.value = { ...layout.value, ...next };
    persist();
  };

  const resetLayout = () => {
    disabledIds.value = [];
    layout.value = defaultLayout();
    persist();
  };

  /** Shows or hides a widget. Returns false when there is no room left to show it. */
  const setEnabled = (id: string, enabled: boolean): boolean => {
    if (enabled === isEnabled(id)) return true;
    if (enabled) {
      const slot = findSlot(layout.value[id], LIMITS[id], visibleLayout.value);
      if (!slot) return false;
      layout.value = { ...layout.value, [id]: slot };
    }
    disabledIds.value = enabled
      ? disabledIds.value.filter((disabledId) => disabledId !== id)
      : [...disabledIds.value, id];
    persist();
    return true;
  };

  return {
    widgets: WIDGETS,
    limits: LIMITS,
    enabledWidgets,
    visibleLayout,
    isEditingLayout,
    isEnabled,
    setEnabled,
    applyLayout,
    resetLayout,
  };
});
