<script setup lang="ts">
import { ref, watch, onMounted } from 'vue';
import WidgetCard from './WidgetCard.vue';
import { PenLine } from 'lucide-vue-next';

const memoContent = ref('');
const STORAGE_KEY = 'nexus-desk-memo-content';

onMounted(() => {
  const saved = localStorage.getItem(STORAGE_KEY);
  if (saved) {
    memoContent.value = saved;
  }
});

watch(memoContent, (newContent) => {
  localStorage.setItem(STORAGE_KEY, newContent);
});
</script>

<template>
  <WidgetCard title="Mémos Rapides">
    <template #header-actions>
      <PenLine class="w-4 h-4 text-slate-500 dark:text-slate-400" />
    </template>
    
    <textarea
      v-model="memoContent"
      class="w-full h-full min-h-[150px] flex-grow bg-transparent border-none outline-none resize-none text-slate-800 dark:text-slate-200 placeholder-slate-400 dark:placeholder-slate-500 font-medium leading-relaxed custom-scrollbar"
      placeholder="Saisissez vos notes ou idées rapides ici..."
    ></textarea>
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
