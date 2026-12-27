<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';
import { storeToRefs } from 'pinia';
import { Settings, Sun, Moon, LayoutGrid, RotateCcw, Check } from 'lucide-vue-next';
import { useThemeStore } from '../../stores/theme';
import { useWidgetStore } from '../../stores/widgets';

const emit = defineEmits<{
  (e: 'open-settings'): void;
}>();

const timeString = ref('');
const dateString = ref('');
let timer: ReturnType<typeof setInterval>;
const themeStore = useThemeStore();
const widgetStore = useWidgetStore();
const { isDarkMode } = storeToRefs(themeStore);

const updateTime = () => {
  const now = new Date();
  timeString.value = now.toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' });
  dateString.value = now.toLocaleDateString('fr-FR', { weekday: 'long', month: 'long', day: 'numeric' });
};

onMounted(() => {
  updateTime();
  timer = setInterval(updateTime, 1000);
});

onUnmounted(() => {
  clearInterval(timer);
});
</script>

<template>
  <header class="w-full flex justify-center items-center h-full">
    <div 
      class="w-full flex items-center justify-between px-6 py-3 rounded-3xl backdrop-blur-xl border shadow-xl transition-all duration-500 hover:shadow-2xl"
      :style="{ 
        backgroundColor: 'var(--card-bg)', 
        borderColor: 'var(--card-border)' 
      }"
    >
      
      <!-- Left side (Logo, Date & Time) -->
      <div class="flex items-center gap-3.5">
        <img 
          src="../../assets/nexus-logo.svg" 
          alt="Nexus Desk" 
          class="w-7 h-7 rounded-lg object-contain drop-shadow-sm select-none transition-transform duration-300 hover:scale-105"
        />
        <div class="text-sm font-medium text-slate-700 dark:text-slate-200 capitalize">
          {{ dateString }}
        </div>
        <div class="w-1.5 h-1.5 rounded-full bg-slate-300 dark:bg-slate-600"></div>
        <div class="text-lg font-bold text-slate-900 dark:text-white tracking-tight">
          {{ timeString }}
        </div>
      </div>
      
      <!-- Right side (Actions) -->
      <div class="flex items-center gap-2">

      <!-- Layout editor: its own actions replace the usual ones while it is open -->
      <template v-if="widgetStore.isEditingLayout">
        <span class="text-xs text-slate-600 dark:text-slate-300 mr-1 hidden lg:inline">
          Glissez un widget pour le déplacer, tirez son coin pour le redimensionner
        </span>
        <button
          @click="widgetStore.resetLayout()"
          class="flex items-center gap-1.5 px-3 py-1.5 rounded-full text-xs font-medium hover:bg-black/5 dark:hover:bg-white/10 transition-colors text-slate-700 dark:text-slate-200"
          title="Revenir à la disposition d'origine"
        >
          <RotateCcw class="w-3.5 h-3.5" /> Réinitialiser
        </button>
        <button
          @click="widgetStore.isEditingLayout = false"
          class="btn-theme-primary flex items-center gap-1.5 px-3 py-1.5 rounded-full text-xs font-medium"
        >
          <Check class="w-3.5 h-3.5" /> Terminer
        </button>
      </template>

      <template v-else>
      <button
        @click="widgetStore.isEditingLayout = true"
        class="p-2 -mr-2 rounded-full hover:bg-black/5 dark:hover:bg-white/10 transition-colors"
        title="Organiser les widgets"
      >
        <LayoutGrid class="w-5 h-5 text-slate-700 dark:text-slate-200" />
      </button>

      <button 
        @click="themeStore.toggleDarkMode()" 
        class="p-2 -mr-2 rounded-full hover:bg-black/5 dark:hover:bg-white/10 transition-colors"
        title="Changer de thème"
      >
        <Sun v-if="!isDarkMode" class="w-5 h-5 text-amber-500" />
        <Moon v-else class="w-5 h-5 theme-accent-text" />
      </button>

      <button 
        @click="emit('open-settings')" 
        class="p-2 -mr-2 rounded-full hover:bg-black/5 dark:hover:bg-white/10 transition-colors"
        title="Réglages"
      >
        <Settings class="w-5 h-5 text-slate-700 dark:text-slate-200" />
      </button>
      </template>
      </div>
    </div>
  </header>
</template>
