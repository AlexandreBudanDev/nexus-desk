import { defineStore } from 'pinia';
import { ref, watch } from 'vue';
import type { WidgetDefinition, WidgetConfig } from '../types/widget';

export const useWidgetStore = defineStore('widgets', () => {
  const LOCAL_STORAGE_KEY = 'nexus-desk-widgets-config';

  // State
  const availableWidgets = ref<WidgetDefinition[]>([]);
  const widgetConfigs = ref<WidgetConfig[]>([]);

  // Initialize from local storage if available
  const savedData = localStorage.getItem(LOCAL_STORAGE_KEY);
  if (savedData) {
    try {
      widgetConfigs.value = JSON.parse(savedData);
    } catch (e) {
      console.error('Failed to parse widget configurations from local storage', e);
    }
  }

  // Watch for changes and persist
  watch(
    widgetConfigs,
    (newConfigs) => {
      localStorage.setItem(LOCAL_STORAGE_KEY, JSON.stringify(newConfigs));
    },
    { deep: true }
  );

  // Actions
  const registerWidget = (widget: WidgetDefinition) => {
    if (!availableWidgets.value.find(w => w.id === widget.id)) {
      availableWidgets.value.push(widget);
      
      // If no config exists for this widget, create a default one
      if (!widgetConfigs.value.find(c => c.id === widget.id)) {
        widgetConfigs.value.push({
          id: widget.id,
          order: widgetConfigs.value.length,
          settings: {}
        });
      }
    }
  };

  const toggleWidget = (id: string, enabled: boolean) => {
    const widget = availableWidgets.value.find(w => w.id === id);
    if (widget) {
      widget.enabled = enabled;
      // also optionally save this in a config if we want enabled state to be persistent
      // usually `WidgetDefinition.enabled` might be overridden by config in a real app, 
      // but let's just update the config setting for persistence.
      const config = widgetConfigs.value.find(c => c.id === id);
      if (config) {
        if (!config.settings) config.settings = {};
        config.settings.enabled = enabled;
      }
    }
  };

  const updateWidgetOrder = (newOrder: string[]) => {
    newOrder.forEach((id, index) => {
      const config = widgetConfigs.value.find(c => c.id === id);
      if (config) {
        config.order = index;
      }
    });
  };

  return {
    availableWidgets,
    widgetConfigs,
    registerWidget,
    toggleWidget,
    updateWidgetOrder
  };
});
