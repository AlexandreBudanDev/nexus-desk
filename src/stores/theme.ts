import { defineStore } from 'pinia';
import { ref, computed } from 'vue';

export type ColorPresetId = 'blue' | 'green' | 'red' | 'yellow' | 'purple';

export interface ColorPreset {
  id: ColorPresetId;
  name: string;
  dotColor: string;
  accentHex: string;
}

export const COLOR_PRESETS: Record<ColorPresetId, ColorPreset> = {
  blue: {
    id: 'blue',
    name: 'Bleu',
    dotColor: 'bg-indigo-500',
    accentHex: '#6366f1'
  },
  green: {
    id: 'green',
    name: 'Vert',
    dotColor: 'bg-emerald-500',
    accentHex: '#10b981'
  },
  red: {
    id: 'red',
    name: 'Rouge',
    dotColor: 'bg-rose-500',
    accentHex: '#f43f5e'
  },
  yellow: {
    id: 'yellow',
    name: 'Jaune',
    dotColor: 'bg-amber-500',
    accentHex: '#f59e0b'
  },
  purple: {
    id: 'purple',
    name: 'Violet',
    dotColor: 'bg-purple-500',
    accentHex: '#a855f7'
  }
};

const LOCAL_STORAGE_THEME_KEY = 'nexus-desk-theme-color';
const LOCAL_STORAGE_MODE_KEY = 'theme';

export const useThemeStore = defineStore('theme', () => {
  const savedColor = localStorage.getItem(LOCAL_STORAGE_THEME_KEY) as ColorPresetId | null;
  const currentColor = ref<ColorPresetId>(
    savedColor && COLOR_PRESETS[savedColor] ? savedColor : 'blue'
  );

  const applyTheme = (color: ColorPresetId) => {
    if (typeof document !== 'undefined') {
      document.documentElement.setAttribute('data-theme', color);
    }
  };

  // Initial application
  applyTheme(currentColor.value);

  const currentPreset = computed(() => COLOR_PRESETS[currentColor.value]);

  // Light / dark mode: saved choice first, OS preference otherwise
  const savedMode = localStorage.getItem(LOCAL_STORAGE_MODE_KEY);
  const isDarkMode = ref(
    savedMode ? savedMode === 'dark' : window.matchMedia('(prefers-color-scheme: dark)').matches
  );

  const applyMode = () => {
    document.documentElement.classList.toggle('dark', isDarkMode.value);
  };

  applyMode();

  const toggleDarkMode = () => {
    isDarkMode.value = !isDarkMode.value;
    localStorage.setItem(LOCAL_STORAGE_MODE_KEY, isDarkMode.value ? 'dark' : 'light');
    applyMode();
  };

  const setColor = (color: ColorPresetId) => {
    if (COLOR_PRESETS[color]) {
      currentColor.value = color;
      localStorage.setItem(LOCAL_STORAGE_THEME_KEY, color);
      applyTheme(color);
    }
  };

  return {
    currentColor,
    currentPreset,
    isDarkMode,
    toggleDarkMode,
    presets: Object.values(COLOR_PRESETS),
    setColor,
    applyTheme
  };
});
