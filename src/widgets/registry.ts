import type { WidgetDefinition } from '../types/widget';
import MemoWidget from '../components/widgets/MemoWidget.vue';
import TodoWidget from '../components/widgets/TodoWidget.vue';
import CalendarWidget from '../components/widgets/CalendarWidget.vue';
import MailWidget from '../components/widgets/MailWidget.vue';
import AiWidget from '../components/widgets/AiWidget.vue';

// Single place where widgets are declared. The widget area is 5 columns by 7 rows
// (see widgets/layout.ts); by default columns 1-3 of the last four rows are free.
export const WIDGETS: WidgetDefinition[] = [
  {
    id: 'memo',
    title: 'Mémos rapides',
    component: MemoWidget,
    defaultRect: { x: 0, y: 0, w: 1, h: 3 },
    limits: { minW: 1, minH: 2, maxW: 3, maxH: 7 },
  },
  {
    id: 'calendar',
    title: 'Calendrier',
    component: CalendarWidget,
    defaultRect: { x: 0, y: 3, w: 1, h: 4 },
    limits: { minW: 1, minH: 3, maxW: 2, maxH: 7 },
  },
  {
    id: 'ai',
    title: 'Assistant IA',
    component: AiWidget,
    defaultRect: { x: 1, y: 0, w: 3, h: 3 },
    // Three rows at least: the model menu opens inside the card
    limits: { minW: 2, minH: 3, maxW: 5, maxH: 7 },
  },
  {
    id: 'todo',
    title: 'Tâches du jour',
    component: TodoWidget,
    defaultRect: { x: 4, y: 0, w: 1, h: 3 },
    limits: { minW: 1, minH: 3, maxW: 2, maxH: 7 },
  },
  {
    id: 'mail',
    title: 'Boîte de réception',
    component: MailWidget,
    defaultRect: { x: 4, y: 3, w: 1, h: 4 },
    limits: { minW: 1, minH: 3, maxW: 3, maxH: 7 },
  },
];
