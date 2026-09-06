<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';
import { Settings, Sun, Moon } from 'lucide-vue-next';

const emit = defineEmits<{
  (e: 'open-settings'): void;
}>();

const timeString = ref('');
const dateString = ref('');
let timer: ReturnType<typeof setInterval>;
const isDarkMode = ref(false);

const updateTime = () => {
  const now = new Date();
  timeString.value = now.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  dateString.value = now.toLocaleDateString([], { weekday: 'long', month: 'long', day: 'numeric' });
};

const toggleTheme = () => {
  isDarkMode.value = !isDarkMode.value;
  if (isDarkMode.value) {
    document.documentElement.classList.add('dark');
    localStorage.setItem('theme', 'dark');
  } else {
    document.documentElement.classList.remove('dark');
    localStorage.setItem('theme', 'light');
  }
};

onMounted(() => {
  updateTime();
  timer = setInterval(updateTime, 1000);
  
  // Initialize theme
  const savedTheme = localStorage.getItem('theme');
  if (savedTheme === 'dark' || (!savedTheme && window.matchMedia('(prefers-color-scheme: dark)').matches)) {
    isDarkMode.value = true;
    document.documentElement.classList.add('dark');
  } else {
    isDarkMode.value = false;
    document.documentElement.classList.remove('dark');
  }
});

onUnmounted(() => {
  clearInterval(timer);
});
</script>

<template>
  <header class="w-full flex justify-center items-center h-full">
    <div class="flex items-center gap-6 px-6 py-3 rounded-full backdrop-blur-xl bg-white/10 dark:bg-black/20 border border-white/20 dark:border-white/10 shadow-xl transition-all duration-300 hover:shadow-2xl hover:bg-white/15 dark:hover:bg-black/30">
      <div class="text-sm font-medium text-slate-700 dark:text-slate-200 capitalize">
        {{ dateString }}
      </div>
      <div class="w-px h-4 bg-black/10 dark:bg-white/10"></div>
      <div class="text-xl font-semibold text-slate-900 dark:text-white tracking-tight">
        {{ timeString }}
      </div>
      <div class="w-px h-4 bg-black/10 dark:bg-white/10"></div>
      
      <button 
        @click="toggleTheme" 
        class="p-2 -mr-2 rounded-full hover:bg-black/5 dark:hover:bg-white/10 transition-colors"
        title="Changer de thème"
      >
        <Sun v-if="!isDarkMode" class="w-5 h-5 text-amber-500" />
        <Moon v-else class="w-5 h-5 text-blue-400" />
      </button>

      <button 
        @click="emit('open-settings')" 
        class="p-2 -mr-2 rounded-full hover:bg-black/5 dark:hover:bg-white/10 transition-colors"
        title="Réglages"
      >
        <Settings class="w-5 h-5 text-slate-700 dark:text-slate-200" />
      </button>
    </div>
  </header>
</template>
