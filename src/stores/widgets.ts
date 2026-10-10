import { defineStore } from 'pinia';
import { computed, ref } from 'vue';
import { WIDGETS } from '../widgets/registry';

const LOCAL_STORAGE_KEY = 'nexus-desk-widgets-config';

// Display preference, kept per machine on purpose (not part of the synced data)
const loadDisabledIds = (): string[] => {
  try {
    const saved = JSON.parse(localStorage.getItem(LOCAL_STORAGE_KEY) ?? 'null');
    return Array.isArray(saved?.disabled) ? saved.disabled : [];
  } catch {
    return [];
  }
};

export const useWidgetStore = defineStore('widgets', () => {
  const disabledIds = ref<string[]>(loadDisabledIds());

  const isEnabled = (id: string) => !disabledIds.value.includes(id);

  const enabledWidgets = computed(() => WIDGETS.filter((widget) => isEnabled(widget.id)));

  const setEnabled = (id: string, enabled: boolean) => {
    disabledIds.value = enabled
      ? disabledIds.value.filter((disabledId) => disabledId !== id)
      : [...disabledIds.value.filter((disabledId) => disabledId !== id), id];
    localStorage.setItem(LOCAL_STORAGE_KEY, JSON.stringify({ disabled: disabledIds.value }));
  };

  return {
    widgets: WIDGETS,
    enabledWidgets,
    isEnabled,
    setEnabled,
  };
});
