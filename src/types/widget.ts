import type { Component } from 'vue';
import type { Rect, SizeLimits } from '../widgets/layout';

export type WidgetStatus = 'loading' | 'success' | 'error';

export interface WidgetDefinition {
  id: string;
  title: string;
  component: Component;
  // Place of the widget until the user rearranges the grid, in cells of the widget area
  defaultRect: Rect;
  // Sizes the widget can be resized to: below the minimum its content no longer fits
  limits: SizeLimits;
}
