<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue';

const props = defineProps<{
  isMaximized: boolean;
  isFullscreen?: boolean;
}>();

const emit = defineEmits<{
  (e: 'minimize'): void;
  (e: 'maximize'): void;
  (e: 'toggleFullscreen'): void;
  (e: 'close'): void;
}>();

const isMac = ref(false);
const isTrafficLightHovered = ref(false);
const isAltPressed = ref(false);

const greenButtonTitle = computed(() => {
  if (props.isFullscreen) {
    return 'Quitter le plein écran';
  }
  return isAltPressed.value ? 'Agrandir' : 'Activer le plein écran (Option pour agrandir)';
});

const handleGreenButtonClick = (event: MouseEvent) => {
  if (event.altKey) {
    emit('maximize');
  } else {
    emit('toggleFullscreen');
  }
};

const handleKeyDown = (e: KeyboardEvent) => {
  if (e.key === 'Alt') isAltPressed.value = true;
};

const handleKeyUp = (e: KeyboardEvent) => {
  if (e.key === 'Alt') isAltPressed.value = false;
};

// keyup is never delivered if the window loses focus while Alt is held
const handleBlur = () => {
  isAltPressed.value = false;
};

onMounted(() => {
  const ua = navigator.userAgent.toLowerCase();
  const platform = navigator.platform?.toLowerCase() || '';
  isMac.value = ua.includes('mac') || platform.includes('mac');

  window.addEventListener('keydown', handleKeyDown);
  window.addEventListener('keyup', handleKeyUp);
  window.addEventListener('blur', handleBlur);
});

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeyDown);
  window.removeEventListener('keyup', handleKeyUp);
  window.removeEventListener('blur', handleBlur);
});
</script>

<template>
  <div 
    data-tauri-drag-region 
    class="h-7 flex items-center justify-between flex-shrink-0 z-50 w-full px-3 text-xs select-none cursor-default transition-colors dark:bg-black/80 bg-black/20"
  >
    <!-- MACOS LAYOUT -->
    <template v-if="isMac">
      <!-- Left: macOS Traffic Lights -->
      <div 
        class="flex items-center gap-2 group/lights pl-1"
        @mouseenter="isTrafficLightHovered = true"
        @mouseleave="isTrafficLightHovered = false"
      >
        <!-- Close (Red) -->
        <button 
          @click.stop="emit('close')" 
          title="Fermer"
          class="w-3 h-3 rounded-full bg-[#ff5f56] border border-[#e0443e] flex items-center justify-center transition-all duration-150 active:brightness-75 focus:outline-none"
        >
          <svg 
            v-show="isTrafficLightHovered" 
            viewBox="0 0 6 6" 
            class="w-1.5 h-1.5 stroke-[#4d0000] stroke-[1.3] fill-none"
          >
            <line x1="1" y1="1" x2="5" y2="5" />
            <line x1="5" y1="1" x2="1" y2="5" />
          </svg>
        </button>

        <!-- Minimize (Yellow) -->
        <button 
          @click.stop="emit('minimize')" 
          title="Réduire"
          class="w-3 h-3 rounded-full bg-[#ffbd2e] border border-[#dea125] flex items-center justify-center transition-all duration-150 active:brightness-75 focus:outline-none"
        >
          <svg 
            v-show="isTrafficLightHovered" 
            viewBox="0 0 6 2" 
            class="w-1.5 h-1.5 stroke-[#5a3a00] stroke-[1.4] fill-none"
          >
            <line x1="0.5" y1="1" x2="5.5" y2="1" />
          </svg>
        </button>

        <!-- Maximize / Fullscreen (Green) -->
        <button 
          @click.stop="handleGreenButtonClick($event)" 
          :title="greenButtonTitle"
          class="w-3 h-3 rounded-full bg-[#27c93f] border border-[#1aab29] flex items-center justify-center transition-all duration-150 active:brightness-75 focus:outline-none"
        >
          <svg 
            v-show="isTrafficLightHovered" 
            viewBox="0 0 6 6" 
            class="w-1.5 h-1.5 fill-[#003b07]"
          >
            <!-- When Alt is pressed, show plus '+' sign (zoom/maximize) -->
            <template v-if="isAltPressed">
              <polygon points="2.5,0 3.5,0 3.5,2.5 6,2.5 6,3.5 3.5,3.5 3.5,6 2.5,6 2.5,3.5 0,3.5 0,2.5 2.5,2.5" />
            </template>
            <!-- When in Fullscreen, show inward arrows '⤡' (exit fullscreen) -->
            <template v-else-if="isFullscreen">
              <polygon points="0,2.5 2.5,2.5 2.5,0" />
              <polygon points="6,3.5 3.5,3.5 3.5,6" />
            </template>
            <!-- Standard: outward arrows '⤢' (enter fullscreen) -->
            <template v-else>
              <polygon points="0,0 2.5,0 0,2.5" />
              <polygon points="6,6 3.5,6 6,3.5" />
            </template>
          </svg>
        </button>
      </div>

      <!-- Center: App Title / Drag Region -->
      <div data-tauri-drag-region class="flex items-center gap-1.5 text-[11px] font-medium pointer-events-none text-black/80 dark:text-white/80">
        <img src="../../assets/nexus-logo.svg" alt="Nexus Desk" class="w-3.5 h-3.5 rounded-[3px] object-contain" />
        <span>Nexus Desk</span>
      </div>

      <!-- Right placeholder for symmetrical spacing -->
      <div class="w-14 pointer-events-none"></div>
    </template>

    <!-- WINDOWS / LINUX LAYOUT -->
    <template v-else>
      <!-- Left: Logo & Title -->
      <div data-tauri-drag-region class="flex items-center gap-2 h-full select-none">
        <img src="../../assets/nexus-logo.svg" alt="Nexus Desk" class="w-3.5 h-3.5 rounded-[3px] object-contain pointer-events-none" />
        <span class="text-[11px] font-medium text-slate-500 dark:text-slate-400 pointer-events-none">Nexus Desk</span>
      </div>

      <!-- Center drag spacer -->
      <div data-tauri-drag-region class="flex-1 h-full"></div>

      <!-- Right: Windows Window Controls -->
      <div class="flex items-center h-full -mr-3">
        <!-- Minimize -->
        <button 
          @click.stop="emit('minimize')" 
          title="Réduire"
          class="w-11 h-7 flex items-center justify-center hover:bg-black/10 dark:hover:bg-white/10 transition-colors focus:outline-none text-slate-600 dark:text-slate-400"
        >
          <svg viewBox="0 0 10 1" class="w-2.5 h-2.5 fill-current">
            <rect width="10" height="1"></rect>
          </svg>
        </button>

        <!-- Maximize / Restore -->
        <button 
          @click.stop="emit('maximize')" 
          :title="(isMaximized || isFullscreen) ? 'Restaurer' : 'Agrandir'"
          class="w-11 h-7 flex items-center justify-center hover:bg-black/10 dark:hover:bg-white/10 transition-colors focus:outline-none text-slate-600 dark:text-slate-400"
        >
          <svg v-if="!(isMaximized || isFullscreen)" viewBox="0 0 10 10" class="w-2.5 h-2.5 fill-none stroke-current stroke-[1px]">
            <rect x="0.5" y="0.5" width="9" height="9"></rect>
          </svg>
          <svg v-else viewBox="0 0 10 10" class="w-2.5 h-2.5 fill-none stroke-current stroke-[1px]">
            <path d="M2.5 2.5h5v5h-5z" />
            <path d="M4.5 0.5h5v5h-2" />
          </svg>
        </button>

        <!-- Close -->
        <button 
          @click.stop="emit('close')" 
          title="Fermer"
          class="w-11 h-7 flex items-center justify-center hover:bg-red-500 hover:text-white transition-colors focus:outline-none text-slate-600 dark:text-slate-400"
        >
          <svg viewBox="0 0 10 10" class="w-2.5 h-2.5 stroke-current stroke-[1.2px]">
            <line x1="1" y1="1" x2="9" y2="9"></line>
            <line x1="9" y1="1" x2="1" y2="9"></line>
          </svg>
        </button>
      </div>
    </template>
  </div>
</template>
