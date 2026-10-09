<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';
import { storeToRefs } from 'pinia';
import { Settings, Sun, Moon } from 'lucide-vue-next';
import { useThemeStore } from '../../stores/theme';

const emit = defineEmits<{
  (e: 'open-settings'): void;
}>();

const timeString = ref('');
const dateString = ref('');
let timer: ReturnType<typeof setInterval>;
const themeStore = useThemeStore();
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
      </div>
    </div>
  </header>
</template>
