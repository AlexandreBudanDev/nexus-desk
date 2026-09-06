<script setup lang="ts">
import { ref } from 'vue';
import Header from './components/layout/Header.vue';
import SettingsModal from './components/settings/SettingsModal.vue';
import WidgetCard from './components/widgets/WidgetCard.vue';
import MemoWidget from './components/widgets/MemoWidget.vue';
import TodoWidget from './components/widgets/TodoWidget.vue';

const isSettingsOpen = ref(false);
</script>

<template>
  <!-- Background Liquid Glass -->
  <div class="fixed inset-0 -z-10 bg-slate-100 dark:bg-slate-900 overflow-hidden">
    <!-- Animated Orbs -->
    <div class="absolute top-[-10%] left-[-10%] w-[50%] h-[50%] rounded-full bg-blue-400/20 dark:bg-indigo-500/30 blur-[100px] md:blur-[150px] mix-blend-multiply dark:mix-blend-screen animate-pulse" style="animation-duration: 8s;"></div>
    <div class="absolute bottom-[-10%] right-[-10%] w-[60%] h-[60%] rounded-full bg-purple-400/20 dark:bg-fuchsia-500/20 blur-[100px] md:blur-[150px] mix-blend-multiply dark:mix-blend-screen animate-pulse" style="animation-duration: 10s; animation-delay: 1s;"></div>
    <div class="absolute top-[20%] right-[10%] w-[40%] h-[40%] rounded-full bg-teal-400/20 dark:bg-cyan-500/20 blur-[80px] md:blur-[120px] mix-blend-multiply dark:mix-blend-screen animate-pulse" style="animation-duration: 12s; animation-delay: 2s;"></div>
  </div>

  <div class="min-h-screen w-full flex flex-col font-sans text-slate-800 dark:text-slate-100 selection:bg-blue-500/30">
    <Header @open-settings="isSettingsOpen = true" />

    <!-- Main Widget Grid -->
    <main class="flex-grow p-8 pt-28 max-w-7xl mx-auto w-full">
      <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6 auto-rows-[250px]">
        <MemoWidget class="col-span-1 md:col-span-2 lg:col-span-1" />
        
        <TodoWidget class="col-span-1" />
        
        <WidgetCard title="Démonstration 3" status="error">
        </WidgetCard>
      </div>
    </main>

    <SettingsModal :is-open="isSettingsOpen" @close="isSettingsOpen = false" />
  </div>
</template>