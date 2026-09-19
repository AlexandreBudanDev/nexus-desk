<script setup lang="ts">
const props = defineProps<{
  title?: string;
  status?: 'loading' | 'success' | 'error';
}>();
</script>

<template>
  <div 
    class="relative flex flex-col h-full backdrop-blur-xl border shadow-xl shadow-black/5 rounded-3xl overflow-hidden transition-all duration-500 hover:shadow-2xl hover:shadow-black/10"
    :style="{ 
      backgroundColor: 'var(--card-bg)', 
      borderColor: 'var(--card-border)' 
    }"
  >
    <!-- Header -->
    <div 
      v-if="title" 
      class="px-6 py-4 border-b flex justify-between items-center transition-colors duration-500"
      :style="{ 
        backgroundColor: 'var(--card-header-bg)', 
        borderColor: 'var(--card-border)' 
      }"
    >
      <h3 class="font-semibold text-slate-800 dark:text-slate-100 tracking-wide text-sm uppercase">{{ title }}</h3>
      <slot name="header-actions"></slot>
    </div>
    
    <!-- Content -->
    <div class="p-6 flex-grow flex flex-col relative">
      <!-- Loading State -->
      <div v-if="status === 'loading'" class="absolute inset-0 flex items-center justify-center bg-white/50 dark:bg-black/20 z-10 backdrop-blur-sm">
        <div class="w-8 h-8 border-2 border-slate-200 dark:border-white/20 border-t-slate-800 dark:border-t-white/80 rounded-full animate-spin"></div>
      </div>
      
      <!-- Error State -->
      <div v-else-if="status === 'error'" class="absolute inset-0 flex items-center justify-center bg-red-50/50 dark:bg-red-900/10 z-10 backdrop-blur-md">
        <p class="text-red-600 dark:text-red-400 font-medium text-sm">Erreur de chargement</p>
      </div>

      <slot></slot>
    </div>
  </div>
</template>

<style scoped>
/* Classes sémantiques dédiées aux composants et éléments internes des widgets */
:deep(.btn-theme-primary) {
  background-color: var(--btn-bg);
  box-shadow: 0 4px 14px 0 var(--btn-shadow);
  color: #ffffff;
  transition: all 0.2s ease;
}

:deep(.btn-theme-primary:hover:not(:disabled)) {
  background-color: var(--btn-hover);
}

:deep(.theme-tab-active) {
  background-color: var(--btn-bg);
  box-shadow: 0 2px 8px 0 var(--btn-shadow);
  color: #ffffff;
}

:deep(.theme-accent-text) {
  color: var(--theme-accent);
}

:deep(.theme-accent-hover:hover),
:deep(.group:hover .theme-accent-hover) {
  color: var(--theme-accent);
}

:deep(.theme-badge-dot) {
  background-color: var(--theme-accent);
  box-shadow: 0 0 8px var(--btn-shadow);
}

:deep(.theme-accent-ring:focus),
:deep(.theme-accent-ring:focus-within) {
  border-color: var(--theme-accent);
  box-shadow: 0 0 0 2px var(--btn-shadow);
}
</style>
