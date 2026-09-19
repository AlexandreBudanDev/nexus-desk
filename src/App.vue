<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { useThemeStore } from './stores/theme';
import Header from './components/layout/Header.vue';
import SettingsModal from './components/settings/SettingsModal.vue';
import MemoWidget from './components/widgets/MemoWidget.vue';
import TodoWidget from './components/widgets/TodoWidget.vue';
import CalendarWidget from './components/widgets/CalendarWidget.vue';
import MailWidget from './components/widgets/MailWidget.vue';
import AiWidget from './components/widgets/AiWidget.vue';

const themeStore = useThemeStore();
const isSettingsOpen = ref(false);
const isMaximized = ref(false);
let unlistenResize: (() => void) | null = null;

const checkMaximized = async () => {
  try {
    isMaximized.value = await getCurrentWindow().isMaximized();
  } catch (e) {
    console.warn('Tauri API error (isMaximized):', e);
  }
};

onMounted(async () => {
  themeStore.applyTheme(themeStore.currentColor);
  await checkMaximized();
  try {
    unlistenResize = await getCurrentWindow().onResized(() => {
      checkMaximized();
    });
  } catch (e) {
    console.warn('Tauri API error (onResized):', e);
  }
});

onUnmounted(() => {
  if (unlistenResize) unlistenResize();
});

const minimizeWindow = () => {
  try { getCurrentWindow().minimize(); } catch (e) { console.warn('Tauri API error:', e); }
};
const maximizeWindow = async () => {
  try { 
    await getCurrentWindow().toggleMaximize(); 
    await checkMaximized();
  } catch (e) { console.warn('Tauri API error:', e); }
};
const closeWindow = () => {
  try { getCurrentWindow().close(); } catch (e) { console.warn('Tauri API error:', e); }
};
</script>

<template>
  <div 
    :class="[
      'h-screen w-screen overflow-hidden flex flex-col font-sans text-slate-800 dark:text-slate-100 relative transition-colors duration-500',
      isMaximized ? '' : 'rounded-2xl border border-black/20 dark:border-white/10 shadow-2xl'
    ]"
    :style="{ backgroundColor: 'var(--app-bg)' }"
  >
    
    <!-- Background Liquid Glass -->
    <div class="absolute inset-0 -z-10 backdrop-blur-3xl overflow-hidden pointer-events-none">
      <!-- Animated Orbs -->
      <div 
        class="absolute top-[-10%] left-[-10%] w-[50%] h-[50%] rounded-full blur-[100px] md:blur-[150px] mix-blend-multiply dark:mix-blend-screen animate-pulse transition-all duration-700"
        style="background-color: var(--orb-1); animation-duration: 8s;"
      ></div>
      <div 
        class="absolute bottom-[-10%] right-[-10%] w-[60%] h-[60%] rounded-full blur-[100px] md:blur-[150px] mix-blend-multiply dark:mix-blend-screen animate-pulse transition-all duration-700"
        style="background-color: var(--orb-2); animation-duration: 10s; animation-delay: 1s;"
      ></div>
      <div 
        class="absolute top-[20%] right-[10%] w-[40%] h-[40%] rounded-full blur-[80px] md:blur-[120px] mix-blend-multiply dark:mix-blend-screen animate-pulse transition-all duration-700"
        style="background-color: var(--orb-3); animation-duration: 12s; animation-delay: 2s;"
      ></div>
    </div>

    <!-- Windows OS Style Titlebar -->
    <div data-tauri-drag-region class="h-6 flex justify-between items-center flex-shrink-0 z-50 w-full hover:bg-black/5 dark:hover:bg-white/5 transition-colors cursor-default select-none">
      <div data-tauri-drag-region class="flex items-center gap-2 pl-3 h-full select-none">
        <img src="./assets/nexus-logo.svg" alt="Nexus Desk" class="w-3.5 h-3.5 rounded-[3px] object-contain pointer-events-none" />
      </div>
      <div class="flex items-center h-full">
        <button @click="minimizeWindow" class="w-9 h-full flex items-center justify-center hover:bg-black/10 dark:hover:bg-white/10 transition-colors focus:outline-none text-slate-600 dark:text-slate-400">
          <svg viewBox="0 0 10 1" class="w-2.5 h-2.5 fill-current"><rect width="10" height="1"></rect></svg>
        </button>
        <button @click="maximizeWindow" class="w-9 h-full flex items-center justify-center hover:bg-black/10 dark:hover:bg-white/10 transition-colors focus:outline-none text-slate-600 dark:text-slate-400">
          <svg v-if="!isMaximized" viewBox="0 0 10 10" class="w-2.5 h-2.5 fill-none stroke-current stroke-[1px]"><rect x="0.5" y="0.5" width="9" height="9"></rect></svg>
          <svg v-else viewBox="0 0 10 10" class="w-2.5 h-2.5 fill-none stroke-current stroke-[1px]">
            <path d="M2.5 2.5h5v5h-5z" />
            <path d="M4.5 0.5h5v5h-2" />
          </svg>
        </button>
        <button @click="closeWindow" class="w-9 h-full flex items-center justify-center hover:bg-red-500 hover:text-white transition-colors focus:outline-none text-slate-600 dark:text-slate-400">
        <svg viewBox="0 0 10 10" class="w-2.5 h-2.5 stroke-current stroke-[1.5px]"><line x1="0" y1="0" x2="10" y2="10"></line><line x1="10" y1="0" x2="0" y2="10"></line></svg>
        </button>
      </div>
    </div>

    <!-- Main Widget Grid -->
    <main :class="['flex-1 w-full min-h-0 transition-all duration-300', isSettingsOpen ? 'blur-sm scale-[0.995]' : '']">
      <div class="grid grid-cols-5 grid-rows-8 gap-4 h-full w-full px-4 pb-4 pt-1">

        <!-- Header Bar -->
        <div class="col-span-5 row-span-1 flex items-start justify-center">
          <Header @open-settings="isSettingsOpen = true" />
        </div>

        <!-- Colonne Gauche -->
        <MemoWidget class="col-start-1 col-span-1 row-start-2 row-span-3" />
        <CalendarWidget class="col-start-1 col-span-1 row-start-5 row-span-4" />
        
        <!-- Zone Centrale -->
        <AiWidget class="col-start-2 col-span-3 row-start-2 row-span-1" />
        <!-- Lignes 3 à 8 (col 2-4) vides pour l'instant -->
        
        <!-- Colonne Droite -->
        <TodoWidget class="col-start-5 col-span-1 row-start-2 row-span-3" />
        <MailWidget class="col-start-5 col-span-1 row-start-5 row-span-4" />

      </div>
    </main>

    <SettingsModal :is-open="isSettingsOpen" @close="isSettingsOpen = false" />
  </div>
</template>