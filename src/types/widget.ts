export type WidgetStatus = 'loading' | 'success' | 'error';

export interface WidgetDefinition {
  id: string;
  title: string;
  icon: string;
  refreshInterval: number; // in seconds
  enabled: boolean;
}

export interface WidgetConfig {
  id: string;
  order: number;
  settings?: Record<string, any>;
}
