<script setup lang="ts">
import { ref, onMounted, computed, watch } from 'vue';
import WidgetCard from './WidgetCard.vue';
import { Calendar as CalendarIcon, Settings2, Link as LinkIcon } from 'lucide-vue-next';

interface CalendarEvent {
  id: string;
  title: string;
  time: string;
  color: string;
}

const calendarUrl = ref('');
const isEditingConfig = ref(false);
const STORAGE_KEY = 'nexus-desk-calendar-url';

// Mock events to illustrate the UI. 
// In the future (V2), Tauri HTTP client will fetch the .ics from `calendarUrl` and parse it here.
const events = ref<CalendarEvent[]>([
  { id: '1', title: 'Daily Standup', time: '10:00', color: 'bg-blue-500' },
  { id: '2', title: 'Revue de Design UI', time: '14:30', color: 'bg-purple-500' },
]);

onMounted(() => {
  const savedUrl = localStorage.getItem(STORAGE_KEY);
  if (savedUrl) {
    calendarUrl.value = savedUrl;
  }
});

watch(calendarUrl, (newUrl) => {
  localStorage.setItem(STORAGE_KEY, newUrl);
});

const todayDate = computed(() => {
  const now = new Date();
  return now.getDate();
});

const todayMonth = computed(() => {
  const now = new Date();
  return now.toLocaleDateString('fr-FR', { month: 'long' });
});

const todayDayName = computed(() => {
  const now = new Date();
  return now.toLocaleDateString('fr-FR', { weekday: 'long' });
});

const saveConfig = () => {
  isEditingConfig.value = false;
  // TODO: Trigger Tauri HTTP request to fetch and parse the .ics file using the url
};
</script>

<template>
  <WidgetCard title="Calendrier">
    <template #header-actions>
      <div class="flex gap-3 items-center">
        <button 
          @click="isEditingConfig = !isEditingConfig" 
          class="p-1 rounded-md hover:bg-black/10 dark:hover:bg-white/10 transition-colors focus:outline-none"
          title="Configurer le calendrier"
        >
          <Settings2 class="w-4 h-4 text-slate-500 dark:text-slate-400" />
        </button>
        <CalendarIcon class="w-4 h-4 text-slate-500 dark:text-slate-400" />
      </div>
    </template>
    
    <div class="flex flex-col h-full relative">
      
      <!-- CONFIGURATION VIEW -->
      <Transition
        enter-active-class="transition duration-200 ease-out"
        enter-from-class="opacity-0 translate-y-2"
        enter-to-class="opacity-100 translate-y-0"
        leave-active-class="transition duration-150 ease-in"
        leave-from-class="opacity-100 translate-y-0"
        leave-to-class="opacity-0 translate-y-2"
      >
        <div v-if="isEditingConfig" class="absolute inset-0 z-20 bg-white/80 dark:bg-black/70 backdrop-blur-xl rounded-xl flex flex-col p-4 shadow-lg border border-black/5 dark:border-white/5">
          <h4 class="font-semibold text-slate-800 dark:text-white text-sm mb-4">Connecter un calendrier</h4>
          <div class="space-y-2">
            <label class="text-xs font-medium text-slate-600 dark:text-slate-300">Lien iCal (.ics)</label>
            <div class="flex items-center gap-2 bg-black/5 dark:bg-white/10 border border-black/10 dark:border-white/10 rounded-lg px-3 py-2 focus-within:ring-2 focus-within:ring-blue-500/50 transition-all">
              <LinkIcon class="w-4 h-4 text-slate-400 shrink-0" />
              <input 
                v-model="calendarUrl"
                type="text" 
                placeholder="https://..."
                class="bg-transparent border-none outline-none text-sm w-full text-slate-800 dark:text-slate-200 placeholder-slate-400 dark:placeholder-slate-500"
              />
            </div>
            <p class="text-[10px] text-slate-500 leading-tight mt-1">Collez le lien de partage public de votre calendrier (Google Agenda, Apple, Outlook, etc.).</p>
          </div>
          <div class="flex-grow"></div>
          <button @click="saveConfig" class="w-full bg-blue-500 hover:bg-blue-600 text-white rounded-lg py-2.5 text-sm font-medium transition-colors shadow-lg shadow-blue-500/30 active:scale-[0.98]">
            Enregistrer
          </button>
        </div>
      </Transition>

      <!-- MAIN VIEW -->
      <div class="flex items-center gap-4 mb-5 flex-shrink-0">
        <div class="flex items-center justify-center w-14 h-14 rounded-2xl bg-white/40 dark:bg-black/30 border border-white/40 dark:border-white/10 shadow-sm backdrop-blur-md">
          <span class="text-2xl font-bold text-slate-800 dark:text-white leading-none tracking-tighter">{{ todayDate }}</span>
        </div>
        <div class="flex flex-col">
          <span class="text-lg font-semibold text-slate-800 dark:text-white capitalize leading-tight">{{ todayDayName }}</span>
          <span class="text-sm text-slate-500 dark:text-slate-400 capitalize">{{ todayMonth }}</span>
        </div>
      </div>

      <div class="flex-grow overflow-y-auto custom-scrollbar pr-2 relative">
        <div v-if="!calendarUrl" class="h-full flex flex-col items-center justify-center text-center space-y-3 opacity-80 pt-4">
          <CalendarIcon class="w-8 h-8 text-slate-400" stroke-width="1.5" />
          <p class="text-sm text-slate-600 dark:text-slate-400 font-medium">Aucun agenda connecté</p>
          <button @click="isEditingConfig = true" class="text-xs font-medium text-slate-700 dark:text-slate-200 bg-black/5 dark:bg-white/10 px-4 py-2 rounded-full hover:bg-black/10 dark:hover:bg-white/20 transition-colors">
            Connecter une URL
          </button>
        </div>

        <div v-else class="space-y-3 relative pl-4 border-l-2 border-slate-200 dark:border-slate-700/50 py-1">
          <h4 class="text-[10px] font-bold uppercase tracking-widest text-slate-400 dark:text-slate-500 mb-2">À venir aujourd'hui</h4>
          
          <div v-for="event in events" :key="event.id" class="relative group">
            <!-- Timeline dot -->
            <div :class="['absolute -left-[21px] top-2 w-2.5 h-2.5 rounded-full border-2 border-white dark:border-[#1E1E1E]', event.color]"></div>
            
            <!-- Event Card -->
            <div class="p-3 rounded-xl border border-white/20 dark:border-white/5 bg-white/20 dark:bg-white/5 backdrop-blur-md shadow-sm transition-all hover:shadow-md hover:bg-white/40 dark:hover:bg-white/10 cursor-default">
              <div class="text-xs font-bold text-slate-500 dark:text-slate-400 mb-0.5">{{ event.time }}</div>
              <div class="text-sm font-medium text-slate-800 dark:text-slate-100 leading-snug">{{ event.title }}</div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </WidgetCard>
</template>

<style scoped>
.custom-scrollbar::-webkit-scrollbar {
  width: 4px;
}
.custom-scrollbar::-webkit-scrollbar-track {
  background: transparent;
}
.custom-scrollbar::-webkit-scrollbar-thumb {
  background: rgba(156, 163, 175, 0.3);
  border-radius: 4px;
}
.custom-scrollbar:hover::-webkit-scrollbar-thumb {
  background: rgba(156, 163, 175, 0.5);
}
</style>
