<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';
import WidgetCard from './WidgetCard.vue';
import { PenLine } from 'lucide-vue-next';
import { memoApi } from '../../api/memo';
import type { WidgetStatus } from '../../types/widget';

const SAVE_DELAY_MS = 400;

const memoContent = ref('');
const status = ref<WidgetStatus>('loading');
let saveTimer: ReturnType<typeof setTimeout> | undefined;
let hasPendingSave = false;

const save = async () => {
  clearTimeout(saveTimer);
  if (!hasPendingSave) return;
  hasPendingSave = false;
  try {
    await memoApi.save(memoContent.value);
  } catch (e) {
    console.warn('Memo save failed:', e);
  }
};

const scheduleSave = () => {
  hasPendingSave = true;
  clearTimeout(saveTimer);
  saveTimer = setTimeout(save, SAVE_DELAY_MS);
};

onMounted(async () => {
  try {
    memoContent.value = await memoApi.get();
    status.value = 'success';
  } catch (e) {
    console.warn('Memo load failed:', e);
    status.value = 'error';
  }
});

// Do not lose the last keystrokes when the widget is hidden from the settings
onUnmounted(save);
</script>

<template>
  <WidgetCard title="Mémos Rapides" :status="status">
    <template #header-actions>
      <PenLine class="w-4 h-4 text-slate-500 dark:text-slate-400" />
    </template>
    
    <textarea
      v-model="memoContent"
      @input="scheduleSave"
      @blur="save"
      class="w-full h-full min-h-[150px] flex-grow bg-transparent border-none outline-none resize-none text-slate-800 dark:text-slate-200 placeholder-slate-400 dark:placeholder-slate-500 font-medium leading-relaxed custom-scrollbar"
      placeholder="Saisissez vos notes ou idées rapides ici..."
    ></textarea>
  </WidgetCard>
</template>
