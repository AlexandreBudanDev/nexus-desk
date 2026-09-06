<script setup lang="ts">
import { ref } from 'vue';
import { getCurrentWindow } from '@tauri-apps/api/window';
import Header from './components/layout/Header.vue';
import SettingsModal from './components/settings/SettingsModal.vue';
import MemoWidget from './components/widgets/MemoWidget.vue';
import TodoWidget from './components/widgets/TodoWidget.vue';
import CalendarWidget from './components/widgets/CalendarWidget.vue';
import MailWidget from './components/widgets/MailWidget.vue';
import AiWidget from './components/widgets/AiWidget.vue';

const isSettingsOpen = ref(false);
const appWindow = getCurrentWindow();

const minimizeWindow = () => appWindow.minimize();
const maximizeWindow = () => appWindow.toggleMaximize();
const closeWindow = () => appWindow.close();
</script>

<template>
  <div class="h-screen w-screen overflow-hidden rounded-2xl border border-black/20 dark:border-white/10 shadow-2xl flex flex-col font-sans text-slate-800 dark:text-slate-100 selection:bg-blue-500/30 relative bg-transparent">
    
    <!-- Background Liquid Glass -->
    <div class="absolute inset-0 -z-10 bg-slate-100/90 dark:bg-slate-900/90 backdrop-blur-3xl overflow-hidden">
      <!-- Animated Orbs -->
      <div class="absolute top-[-10%] left-[-10%] w-[50%] h-[50%] rounded-full bg-blue-400/20 dark:bg-indigo-500/30 blur-[100px] md:blur-[150px] mix-blend-multiply dark:mix-blend-screen animate-pulse" style="animation-duration: 8s;"></div>
      <div class="absolute bottom-[-10%] right-[-10%] w-[60%] h-[60%] rounded-full bg-purple-400/20 dark:bg-fuchsia-500/20 blur-[100px] md:blur-[150px] mix-blend-multiply dark:mix-blend-screen animate-pulse" style="animation-duration: 10s; animation-delay: 1s;"></div>
      <div class="absolute top-[20%] right-[10%] w-[40%] h-[40%] rounded-full bg-teal-400/20 dark:bg-cyan-500/20 blur-[80px] md:blur-[120px] mix-blend-multiply dark:mix-blend-screen animate-pulse" style="animation-duration: 12s; animation-delay: 2s;"></div>
    </div>

    <!-- Custom Mac OS Titlebar -->
    <div data-tauri-drag-region class="h-10 flex items-center px-4 gap-2 flex-shrink-0 z-50 w-full hover:bg-black/5 dark:hover:bg-white/5 transition-colors cursor-default">
      <button @click="closeWindow" class="w-3 h-3 rounded-full bg-[#ff5f56] border border-black/10 hover:bg-[#ff5f56]/80 transition-colors focus:outline-none"></button>
      <button @click="minimizeWindow" class="w-3 h-3 rounded-full bg-[#ffbd2e] border border-black/10 hover:bg-[#ffbd2e]/80 transition-colors focus:outline-none"></button>
      <button @click="maximizeWindow" class="w-3 h-3 rounded-full bg-[#27c93f] border border-black/10 hover:bg-[#27c93f]/80 transition-colors focus:outline-none"></button>
    </div>

    <!-- Main Widget Grid -->
    <main class="flex-grow p-4 md:p-6 pt-0 w-full h-full">
      <div class="grid grid-cols-5 grid-rows-8 gap-4 md:gap-6 h-full w-full">
        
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