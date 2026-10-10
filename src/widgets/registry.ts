import type { WidgetDefinition } from '../types/widget';
import MemoWidget from '../components/widgets/MemoWidget.vue';
import TodoWidget from '../components/widgets/TodoWidget.vue';
import CalendarWidget from '../components/widgets/CalendarWidget.vue';
import MailWidget from '../components/widgets/MailWidget.vue';
import AiWidget from '../components/widgets/AiWidget.vue';

// Single place where widgets are declared. Columns 2-4, rows 5-8 are still free.
export const WIDGETS: WidgetDefinition[] = [
  {
    id: 'memo',
    title: 'Mémos rapides',
    component: MemoWidget,
    gridClass: 'col-start-1 col-span-1 row-start-2 row-span-3',
  },
  {
    id: 'calendar',
    title: 'Calendrier',
    component: CalendarWidget,
    gridClass: 'col-start-1 col-span-1 row-start-5 row-span-4',
  },
  {
    id: 'ai',
    title: 'Assistant IA',
    component: AiWidget,
    gridClass: 'col-start-2 col-span-3 row-start-2 row-span-3',
  },
  {
    id: 'todo',
    title: 'Tâches du jour',
    component: TodoWidget,
    gridClass: 'col-start-5 col-span-1 row-start-2 row-span-3',
  },
  {
    id: 'mail',
    title: 'Boîte de réception',
    component: MailWidget,
    gridClass: 'col-start-5 col-span-1 row-start-5 row-span-4',
  },
];
