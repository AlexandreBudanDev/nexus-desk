<script setup lang="ts">
import { ref, onMounted } from 'vue';
import { X } from 'lucide-vue-next';
import { enable, isEnabled, disable } from '@tauri-apps/plugin-autostart';

defineProps<{
  isOpen: boolean;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
}>();

const autostartEnabled = ref(false);
const isLoading = ref(true);

onMounted(async () => {
  try {
    autostartEnabled.value = await isEnabled();
  } catch (error) {
    console.warn('Autostart plugin is not available in browser mode.', error);
  } finally {
    isLoading.value = false;
  }
});

const toggleAutostart = async () => {
  try {
    if (autostartEnabled.value) {
      await disable();
      autostartEnabled.value = false;
    } else {
      await enable();
      autostartEnabled.value = true;
    }
  } catch (error) {
    console.error('Failed to toggle autostart', error);
  }
};
</script>

<template>
  <div v-if="isOpen" class="fixed inset-0 z-50 flex items-center justify-center p-6">
    <div 
      class="absolute inset-0 bg-black/40 backdrop-blur-md"
      @click="emit('close')"
    ></div>
    
    <Transition
      appear
      enter-active-class="transition duration-200 ease-out"
      enter-from-class="opacity-0 scale-95"
      enter-to-class="opacity-100 scale-100"
      leave-active-class="transition duration-150 ease-in"
      leave-from-class="opacity-100 scale-100"
      leave-to-class="opacity-0 scale-95"
    >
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
        
        <div class="space-y-8">
          
          <!-- Section: Système -->
          <div class="space-y-4">
            <h3 class="text-sm font-semibold uppercase tracking-wider text-slate-500 dark:text-slate-400">Système</h3>
            
            <div class="flex items-center justify-between p-4 rounded-2xl bg-white/30 dark:bg-black/20 border border-white/50 dark:border-white/5 shadow-sm">
              <div class="flex flex-col">
                <span class="font-medium text-slate-800 dark:text-slate-200">Lancement au démarrage</span>
                <span class="text-xs text-slate-500 dark:text-slate-400">Démarrer Nexus Desk avec le système d'exploitation</span>
              </div>
              
              <button 
                @click="toggleAutostart"
                :disabled="isLoading"
                :class="[
                  'relative inline-flex h-6 w-11 shrink-0 cursor-pointer rounded-full border-2 border-transparent transition-colors duration-200 ease-in-out focus:outline-none focus:ring-2 focus:ring-blue-500 focus:ring-offset-2 disabled:opacity-50 disabled:cursor-wait',
                  autostartEnabled ? 'bg-blue-500' : 'bg-slate-300 dark:bg-slate-700'
                ]"
                role="switch"
                :aria-checked="autostartEnabled"
              >
                <span 
                  aria-hidden="true" 
                  :class="[
                    'pointer-events-none inline-block h-5 w-5 transform rounded-full bg-white shadow ring-0 transition duration-200 ease-in-out',
                    autostartEnabled ? 'translate-x-5' : 'translate-x-0'
                  ]"
                />
              </button>
            </div>
          </div>
          
        </div>
      </div>
    </Transition>
    </div>
</template>
