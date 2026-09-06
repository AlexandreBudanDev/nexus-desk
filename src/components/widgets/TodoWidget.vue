<script setup lang="ts">
import { ref, watch, onMounted, computed } from 'vue';
import WidgetCard from './WidgetCard.vue';
import { CheckCircle2, Circle, Plus, Trash2, ListTodo } from 'lucide-vue-next';

interface Todo {
  id: string;
  text: string;
  completed: boolean;
}

const todos = ref<Todo[]>([]);
const newTaskText = ref('');
const filter = ref<'all' | 'active' | 'completed'>('all');
const STORAGE_KEY = 'nexus-desk-todos';

onMounted(() => {
  const saved = localStorage.getItem(STORAGE_KEY);
  if (saved) {
    try {
      todos.value = JSON.parse(saved);
    } catch (e) {
      console.error(e);
    }
  }
});

watch(todos, (newTodos) => {
  localStorage.setItem(STORAGE_KEY, JSON.stringify(newTodos));
}, { deep: true });

const filteredTodos = computed(() => {
  if (filter.value === 'active') return todos.value.filter(t => !t.completed);
  if (filter.value === 'completed') return todos.value.filter(t => t.completed);
  return todos.value;
});

const addTodo = () => {
  if (newTaskText.value.trim()) {
    todos.value.push({
      id: crypto.randomUUID(),
      text: newTaskText.value.trim(),
      completed: false
    });
    newTaskText.value = '';
  }
};

const toggleTodo = (todo: Todo) => {
  todo.completed = !todo.completed;
};

const removeTodo = (id: string) => {
  todos.value = todos.value.filter(t => t.id !== id);
};
</script>

<template>
  <WidgetCard title="Tâches du jour">
    <template #header-actions>
      <ListTodo class="w-4 h-4 text-slate-500 dark:text-slate-400" />
    </template>
    
    <div class="flex flex-col h-full">
      <!-- Input Area -->
      <form @submit.prevent="addTodo" class="relative mb-4 flex-shrink-0">
        <input 
          v-model="newTaskText" 
          type="text" 
          placeholder="Nouvelle tâche..." 
          class="w-full bg-black/5 dark:bg-white/5 border border-black/10 dark:border-white/10 rounded-xl py-2 px-4 pr-10 text-sm text-slate-800 dark:text-slate-200 placeholder-slate-500 outline-none focus:ring-2 focus:ring-blue-400/50 transition-all"
        />
        <button type="submit" class="absolute right-2 top-1/2 -translate-y-1/2 p-1 text-slate-400 hover:text-blue-500 transition-colors">
          <Plus class="w-4 h-4" />
        </button>
      </form>

      <!-- Filter Tabs -->
      <div class="flex gap-2 mb-3 flex-shrink-0">
        <button 
          v-for="f in ['all', 'active', 'completed'] as const" 
          :key="f"
          @click="filter = f"
          :class="[
            'text-xs px-3 py-1 rounded-full capitalize transition-colors',
            filter === f 
              ? 'bg-blue-500 text-white shadow-md' 
              : 'bg-black/5 dark:bg-white/5 text-slate-600 dark:text-slate-400 hover:bg-black/10 dark:hover:bg-white/10'
          ]"
        >
          {{ f === 'all' ? 'Toutes' : f === 'active' ? 'À faire' : 'Terminées' }}
        </button>
      </div>

      <!-- Todo List -->
      <div class="flex-grow overflow-y-auto custom-scrollbar -mx-2 px-2">
        <div v-if="filteredTodos.length === 0" class="flex items-center justify-center h-full text-slate-400 text-sm italic">
          Aucune tâche pour le moment.
        </div>
        <ul v-else class="space-y-1">
          <li 
            v-for="todo in filteredTodos" 
            :key="todo.id"
            class="group flex items-center justify-between p-2 rounded-lg hover:bg-black/5 dark:hover:bg-white/5 transition-colors"
          >
            <button @click="toggleTodo(todo)" class="flex items-center gap-3 flex-grow text-left">
              <CheckCircle2 v-if="todo.completed" class="w-5 h-5 text-blue-500 flex-shrink-0" />
              <Circle v-else class="w-5 h-5 text-slate-400 dark:text-slate-500 flex-shrink-0 group-hover:text-blue-400 transition-colors" />
              <span :class="[
                'text-sm transition-all',
                todo.completed ? 'text-slate-400 line-through' : 'text-slate-700 dark:text-slate-200'
              ]">
                {{ todo.text }}
              </span>
            </button>
            <button @click="removeTodo(todo.id)" class="opacity-0 group-hover:opacity-100 p-1 text-slate-400 hover:text-red-500 transition-all flex-shrink-0">
              <Trash2 class="w-4 h-4" />
            </button>
          </li>
        </ul>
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
