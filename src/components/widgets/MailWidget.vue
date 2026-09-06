<script setup lang="ts">
import { ref } from 'vue';
import WidgetCard from './WidgetCard.vue';
import { Mail, Sparkles, ChevronRight } from 'lucide-vue-next';

interface Email {
  id: string;
  sender: string;
  subject: string;
  time: string;
  unread: boolean;
}

// Données fictives en attendant la V2
const unreadCount = ref(3);

const recentEmails = ref<Email[]>([
  { id: '1', sender: 'GitHub', subject: 'New review requested on PR #124', time: '10:42', unread: true },
  { id: '2', sender: 'Alice (Design)', subject: 'Assets validés, tu peux push', time: '09:15', unread: true },
  { id: '3', sender: 'Tauri Bot', subject: 'Build process completed', time: 'Hier', unread: false },
]);
</script>

<template>
  <WidgetCard title="Boîte de réception">
    <template #header-actions>
      <div class="relative">
        <Mail class="w-4 h-4 text-slate-500 dark:text-slate-400" />
        <span v-if="unreadCount > 0" class="absolute -top-2 -right-2 flex items-center justify-center min-w-[18px] h-[18px] px-1 rounded-full bg-red-500/90 text-[10px] font-bold text-white shadow-lg backdrop-blur-md border border-red-400/50">
          {{ unreadCount }}
        </span>
      </div>
    </template>
    
    <div class="flex flex-col h-full gap-4">
      
      <!-- AI Agent Report Section (Préparation pour la roadmap V2) -->
      <div class="p-3 rounded-xl bg-gradient-to-br from-indigo-500/10 to-fuchsia-500/10 border border-indigo-500/20 dark:border-indigo-400/10 relative overflow-hidden group cursor-pointer transition-all hover:shadow-md hover:shadow-indigo-500/10 flex-shrink-0">
        <div class="absolute -right-4 -top-4 w-16 h-16 bg-indigo-500/20 blur-xl rounded-full group-hover:bg-indigo-500/30 transition-all"></div>
        <div class="flex items-center gap-2 mb-1.5 relative z-10">
          <Sparkles class="w-4 h-4 text-indigo-600 dark:text-indigo-400" />
          <h4 class="text-[10px] font-bold text-indigo-700 dark:text-indigo-300 uppercase tracking-widest">Rapport Agent IA</h4>
        </div>
        <p class="text-xs text-slate-700 dark:text-slate-300 font-medium relative z-10 line-clamp-2">
          3 nouveaux e-mails importants. Le PR #124 nécessite votre attention. J'ai automatiquement classé 5 newsletters.
        </p>
      </div>

      <!-- Emails List iOS style -->
      <div class="flex flex-col flex-grow overflow-y-auto custom-scrollbar -mx-2 px-2 gap-2 pb-2">
        <div 
          v-for="email in recentEmails" 
          :key="email.id"
          class="flex items-start gap-3 p-3 rounded-2xl bg-white/20 dark:bg-black/20 border border-white/20 dark:border-white/10 backdrop-blur-md shadow-sm transition-all hover:bg-white/30 dark:hover:bg-white/10 cursor-pointer group"
        >
          <div class="relative mt-1 shrink-0">
            <div v-if="email.unread" class="w-2 h-2 bg-blue-500 rounded-full shadow-[0_0_8px_rgba(59,130,246,0.6)]"></div>
            <div v-else class="w-2 h-2"></div>
          </div>
          
          <div class="flex-grow min-w-0">
            <div class="flex justify-between items-baseline mb-0.5">
              <span class="text-sm font-bold text-slate-900 dark:text-slate-100 truncate pr-2">{{ email.sender }}</span>
              <span class="text-[10px] font-medium text-slate-500 dark:text-slate-400 shrink-0">{{ email.time }}</span>
            </div>
            <p class="text-xs text-slate-600 dark:text-slate-300 truncate">{{ email.subject }}</p>
          </div>
          
          <ChevronRight class="w-4 h-4 text-slate-300 dark:text-slate-600 self-center shrink-0 group-hover:text-slate-500 dark:group-hover:text-slate-400 transition-colors" />
        </div>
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
