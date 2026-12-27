<script setup lang="ts">
import { ref, onMounted } from 'vue';
import { X, Check } from 'lucide-vue-next';
import { enable, isEnabled, disable } from '@tauri-apps/plugin-autostart';
import { useThemeStore } from '../../stores/theme';
import { useWidgetStore } from '../../stores/widgets';

defineProps<{
  isOpen: boolean;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
}>();

const themeStore = useThemeStore();
const widgetStore = useWidgetStore();
// Widget that could not be shown again because the grid has no room left for it
const noRoomFor = ref<string | null>(null);

const toggleWidget = (id: string) => {
  const shown = widgetStore.setEnabled(id, !widgetStore.isEnabled(id));
  noRoomFor.value = shown ? null : id;
};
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
      <div 
        class="relative w-full max-w-2xl max-h-[80vh] overflow-y-auto backdrop-blur-2xl border shadow-2xl rounded-3xl p-8 transition-all duration-500"
        :style="{ 
          boxShadow: '0 25px 50px -12px rgba(0,0,0,0.5), 0 0 50px -10px var(--theme-glow)',
          backgroundColor: 'var(--modal-bg)',
          borderColor: 'var(--card-border)'
        }"
      >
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
          
          <!-- Section: Apparence -->
          <div class="space-y-4">
            <div class="flex items-center justify-between">
              <h3 class="text-sm font-semibold uppercase tracking-wider text-slate-500 dark:text-slate-400">Apparence</h3>
              <span class="text-xs text-slate-400 dark:text-slate-500">Boutons, ombres & accents</span>
            </div>
            
            <div 
              class="p-4 rounded-2xl border shadow-sm space-y-3 transition-colors duration-500"
              :style="{ 
                backgroundColor: 'var(--card-header-bg)', 
                borderColor: 'var(--card-border)' 
              }"
            >
              <div class="flex flex-col">
                <span class="font-medium text-slate-800 dark:text-slate-200">Couleur d'ambiance</span>
                <span class="text-xs text-slate-500 dark:text-slate-400">Personnalisez les boutons, ombres et reflets d'ambiance</span>
              </div>
              
              <div class="flex items-center gap-3 pt-2">
                <button
                  v-for="preset in themeStore.presets"
                  :key="preset.id"
                  @click="themeStore.setColor(preset.id)"
                  :class="[
                    'group relative flex items-center justify-center w-10 h-10 rounded-full transition-all duration-300 focus:outline-none focus-visible:ring-2 focus-visible:ring-offset-2',
                    themeStore.currentColor === preset.id 
                      ? 'ring-2 ring-white scale-110 shadow-lg' 
                      : 'hover:scale-105 hover:opacity-90 opacity-75'
                  ]"
                  :title="preset.name"
                  type="button"
                >
                  <span 
                    :class="[
                      'w-8 h-8 rounded-full flex items-center justify-center transition-all shadow-inner',
                      preset.dotColor
                    ]"
                  >
                    <Check v-if="themeStore.currentColor === preset.id" class="w-4 h-4 text-white drop-shadow" />
                  </span>
                </button>
                <span class="text-xs font-medium text-slate-600 dark:text-slate-300 ml-2">
                  {{ themeStore.currentPreset.name }}
                </span>
              </div>
            </div>
          </div>

          <!-- Section: Widgets -->
          <div class="space-y-4">
            <h3 class="text-sm font-semibold uppercase tracking-wider text-slate-500 dark:text-slate-400">Widgets</h3>

            <div 
              class="rounded-2xl border shadow-sm transition-colors duration-500 divide-y divide-black/5 dark:divide-white/5"
              :style="{ 
                backgroundColor: 'var(--card-header-bg)', 
                borderColor: 'var(--card-border)' 
              }"
            >
              <div
                v-for="widget in widgetStore.widgets"
                :key="widget.id"
                class="flex items-center justify-between p-4"
              >
                <div class="flex flex-col">
                  <span class="font-medium text-slate-800 dark:text-slate-200">{{ widget.title }}</span>
                  <span v-if="noRoomFor === widget.id" class="text-xs text-amber-600 dark:text-amber-400" role="alert">
                    Plus de place dans la grille : réduisez ou masquez un autre widget.
                  </span>
                </div>

                <button 
                  @click="toggleWidget(widget.id)"
                  class="relative inline-flex h-6 w-11 shrink-0 cursor-pointer rounded-full border-2 border-transparent transition-colors duration-200 ease-in-out focus:outline-none focus:ring-2 focus:ring-offset-2 bg-slate-300 dark:bg-slate-700"
                  :style="widgetStore.isEnabled(widget.id) ? { backgroundColor: 'var(--theme-accent)' } : {}"
                  role="switch"
                  :aria-checked="widgetStore.isEnabled(widget.id)"
                  :aria-label="`Afficher ${widget.title}`"
                >
                  <span 
                    aria-hidden="true" 
                    :class="[
                      'pointer-events-none inline-block h-5 w-5 transform rounded-full bg-white shadow ring-0 transition duration-200 ease-in-out',
                      widgetStore.isEnabled(widget.id) ? 'translate-x-5' : 'translate-x-0'
                    ]"
                  />
                </button>
              </div>
            </div>
          </div>

          <!-- Section: Système -->
          <div class="space-y-4">
            <h3 class="text-sm font-semibold uppercase tracking-wider text-slate-500 dark:text-slate-400">Système</h3>
            
            <div 
              class="flex items-center justify-between p-4 rounded-2xl border shadow-sm transition-colors duration-500"
              :style="{ 
                backgroundColor: 'var(--card-header-bg)', 
                borderColor: 'var(--card-border)' 
              }"
            >
              <div class="flex flex-col">
                <span class="font-medium text-slate-800 dark:text-slate-200">Lancement au démarrage</span>
                <span class="text-xs text-slate-500 dark:text-slate-400">Démarrer Nexus Desk avec le système d'exploitation</span>
              </div>
              
              <button 
                @click="toggleAutostart"
                :disabled="isLoading"
                class="relative inline-flex h-6 w-11 shrink-0 cursor-pointer rounded-full border-2 border-transparent transition-colors duration-200 ease-in-out focus:outline-none focus:ring-2 focus:ring-offset-2 disabled:opacity-50 disabled:cursor-wait bg-slate-300 dark:bg-slate-700"
                :style="autostartEnabled ? { backgroundColor: 'var(--theme-accent)' } : {}"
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
