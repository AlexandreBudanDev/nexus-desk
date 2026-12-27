import { call, isTauri } from './backend';

export interface Todo {
  id: string;
  text: string;
  completed: boolean;
}

export interface TodosApi {
  list(): Promise<Todo[]>;
  add(text: string): Promise<Todo>;
  setCompleted(id: string, completed: boolean): Promise<void>;
  remove(id: string): Promise<void>;
}

const tauriApi: TodosApi = {
  list: () => call<Todo[]>('todo_list'),
  add: (text) => call<Todo>('todo_add', { text }),
  setCompleted: (id, completed) => call<void>('todo_set_completed', { id, completed }),
  remove: (id) => call<void>('todo_delete', { id }),
};

let previewTodos: Todo[] = [];
const previewApi: TodosApi = {
  list: async () => previewTodos.map((todo) => ({ ...todo })),
  add: async (text) => {
    const todo = { id: crypto.randomUUID(), text: text.trim(), completed: false };
    previewTodos.push(todo);
    return { ...todo };
  },
  setCompleted: async (id, completed) => {
    const todo = previewTodos.find((t) => t.id === id);
    if (todo) todo.completed = completed;
  },
  remove: async (id) => {
    previewTodos = previewTodos.filter((t) => t.id !== id);
  },
};

export const todosApi: TodosApi = isTauri() ? tauriApi : previewApi;
