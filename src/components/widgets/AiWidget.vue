<script setup lang="ts">
import { ref, computed } from 'vue';
import WidgetCard from './WidgetCard.vue';
import { Sparkles, Send, ChevronDown, Check } from 'lucide-vue-next';

const prompt = ref('');
const selectedAi = ref('gemini');
const isDropdownOpen = ref(false);
const responseText = ref('');
const isTyping = ref(false);

const aiModels = [
  { id: 'gemini', name: 'Gemini Pro', icon: '✨' },
  { id: 'claude', name: 'Claude 3.5', icon: '🧠' },
  { id: 'chatgpt', name: 'ChatGPT-4o', icon: '🤖' },
];

const selectedModel = computed(() => aiModels.find(m => m.id === selectedAi.value) || aiModels[0]);

const selectModel = (id: string) => {
  selectedAi.value = id;
  isDropdownOpen.value = false;
};

const askAi = () => {
  if (!prompt.value.trim()) return;
  
  const question = prompt.value;
  prompt.value = '';
  isTyping.value = true;
  responseText.value = '';
  
  // Simulation de réponse (la vraie implémentation appellera l'API choisie)
  setTimeout(() => {
    isTyping.value = false;
    responseText.value = `Voici une réponse générée par ${selectedModel.value.name} pour la question : "${question}".\n\nVous pourrez intégrer les clés d'API (OpenAI, Anthropic, Google) dans les réglages globaux pour exécuter de vraies requêtes réseau directement depuis Tauri.`;
  }, 1200);
};
</script>

<template>
  <WidgetCard>
    <!-- On n'utilise pas le header standard pour un look "Barre de recherche" plus immersif -->
    <div class="flex flex-col h-full relative z-10" @click="isDropdownOpen && (isDropdownOpen = false)">
      
      <!-- Barre d'entrée -->
      <div class="relative flex items-center gap-2 p-2 bg-white/20 dark:bg-black/20 rounded-2xl border border-white/20 dark:border-white/10 shadow-sm backdrop-blur-xl flex-shrink-0" @click.stop>
        
        <!-- Sélecteur de Modèle -->
        <div class="relative z-30">
          <button 
            @click="isDropdownOpen = !isDropdownOpen"
            class="flex items-center gap-1.5 px-3 py-2 rounded-xl bg-white/60 dark:bg-white/10 hover:bg-white/90 dark:hover:bg-white/20 transition-all border border-black/5 dark:border-white/5 shadow-sm"
          >
            <span class="text-sm font-medium text-slate-700 dark:text-slate-200">{{ selectedModel.icon }}</span>
            <ChevronDown class="w-3 h-3 text-slate-500 dark:text-slate-400" />
          </button>
          
          <Transition
            enter-active-class="transition duration-200 ease-out"
            enter-from-class="opacity-0 translate-y-1 scale-95"
            enter-to-class="opacity-100 translate-y-0 scale-100"
            leave-active-class="transition duration-150 ease-in"
            leave-from-class="opacity-100 translate-y-0 scale-100"
            leave-to-class="opacity-0 translate-y-1 scale-95"
          >
            <div v-if="isDropdownOpen" class="absolute top-full left-0 mt-2 w-48 bg-white/90 dark:bg-slate-800/95 backdrop-blur-2xl border border-white/40 dark:border-white/10 rounded-xl shadow-2xl py-1 overflow-hidden z-50">
              <button 
                v-for="model in aiModels" 
                :key="model.id"
                @click="selectModel(model.id)"
                class="w-full flex items-center justify-between px-3 py-2.5 text-sm hover:bg-black/5 dark:hover:bg-white/10 transition-colors text-left"
              >
                <div class="flex items-center gap-3">
                  <span class="text-base">{{ model.icon }}</span>
                  <span class="font-medium text-slate-700 dark:text-slate-200">{{ model.name }}</span>
                </div>
                <Check v-if="selectedAi === model.id" class="w-4 h-4 text-blue-500" />
              </button>
            </div>
          </Transition>
        </div>

        <!-- Champ de texte -->
        <input 
          v-model="prompt"
          @keyup.enter="askAi"
          type="text" 
          placeholder="Posez une question à votre IA..."
          class="flex-grow bg-transparent border-none outline-none text-slate-800 dark:text-slate-100 placeholder-slate-500 dark:placeholder-slate-400 px-3 font-medium"
        />

        <!-- Bouton envoyer -->
        <button 
          @click="askAi"
          :disabled="!prompt.trim() || isTyping"
          class="p-2.5 rounded-xl bg-blue-500 text-white shadow-md shadow-blue-500/20 hover:bg-blue-600 disabled:opacity-50 disabled:cursor-not-allowed transition-all active:scale-95"
        >
          <Send class="w-4 h-4" />
        </button>
      </div>

      <!-- Zone de Réponse -->
      <div v-if="isTyping || responseText" class="mt-4 flex-grow relative overflow-y-auto custom-scrollbar p-1">
        
        <!-- Loading State -->
        <div v-if="isTyping" class="flex items-center gap-3 text-slate-600 dark:text-slate-300 text-sm animate-pulse p-4">
          <div class="p-2 bg-white/20 dark:bg-white/5 rounded-full">
            <Sparkles class="w-4 h-4 text-blue-500" />
          </div>
          <span class="font-medium">{{ selectedModel.name }} génère une réponse...</span>
        </div>
        
        <!-- Response Content -->
        <div v-else-if="responseText" class="relative group animate-in fade-in slide-in-from-bottom-2 duration-300">
          <div class="p-5 rounded-3xl border border-white/20 dark:border-white/10 bg-white/20 dark:bg-black/30 shadow-sm backdrop-blur-md">
            <div class="flex items-center gap-2 mb-3">
              <span class="text-xs font-bold text-slate-500 dark:text-slate-400 uppercase tracking-wider">{{ selectedModel.name }}</span>
            </div>
            <p class="text-sm text-slate-800 dark:text-slate-200 leading-relaxed whitespace-pre-wrap">{{ responseText }}</p>
          </div>
        </div>
      </div>
      
      <!-- Empty State -->
      <div v-else class="flex-grow flex flex-col items-center justify-center opacity-60">
        <Sparkles class="w-8 h-8 text-slate-400 mb-3" stroke-width="1.5" />
        <p class="text-sm font-medium text-slate-500 dark:text-slate-400 text-center px-4">
          Sélectionnez une IA et posez votre question.<br/>Les API peuvent être configurées dans les réglages.
        </p>
      </div>
      
    </div>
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
