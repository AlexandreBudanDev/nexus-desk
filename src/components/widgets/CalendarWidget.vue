<script setup lang="ts">
import { ref, computed, watch, onMounted, onUnmounted } from 'vue';
import WidgetCard from './WidgetCard.vue';
import CalendarConnectionsModal from './CalendarConnectionsModal.vue';
import { Calendar as CalendarIcon, Settings2, RefreshCw, MapPin, TriangleAlert } from 'lucide-vue-next';
import { calendarApi, type CalendarEvent, type CalendarInfo } from '../../api/calendar';
import type { WidgetStatus } from '../../types/widget';

const CLOCK_INTERVAL_MS = 30_000;
const REFRESH_INTERVAL_MS = 15 * 60_000;

const calendars = ref<CalendarInfo[]>([]);
const events = ref<CalendarEvent[]>([]);
const status = ref<WidgetStatus>('loading');
const isModalOpen = ref(false);
const isRefreshing = ref(false);

// Refreshed periodically: drives the past / ongoing states and the midnight rollover
const now = ref(new Date());
let clockTimer: ReturnType<typeof setInterval>;
let refreshTimer: ReturnType<typeof setInterval>;

const todayKey = computed(() => {
  const d = now.value;
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
});
const todayDate = computed(() => now.value.getDate());
const todayMonth = computed(() => now.value.toLocaleDateString('fr-FR', { month: 'long' }));
const todayDayName = computed(() => now.value.toLocaleDateString('fr-FR', { weekday: 'long' }));

const failedCalendars = computed(() => calendars.value.filter((calendar) => calendar.lastError));

const allDayEvents = computed(() => events.value.filter((event) => event.allDay));
const timedEvents = computed(() => events.value.filter((event) => !event.allDay));

const summary = computed(() => {
  const count = events.value.length;
  return count === 1 ? '1 événement' : `${count} événements`;
});

const typeLabel = (event: CalendarEvent) => event.category ?? event.calendarName;
const typeTitle = (event: CalendarEvent) =>
  event.category ? `${event.calendarName} · ${event.category}` : event.calendarName;

const formatTime = (ms: number) =>
  new Date(ms).toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' });

const isSameDay = (ms: number) => new Date(ms).toDateString() === now.value.toDateString();

// An event that started before today, or ends after it, shows dots instead of that time
const startLabel = (event: CalendarEvent) => (isSameDay(event.start) ? formatTime(event.start) : '···');
const endLabel = (event: CalendarEvent) => {
  if (event.end === event.start) return '';
  const endsAtMidnight = event.end === new Date(event.end).setHours(0, 0, 0, 0);
  return isSameDay(event.end) || endsAtMidnight ? formatTime(event.end) : '···';
};

const eventState = (event: CalendarEvent): 'past' | 'ongoing' | 'upcoming' => {
  if (event.allDay) return 'upcoming';
  const current = now.value.getTime();
  if (event.start <= current && current < event.end) return 'ongoing';
  return event.start < current ? 'past' : 'upcoming';
};

const loadEvents = async () => {
  events.value = await calendarApi.events(todayKey.value);
};

const load = async () => {
  calendars.value = await calendarApi.list();
  await loadEvents();
};

const refresh = async () => {
  if (isRefreshing.value || calendars.value.length === 0) return;
  isRefreshing.value = true;
  try {
    calendars.value = await calendarApi.refresh();
    await loadEvents();
  } catch (e) {
    console.warn('Calendar refresh failed:', e);
  } finally {
    isRefreshing.value = false;
  }
};

const onConnectionsChanged = async () => {
  try {
    await load();
  } catch (e) {
    console.warn('Calendar reload failed:', e);
  }
};

watch(todayKey, () => {
  loadEvents().catch((e) => console.warn('Calendar events failed:', e));
});

onMounted(async () => {
  clockTimer = setInterval(() => {
    now.value = new Date();
  }, CLOCK_INTERVAL_MS);
  refreshTimer = setInterval(refresh, REFRESH_INTERVAL_MS);

  try {
    // Cached events first, so the widget is filled before the network answers
    await load();
    status.value = 'success';
  } catch (e) {
    console.warn('Calendar load failed:', e);
    status.value = 'error';
    return;
  }
  refresh();
});

onUnmounted(() => {
  clearInterval(clockTimer);
  clearInterval(refreshTimer);
});
</script>

<template>
  <WidgetCard title="Calendrier" :status="status">
    <template #header-actions>
      <div class="flex gap-2 items-center">
        <span
          v-if="failedCalendars.length > 0"
          :title="`Synchronisation échouée : ${failedCalendars.map((c) => c.name).join(', ')}`"
        >
          <TriangleAlert class="w-4 h-4 text-amber-500" />
        </span>
        <button
          v-if="calendars.length > 0"
          @click="refresh"
          :disabled="isRefreshing"
          class="p-1 rounded-md hover:bg-black/10 dark:hover:bg-white/10 transition-colors focus:outline-none disabled:cursor-wait"
          title="Actualiser"
        >
          <RefreshCw :class="['w-4 h-4 text-slate-500 dark:text-slate-400', isRefreshing ? 'animate-spin' : '']" />
        </button>
        <button
          @click="isModalOpen = true"
          class="p-1 rounded-md hover:bg-black/10 dark:hover:bg-white/10 transition-colors focus:outline-none"
          title="Gérer les calendriers"
        >
          <Settings2 class="w-4 h-4 text-slate-500 dark:text-slate-400" />
        </button>
      </div>
    </template>

    <div class="flex flex-col h-full min-h-0">
      <!-- Today -->
      <div class="flex items-center gap-3 mb-3 flex-shrink-0">
        <div class="flex items-center justify-center w-12 h-12 rounded-2xl bg-white/40 dark:bg-black/30 border border-white/40 dark:border-white/10 shadow-sm backdrop-blur-md">
          <span class="text-2xl font-bold text-slate-800 dark:text-white leading-none tracking-tighter">{{ todayDate }}</span>
        </div>
        <div class="flex flex-col min-w-0">
          <span class="text-base font-semibold text-slate-800 dark:text-white capitalize leading-tight">{{ todayDayName }}</span>
          <span class="text-sm text-slate-500 dark:text-slate-400 capitalize">{{ todayMonth }}</span>
        </div>
      </div>

      <div class="flex-grow min-h-0 overflow-y-auto custom-scrollbar -mx-2 px-2">
        <!-- No calendar connected -->
        <div v-if="calendars.length === 0" class="h-full flex flex-col items-center justify-center text-center space-y-3 opacity-80">
          <CalendarIcon class="w-8 h-8 text-slate-400" stroke-width="1.5" />
          <p class="text-sm text-slate-600 dark:text-slate-400 font-medium">Aucun agenda connecté</p>
          <button @click="isModalOpen = true" class="text-xs font-medium text-slate-700 dark:text-slate-200 bg-black/5 dark:bg-white/10 px-4 py-2 rounded-full hover:bg-black/10 dark:hover:bg-white/20 transition-colors">
            Connecter un calendrier
          </button>
        </div>

        <!-- Nothing today -->
        <div v-else-if="events.length === 0" class="h-full flex flex-col items-center justify-center text-center space-y-2 opacity-80">
          <CalendarIcon class="w-8 h-8 text-slate-400" stroke-width="1.5" />
          <p class="text-sm text-slate-600 dark:text-slate-400 font-medium">Rien de prévu aujourd'hui</p>
        </div>

        <!-- Events of the day -->
        <div v-else class="space-y-2 pb-1">
          <h4 class="text-[10px] font-bold uppercase tracking-widest text-slate-400 dark:text-slate-500">{{ summary }}</h4>

          <!-- All-day events: one compact line each -->
          <ul v-if="allDayEvents.length > 0" class="space-y-1">
            <li
              v-for="event in allDayEvents"
              :key="event.id"
              class="flex items-center gap-2 px-2.5 py-1.5 rounded-lg text-xs font-medium"
              :style="{ backgroundColor: `${event.color}26` }"
              :title="`${event.title} · ${typeTitle(event)} · toute la journée`"
            >
              <span class="w-1.5 h-1.5 rounded-full shrink-0" :style="{ backgroundColor: event.color }"></span>
              <span class="truncate text-slate-800 dark:text-slate-100">{{ event.title }}</span>
              <span class="ml-auto shrink-0 text-[10px] font-semibold" :style="{ color: event.color }">{{ typeLabel(event) }}</span>
            </li>
          </ul>

          <!-- Timed events -->
          <ul class="space-y-2">
            <li
              v-for="event in timedEvents"
              :key="event.id"
              :class="[
                'flex gap-2.5 p-2.5 rounded-xl border bg-white/20 dark:bg-white/5 backdrop-blur-md shadow-sm transition-all',
                eventState(event) === 'past' ? 'opacity-50 border-white/10 dark:border-white/5' : 'border-white/20 dark:border-white/5',
                eventState(event) === 'ongoing' ? 'theme-event-ongoing' : ''
              ]"
            >
              <!-- Calendar color -->
              <span class="w-1 rounded-full shrink-0" :style="{ backgroundColor: event.color }"></span>

              <!-- Time -->
              <div class="w-9 shrink-0 leading-tight pt-0.5">
                <div class="text-xs font-bold text-slate-700 dark:text-slate-200 tabular-nums">{{ startLabel(event) }}</div>
                <div v-if="endLabel(event)" class="text-[10px] text-slate-500 dark:text-slate-400 tabular-nums">{{ endLabel(event) }}</div>
              </div>

              <!-- Title, type, place -->
              <div class="min-w-0 flex-grow">
                <div class="text-sm font-medium text-slate-800 dark:text-slate-100 leading-snug break-words">{{ event.title }}</div>
                <div class="flex flex-wrap items-center gap-x-2 gap-y-0.5 mt-1">
                  <span
                    class="inline-flex items-center max-w-full text-[10px] font-semibold px-1.5 py-0.5 rounded-md"
                    :style="{ backgroundColor: `${event.color}26`, color: event.color }"
                    :title="typeTitle(event)"
                  >
                    <span class="truncate">{{ typeLabel(event) }}</span>
                  </span>
                  <span v-if="eventState(event) === 'ongoing'" class="text-[10px] font-semibold theme-accent-text">En cours</span>
                  <span v-if="event.location" class="inline-flex items-center gap-0.5 min-w-0 text-[10px] text-slate-500 dark:text-slate-400">
                    <MapPin class="w-3 h-3 shrink-0" />
                    <span class="truncate">{{ event.location }}</span>
                  </span>
                </div>
              </div>
            </li>
          </ul>
        </div>
      </div>
    </div>

    <CalendarConnectionsModal
      v-if="isModalOpen"
      :calendars="calendars"
      @close="isModalOpen = false"
      @changed="onConnectionsChanged"
    />
  </WidgetCard>
</template>
