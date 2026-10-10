import type { Component } from 'vue';

export type WidgetStatus = 'loading' | 'success' | 'error';

export interface WidgetDefinition {
  id: string;
  title: string;
  component: Component;
  // Placement in the 5x8 grid of App.vue (col-start / col-span / row-start / row-span)
  gridClass: string;
}
