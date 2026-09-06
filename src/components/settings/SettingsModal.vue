<script setup lang="ts">
import { X } from 'lucide-vue-next';

defineProps<{
  isOpen: boolean;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
}>();
</script>

<template>
  <Transition
    enter-active-class="transition duration-300 ease-out"
    enter-from-class="opacity-0 scale-95"
    enter-to-class="opacity-100 scale-100"
    leave-active-class="transition duration-200 ease-in"
    leave-from-class="opacity-100 scale-100"
    leave-to-class="opacity-0 scale-95"
  >
    <div v-if="isOpen" class="fixed inset-0 z-50 flex items-center justify-center p-6">
      <div 
        class="absolute inset-0 bg-black/40 backdrop-blur-sm"
        @click="emit('close')"
      ></div>
      
      <div class="relative w-full max-w-2xl max-h-[80vh] overflow-y-auto backdrop-blur-2xl bg-white/40 dark:bg-black/40 border border-white/40 dark:border-white/10 shadow-2xl rounded-3xl p-8">
        <div class="flex justify-between items-center mb-8">
          <h2 class="text-2xl font-bold text-slate-900 dark:text-white">Réglages</h2>
          <button 
            @click="emit('close')"
            class="p-2 rounded-full hover:bg-black/10 dark:hover:bg-white/10 transition-colors"
          >
            <X class="w-6 h-6 text-slate-800 dark:text-slate-200" />
          </button>
        </div>
        
        <div class="space-y-6">
          <p class="text-slate-700 dark:text-slate-300">Les réglages des widgets et du système seront disponibles ici.</p>
        </div>
      </div>
    </div>
  </Transition>
</template>
