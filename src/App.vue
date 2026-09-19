<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { useThemeStore } from './stores/theme';
import Header from './components/layout/Header.vue';
import TitleBar from './components/layout/TitleBar.vue';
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
    :style="{ 
      backgroundColor: 'var(--app-bg)',
      WebkitMaskImage: isMaximized ? 'none' : '-webkit-radial-gradient(white, black)',
      transform: 'translateZ(0)'
    }"
  >
    
    <!-- Background Liquid Glass -->
    <div :class="['absolute inset-0 -z-10 backdrop-blur-3xl overflow-hidden pointer-events-none', isMaximized ? '' : 'rounded-2xl']">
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

    <!-- Adaptive Window Titlebar (macOS traffic lights / Windows controls) -->
    <TitleBar 
      :is-maximized="isMaximized"
      @minimize="minimizeWindow"
      @maximize="maximizeWindow"
      @close="closeWindow"
    />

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