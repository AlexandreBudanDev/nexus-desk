<script setup lang="ts">
import { ref, onMounted, computed } from 'vue';
import WidgetCard from './WidgetCard.vue';
import { CheckCircle2, Circle, Plus, Trash2, ListTodo } from 'lucide-vue-next';
import { todosApi, type Todo } from '../../api/todos';
import type { WidgetStatus } from '../../types/widget';

const todos = ref<Todo[]>([]);
const newTaskText = ref('');
const filter = ref<'all' | 'active' | 'completed'>('all');
const status = ref<WidgetStatus>('loading');

onMounted(async () => {
  try {
    todos.value = await todosApi.list();
    status.value = 'success';
  } catch (e) {
    console.warn('Todo load failed:', e);
    status.value = 'error';
  }
});

const filteredTodos = computed(() => {
  if (filter.value === 'active') return todos.value.filter(t => !t.completed);
  if (filter.value === 'completed') return todos.value.filter(t => t.completed);
  return todos.value;
});

const addTodo = async () => {
  const text = newTaskText.value.trim();
  if (!text) return;
  try {
    todos.value.push(await todosApi.add(text));
    newTaskText.value = '';
  } catch (e) {
    console.warn('Todo add failed:', e);
  }
};

const toggleTodo = async (todo: Todo) => {
  const completed = !todo.completed;
  todo.completed = completed;
  try {
    await todosApi.setCompleted(todo.id, completed);
  } catch (e) {
    console.warn('Todo update failed:', e);
    todo.completed = !completed;
  }
};

const removeTodo = async (id: string) => {
  try {
    await todosApi.remove(id);
    todos.value = todos.value.filter(t => t.id !== id);
  } catch (e) {
    console.warn('Todo delete failed:', e);
  }
};
</script>

<template>
  <WidgetCard title="Tâches du jour" :status="status">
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
          class="w-full bg-black/5 dark:bg-white/5 border border-black/10 dark:border-white/10 rounded-xl py-2 px-4 pr-10 text-sm text-slate-800 dark:text-slate-200 placeholder-slate-500 outline-none theme-accent-ring transition-all"
        />
        <button type="submit" class="absolute right-2 top-1/2 -translate-y-1/2 p-1 text-slate-400 theme-accent-hover transition-colors">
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
            'text-xs px-2.5 py-1 rounded-full whitespace-nowrap transition-all',
            filter === f 
              ? 'theme-tab-active font-semibold' 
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
              <CheckCircle2 v-if="todo.completed" class="w-5 h-5 theme-accent-text flex-shrink-0" />
              <Circle v-else class="w-5 h-5 text-slate-400 dark:text-slate-500 flex-shrink-0 theme-accent-hover transition-colors" />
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
