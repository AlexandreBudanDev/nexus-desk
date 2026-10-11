<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';
import { X, Link as LinkIcon, Trash2, Pencil, Check, TriangleAlert } from 'lucide-vue-next';
import { calendarApi, type CalendarInfo } from '../../api/calendar';

defineProps<{
  calendars: CalendarInfo[];
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  // The list of calendars, or one of them, was modified
  (e: 'changed'): void;
}>();

const COLORS = ['#6366F1', '#22D3EE', '#10B981', '#F59E0B', '#F43F5E', '#A855F7'];

const name = ref('');
const url = ref('');
const color = ref(COLORS[0]);
const isSubmitting = ref(false);
const formError = ref('');

const editingId = ref<string | null>(null);
const editName = ref('');
const editColor = ref(COLORS[0]);
const confirmingRemovalId = ref<string | null>(null);
const listError = ref('');

// Backend errors are short English messages: translate the cases the user can act on
const describeError = (error: unknown): string => {
  const message = String(error);
  if (message.includes('not an iCalendar feed')) return "Ce lien ne renvoie pas un calendrier au format iCal (.ics).";
  if (message.startsWith('fetch failed')) return 'Impossible de récupérer ce calendrier. Vérifiez le lien et votre connexion.';
  if (message.startsWith('invalid input')) return 'Vérifiez le nom et le lien : un lien http(s) ou webcal est attendu.';
  return 'Une erreur est survenue. Réessayez.';
};

const formatSync = (calendar: CalendarInfo): string => {
  if (!calendar.fetchedAt) return 'Jamais synchronisé';
  const date = new Date(calendar.fetchedAt);
  const time = date.toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' });
  const isToday = date.toDateString() === new Date().toDateString();
  const day = isToday ? '' : `le ${date.toLocaleDateString('fr-FR', { day: 'numeric', month: 'short' })} `;
  return `Synchronisé ${day}à ${time}`;
};

const submit = async () => {
  if (isSubmitting.value) return;
  formError.value = '';
  isSubmitting.value = true;
  try {
    await calendarApi.add({ name: name.value, url: url.value, color: color.value });
    name.value = '';
    url.value = '';
    emit('changed');
  } catch (e) {
    formError.value = describeError(e);
  } finally {
    isSubmitting.value = false;
  }
};

const startEdit = (calendar: CalendarInfo) => {
  confirmingRemovalId.value = null;
  editingId.value = calendar.id;
  editName.value = calendar.name;
  editColor.value = calendar.color;
};

const saveEdit = async () => {
  if (!editingId.value) return;
  listError.value = '';
  try {
    await calendarApi.update(editingId.value, { name: editName.value, color: editColor.value });
    editingId.value = null;
    emit('changed');
  } catch (e) {
    listError.value = describeError(e);
  }
};

const remove = async (id: string) => {
  listError.value = '';
  try {
    await calendarApi.remove(id);
    confirmingRemovalId.value = null;
    emit('changed');
  } catch (e) {
    listError.value = describeError(e);
  }
};

const handleKeyDown = (e: KeyboardEvent) => {
  if (e.key === 'Escape') emit('close');
};

onMounted(() => window.addEventListener('keydown', handleKeyDown));
onUnmounted(() => window.removeEventListener('keydown', handleKeyDown));
</script>

<template>
  <!-- Teleported: WidgetCard clips anything that overflows the card -->
  <Teleport to="body">
    <div class="fixed inset-0 z-50 flex items-center justify-center p-6">
      <div class="absolute inset-0 bg-black/40 backdrop-blur-md" @click="emit('close')"></div>

      <div
        class="relative w-full max-w-xl max-h-[85vh] overflow-y-auto custom-scrollbar backdrop-blur-2xl border shadow-2xl rounded-3xl p-8 text-slate-800 dark:text-slate-100"
        :style="{
          boxShadow: '0 25px 50px -12px rgba(0,0,0,0.5), 0 0 50px -10px var(--theme-glow)',
          backgroundColor: 'var(--modal-bg)',
          borderColor: 'var(--card-border)'
        }"
        role="dialog"
        aria-modal="true"
        aria-labelledby="calendar-connections-title"
      >
        <div class="flex justify-between items-center mb-6">
          <h2 id="calendar-connections-title" class="text-2xl font-bold text-slate-900 dark:text-white">Calendriers</h2>
          <button
            @click="emit('close')"
            class="p-2 rounded-full hover:bg-black/10 dark:hover:bg-white/10 transition-colors"
            title="Fermer"
          >
            <X class="w-6 h-6 text-slate-800 dark:text-slate-200" />
          </button>
        </div>

        <!-- Connected calendars -->
        <section class="space-y-3 mb-8">
          <h3 class="text-sm font-semibold uppercase tracking-wider text-slate-500 dark:text-slate-400">Calendriers connectés</h3>

          <p v-if="calendars.length === 0" class="text-sm text-slate-500 dark:text-slate-400">
            Aucun calendrier pour le moment. Ajoutez-en un ci-dessous.
          </p>

          <ul
            v-else
            class="rounded-2xl border divide-y divide-black/5 dark:divide-white/5"
            :style="{ backgroundColor: 'var(--card-header-bg)', borderColor: 'var(--card-border)' }"
          >
            <li v-for="calendar in calendars" :key="calendar.id" class="p-4">
              <!-- Edit mode -->
              <form v-if="editingId === calendar.id" @submit.prevent="saveEdit" class="space-y-3">
                <input
                  v-model="editName"
                  type="text"
                  maxlength="60"
                  aria-label="Nom du calendrier"
                  class="w-full bg-black/5 dark:bg-white/10 border border-black/10 dark:border-white/10 rounded-lg px-3 py-2 text-sm outline-none theme-accent-ring transition-all"
                />
                <div class="flex items-center justify-between gap-3">
                  <div class="flex items-center gap-2">
                    <button
                      v-for="option in COLORS"
                      :key="option"
                      type="button"
                      @click="editColor = option"
                      :title="option"
                      :aria-pressed="editColor === option"
                      :class="['w-6 h-6 rounded-full transition-transform', editColor === option ? 'ring-2 ring-white scale-110' : 'opacity-70 hover:opacity-100']"
                      :style="{ backgroundColor: option }"
                    ></button>
                  </div>
                  <div class="flex items-center gap-2">
                    <button type="button" @click="editingId = null" class="text-xs font-medium px-3 py-1.5 rounded-lg hover:bg-black/10 dark:hover:bg-white/10 transition-colors">
                      Annuler
                    </button>
                    <button type="submit" class="btn-theme-primary text-xs font-medium px-3 py-1.5 rounded-lg flex items-center gap-1">
                      <Check class="w-3.5 h-3.5" /> Enregistrer
                    </button>
                  </div>
                </div>
              </form>

              <!-- Read mode -->
              <div v-else class="flex items-center gap-3">
                <span class="w-3 h-3 rounded-full shrink-0" :style="{ backgroundColor: calendar.color }"></span>
                <div class="min-w-0 flex-grow">
                  <div class="text-sm font-semibold truncate">{{ calendar.name }}</div>
                  <div class="text-xs text-slate-500 dark:text-slate-400 truncate">{{ calendar.host }}</div>
                  <div v-if="calendar.lastError" class="flex items-center gap-1 text-xs text-amber-600 dark:text-amber-400 mt-0.5">
                    <TriangleAlert class="w-3 h-3 shrink-0" />
                    <span class="truncate">Dernière synchronisation échouée · {{ formatSync(calendar) }}</span>
                  </div>
                  <div v-else class="text-xs text-slate-400 dark:text-slate-500 mt-0.5">{{ formatSync(calendar) }}</div>
                </div>

                <template v-if="confirmingRemovalId === calendar.id">
                  <button @click="confirmingRemovalId = null" class="text-xs font-medium px-3 py-1.5 rounded-lg hover:bg-black/10 dark:hover:bg-white/10 transition-colors">
                    Annuler
                  </button>
                  <button @click="remove(calendar.id)" class="text-xs font-medium px-3 py-1.5 rounded-lg bg-red-500 text-white hover:bg-red-600 transition-colors">
                    Supprimer
                  </button>
                </template>
                <template v-else>
                  <button @click="startEdit(calendar)" class="p-2 rounded-lg hover:bg-black/10 dark:hover:bg-white/10 transition-colors" :title="`Modifier ${calendar.name}`">
                    <Pencil class="w-4 h-4 text-slate-500 dark:text-slate-400" />
                  </button>
                  <button @click="confirmingRemovalId = calendar.id" class="p-2 rounded-lg hover:bg-black/10 dark:hover:bg-white/10 transition-colors" :title="`Supprimer ${calendar.name}`">
                    <Trash2 class="w-4 h-4 text-slate-500 dark:text-slate-400" />
                  </button>
                </template>
              </div>
            </li>
          </ul>

          <p v-if="listError" class="text-xs text-red-600 dark:text-red-400" role="alert">{{ listError }}</p>
        </section>

        <!-- New connection -->
        <section class="space-y-3">
          <h3 class="text-sm font-semibold uppercase tracking-wider text-slate-500 dark:text-slate-400">Connecter un calendrier</h3>

          <form
            @submit.prevent="submit"
            class="p-4 rounded-2xl border space-y-4"
            :style="{ backgroundColor: 'var(--card-header-bg)', borderColor: 'var(--card-border)' }"
          >
            <div class="space-y-1.5">
              <label for="calendar-name" class="text-xs font-medium text-slate-600 dark:text-slate-300">Nom</label>
              <input
                id="calendar-name"
                v-model="name"
                type="text"
                maxlength="60"
                required
                placeholder="Travail, Perso, École…"
                class="w-full bg-black/5 dark:bg-white/10 border border-black/10 dark:border-white/10 rounded-lg px-3 py-2 text-sm outline-none theme-accent-ring transition-all placeholder-slate-400 dark:placeholder-slate-500"
              />
            </div>

            <div class="space-y-1.5">
              <label for="calendar-url" class="text-xs font-medium text-slate-600 dark:text-slate-300">Lien iCal (.ics)</label>
              <div class="flex items-center gap-2 bg-black/5 dark:bg-white/10 border border-black/10 dark:border-white/10 rounded-lg px-3 py-2 theme-accent-ring transition-all">
                <LinkIcon class="w-4 h-4 text-slate-400 shrink-0" />
                <input
                  id="calendar-url"
                  v-model="url"
                  type="text"
                  required
                  autocomplete="off"
                  spellcheck="false"
                  placeholder="https://… ou webcal://…"
                  class="bg-transparent border-none outline-none text-sm w-full placeholder-slate-400 dark:placeholder-slate-500"
                />
              </div>
              <p class="text-[11px] text-slate-500 dark:text-slate-400 leading-snug">
                Collez l'adresse d'abonnement de votre agenda (Google Agenda : « Adresse secrète au format iCal » ; Apple : « Calendrier public » ; Outlook : « Publier un calendrier »).
              </p>
            </div>

            <div class="space-y-1.5">
              <span class="text-xs font-medium text-slate-600 dark:text-slate-300">Couleur</span>
              <div class="flex items-center gap-2">
                <button
                  v-for="option in COLORS"
                  :key="option"
                  type="button"
                  @click="color = option"
                  :title="option"
                  :aria-pressed="color === option"
                  :class="['w-7 h-7 rounded-full flex items-center justify-center transition-transform', color === option ? 'ring-2 ring-white scale-110 shadow-lg' : 'opacity-70 hover:opacity-100']"
                  :style="{ backgroundColor: option }"
                >
                  <Check v-if="color === option" class="w-3.5 h-3.5 text-white drop-shadow" />
                </button>
              </div>
            </div>

            <p v-if="formError" class="text-xs text-red-600 dark:text-red-400" role="alert">{{ formError }}</p>

            <button
              type="submit"
              :disabled="isSubmitting"
              class="w-full btn-theme-primary rounded-lg py-2.5 text-sm font-medium active:scale-[0.98] disabled:opacity-60 disabled:cursor-wait"
            >
              {{ isSubmitting ? 'Connexion en cours…' : 'Connecter' }}
            </button>
          </form>
        </section>
      </div>
    </div>
  </Teleport>
</template>
