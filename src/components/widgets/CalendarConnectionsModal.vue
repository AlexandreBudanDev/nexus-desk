<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue';
import { X, Link as LinkIcon, Trash2, Pencil, Check, TriangleAlert, LoaderCircle, ChevronDown } from 'lucide-vue-next';
import { calendarApi, type CalendarInfo } from '../../api/calendar';
import { accountsApi, type AccountInfo, type ProviderId, type ProviderInfo } from '../../api/accounts';

const props = defineProps<{
  calendars: CalendarInfo[];
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  // The list of calendars, or one of them, was modified
  (e: 'changed'): void;
}>();

const COLORS = ['#6366F1', '#22D3EE', '#10B981', '#F59E0B', '#F43F5E', '#A855F7'];
const PROVIDER_COLORS: Record<ProviderId, string> = { google: '#4285F4', microsoft: '#0078D4' };

type Panel = ProviderId | 'ics' | null;

const providers = ref<ProviderInfo[]>([]);
const accounts = ref<AccountInfo[]>([]);
const panel = ref<Panel>(null);
// Sign-in steps of a provider: credentials form, waiting for the browser, loading calendars
const providerStep = ref<'setup' | 'waiting' | 'syncing'>('setup');
const clientId = ref('');
const clientSecret = ref('');
const providerError = ref('');
const confirmingDisconnectId = ref<string | null>(null);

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

// Links are grouped by where they come from: one collapsible line per origin
const originOf = (host: string): string => {
  if (host.endsWith('icloud.com')) return 'iCloud';
  if (host.endsWith('google.com')) return 'Google Agenda';
  if (/(office365\.com|office\.com|outlook\.com|live\.com)$/.test(host)) return 'Outlook';
  return host || 'Autre';
};

const icsGroups = computed(() => {
  const groups = new Map<string, CalendarInfo[]>();
  for (const calendar of props.calendars) {
    if (calendar.source !== 'ics') continue;
    const origin = originOf(calendar.host);
    groups.set(origin, [...(groups.get(origin) ?? []), calendar]);
  }
  return [...groups].map(([origin, calendars]) => ({ origin, calendars }));
});

const expandedOrigins = ref<string[]>([]);
const toggleOrigin = (origin: string) => {
  expandedOrigins.value = expandedOrigins.value.includes(origin)
    ? expandedOrigins.value.filter((expanded) => expanded !== origin)
    : [...expandedOrigins.value, origin];
};
const calendarsOf = (accountId: string) => props.calendars.filter((calendar) => calendar.accountId === accountId);
const currentProvider = computed(() => providers.value.find((provider) => provider.id === panel.value));
const providerName = (id: ProviderId) => providers.value.find((provider) => provider.id === id)?.name ?? id;

// Backend errors are short English messages: translate the cases the user can act on
const describeError = (error: unknown): string => {
  const message = String(error);
  if (message.includes('not an iCalendar feed')) return "Ce lien ne renvoie pas un calendrier au format iCal (.ics).";
  if (message.startsWith('fetch failed')) return 'Impossible de joindre le service. Vérifiez le lien et votre connexion.';
  if (message.includes('client')) return "Renseignez les identifiants de l'application.";
  if (message.startsWith('invalid input')) return 'Vérifiez le nom et le lien : un lien http(s) ou webcal est attendu.';
  if (message.includes('timeout')) return "La connexion n'a pas été terminée à temps. Réessayez.";
  if (message.startsWith('auth failed')) return 'La connexion au compte a échoué. Vérifiez les identifiants de l\'application.';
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

const loadAccounts = async () => {
  try {
    [providers.value, accounts.value] = await Promise.all([accountsApi.providers(), accountsApi.list()]);
  } catch (e) {
    console.warn('Accounts load failed:', e);
  }
};

// Downloads the calendars of the accounts, then lets the widget reload
const syncCalendars = async () => {
  try {
    await calendarApi.refresh();
  } catch (e) {
    console.warn('Calendar refresh failed:', e);
  }
  emit('changed');
};

const connect = async (provider: ProviderId) => {
  panel.value = provider;
  providerError.value = '';
  providerStep.value = 'waiting';
  try {
    await accountsApi.connect(provider);
    providerStep.value = 'syncing';
    await loadAccounts();
    await syncCalendars();
    panel.value = null;
  } catch (e) {
    // Cancelling is a choice, not an error to report. The panel stays open either way, so the
    // credentials can be corrected when the provider's page rejected them.
    providerError.value = String(e).includes('cancelled') ? '' : describeError(e);
    providerStep.value = 'setup';
  }
};

const chooseProvider = (provider: ProviderInfo) => {
  if (providerStep.value !== 'setup' && panel.value) return;
  providerError.value = '';
  if (provider.configured) {
    connect(provider.id);
  } else {
    clientId.value = '';
    clientSecret.value = '';
    providerStep.value = 'setup';
    panel.value = provider.id;
  }
};

const saveProviderAndConnect = async () => {
  const provider = currentProvider.value;
  if (!provider) return;
  providerError.value = '';
  try {
    await accountsApi.configureProvider(provider.id, clientId.value, clientSecret.value || undefined);
    clientSecret.value = '';
    await loadAccounts();
  } catch (e) {
    providerError.value = describeError(e);
    return;
  }
  await connect(provider.id);
};

const editProviderSetup = () => {
  const provider = currentProvider.value;
  if (!provider) return;
  clientId.value = '';
  clientSecret.value = '';
  providerError.value = '';
  provider.configured = false;
};

const cancelConnect = () => accountsApi.cancelConnect().catch((e) => console.warn('Cancel failed:', e));

const disconnect = async (id: string) => {
  listError.value = '';
  try {
    await accountsApi.remove(id);
    confirmingDisconnectId.value = null;
    await loadAccounts();
    await syncCalendars();
  } catch (e) {
    listError.value = describeError(e);
  }
};

const toggleCalendar = async (calendar: CalendarInfo) => {
  listError.value = '';
  try {
    await calendarApi.setEnabled(calendar.id, !calendar.enabled);
    emit('changed');
    // A calendar that was never displayed has no events yet
    if (!calendar.enabled) await syncCalendars();
  } catch (e) {
    listError.value = describeError(e);
  }
};

const submit = async () => {
  if (isSubmitting.value) return;
  formError.value = '';
  isSubmitting.value = true;
  try {
    const added = await calendarApi.add({ name: name.value, url: url.value, color: color.value });
    // Show where the new calendar landed
    const origin = originOf(added.host);
    if (!expandedOrigins.value.includes(origin)) toggleOrigin(origin);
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

const close = () => {
  if (providerStep.value === 'waiting') cancelConnect();
  emit('close');
};

const handleKeyDown = (e: KeyboardEvent) => {
  if (e.key === 'Escape') close();
};

onMounted(() => {
  window.addEventListener('keydown', handleKeyDown);
  loadAccounts();
});
onUnmounted(() => window.removeEventListener('keydown', handleKeyDown));
</script>

<template>
  <!-- Teleported: WidgetCard clips anything that overflows the card -->
  <Teleport to="body">
    <div class="fixed inset-0 z-50 flex items-center justify-center p-6">
      <div class="absolute inset-0 bg-black/40 backdrop-blur-md" @click="close"></div>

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
            @click="close"
            class="p-2 rounded-full hover:bg-black/10 dark:hover:bg-white/10 transition-colors"
            title="Fermer"
          >
            <X class="w-6 h-6 text-slate-800 dark:text-slate-200" />
          </button>
        </div>

        <!-- Connected accounts -->
        <section v-if="accounts.length > 0" class="space-y-3 mb-8">
          <h3 class="text-sm font-semibold uppercase tracking-wider text-slate-500 dark:text-slate-400">Comptes connectés</h3>

          <div
            v-for="account in accounts"
            :key="account.id"
            class="rounded-2xl border overflow-hidden"
            :style="{ backgroundColor: 'var(--card-header-bg)', borderColor: 'var(--card-border)' }"
          >
            <div class="flex items-center gap-3 p-4">
              <span
                class="w-8 h-8 rounded-full shrink-0 flex items-center justify-center text-sm font-bold text-white"
                :style="{ backgroundColor: PROVIDER_COLORS[account.provider] }"
                aria-hidden="true"
              >{{ providerName(account.provider).charAt(0) }}</span>
              <div class="min-w-0 flex-grow">
                <div class="text-sm font-semibold truncate">{{ account.email }}</div>
                <div v-if="account.needsReconnect" class="flex items-center gap-1 text-xs text-amber-600 dark:text-amber-400">
                  <TriangleAlert class="w-3 h-3 shrink-0" /> Reconnexion nécessaire
                </div>
                <div v-else class="text-xs text-slate-500 dark:text-slate-400">{{ providerName(account.provider) }}</div>
              </div>

              <template v-if="confirmingDisconnectId === account.id">
                <button @click="confirmingDisconnectId = null" class="text-xs font-medium px-3 py-1.5 rounded-lg hover:bg-black/10 dark:hover:bg-white/10 transition-colors">
                  Annuler
                </button>
                <button @click="disconnect(account.id)" class="text-xs font-medium px-3 py-1.5 rounded-lg bg-red-500 text-white hover:bg-red-600 transition-colors">
                  Déconnecter
                </button>
              </template>
              <template v-else>
                <button
                  v-if="account.needsReconnect"
                  @click="connect(account.provider)"
                  class="btn-theme-primary text-xs font-medium px-3 py-1.5 rounded-lg"
                >
                  Reconnecter
                </button>
                <button @click="confirmingDisconnectId = account.id" class="text-xs font-medium px-3 py-1.5 rounded-lg hover:bg-black/10 dark:hover:bg-white/10 transition-colors text-slate-600 dark:text-slate-300">
                  Déconnecter
                </button>
              </template>
            </div>

            <!-- Calendars of the account: pick the ones to display -->
            <ul v-if="calendarsOf(account.id).length > 0" class="border-t border-black/5 dark:border-white/5 divide-y divide-black/5 dark:divide-white/5">
              <li v-for="calendar in calendarsOf(account.id)" :key="calendar.id" class="flex items-center gap-3 px-4 py-2.5">
                <span class="w-2.5 h-2.5 rounded-full shrink-0" :style="{ backgroundColor: calendar.color }"></span>
                <div class="min-w-0 flex-grow">
                  <div class="text-sm truncate">{{ calendar.name }}</div>
                  <div v-if="calendar.enabled && calendar.lastError" class="flex items-center gap-1 text-[11px] text-amber-600 dark:text-amber-400">
                    <TriangleAlert class="w-3 h-3 shrink-0" /> Dernière synchronisation échouée
                  </div>
                </div>
                <button
                  @click="toggleCalendar(calendar)"
                  class="relative inline-flex h-5 w-9 shrink-0 cursor-pointer rounded-full border-2 border-transparent transition-colors duration-200 ease-in-out focus:outline-none bg-slate-300 dark:bg-slate-700"
                  :style="calendar.enabled ? { backgroundColor: 'var(--theme-accent)' } : {}"
                  role="switch"
                  :aria-checked="calendar.enabled"
                  :aria-label="`Afficher ${calendar.name}`"
                >
                  <span
                    aria-hidden="true"
                    :class="['pointer-events-none inline-block h-4 w-4 transform rounded-full bg-white shadow transition duration-200 ease-in-out', calendar.enabled ? 'translate-x-4' : 'translate-x-0']"
                  />
                </button>
              </li>
            </ul>
          </div>
        </section>

        <!-- iCal subscriptions -->
        <section v-if="icsGroups.length > 0" class="space-y-3 mb-8">
          <h3 class="text-sm font-semibold uppercase tracking-wider text-slate-500 dark:text-slate-400">Abonnements iCal</h3>

          <div
            v-for="group in icsGroups"
            :key="group.origin"
            class="rounded-2xl border overflow-hidden"
            :style="{ backgroundColor: 'var(--card-header-bg)', borderColor: 'var(--card-border)' }"
          >
            <button
              type="button"
              @click="toggleOrigin(group.origin)"
              :aria-expanded="expandedOrigins.includes(group.origin)"
              class="w-full flex items-center gap-3 p-4 text-left hover:bg-black/5 dark:hover:bg-white/5 transition-colors"
            >
              <LinkIcon class="w-4 h-4 text-slate-500 dark:text-slate-400 shrink-0" />
              <div class="min-w-0 flex-grow">
                <div class="text-sm font-semibold truncate">{{ group.origin }}</div>
                <div class="text-xs text-slate-500 dark:text-slate-400">
                  {{ group.calendars.length === 1 ? '1 calendrier' : `${group.calendars.length} calendriers` }}
                </div>
              </div>
              <TriangleAlert v-if="group.calendars.some((calendar) => calendar.lastError)" class="w-4 h-4 text-amber-500 shrink-0" />
              <span class="flex items-center gap-1 shrink-0" aria-hidden="true">
                <span v-for="calendar in group.calendars" :key="calendar.id" class="w-2.5 h-2.5 rounded-full" :style="{ backgroundColor: calendar.color }"></span>
              </span>
              <ChevronDown :class="['w-4 h-4 text-slate-500 dark:text-slate-400 shrink-0 transition-transform', expandedOrigins.includes(group.origin) ? 'rotate-180' : '']" />
            </button>

          <ul
            v-if="expandedOrigins.includes(group.origin)"
            class="border-t border-black/5 dark:border-white/5 divide-y divide-black/5 dark:divide-white/5"
          >
            <li v-for="calendar in group.calendars" :key="calendar.id" class="p-4">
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
          </div>

        </section>

        <p v-if="listError" class="text-xs text-red-600 dark:text-red-400 -mt-4 mb-8" role="alert">{{ listError }}</p>

        <!-- New connection -->
        <section class="space-y-3">
          <h3 class="text-sm font-semibold uppercase tracking-wider text-slate-500 dark:text-slate-400">Ajouter un compte</h3>
          <p class="text-xs text-slate-500 dark:text-slate-400 -mt-1">
            Vous pouvez connecter plusieurs comptes du même fournisseur.
          </p>

          <div class="grid grid-cols-2 gap-2">
            <button
              v-for="provider in providers"
              :key="provider.id"
              type="button"
              @click="chooseProvider(provider)"
              :aria-pressed="panel === provider.id"
              :class="['flex items-center justify-center gap-2 rounded-xl border px-3 py-2.5 text-sm font-medium transition-colors hover:bg-black/5 dark:hover:bg-white/10', panel === provider.id ? '' : '']"
              :style="{ backgroundColor: 'var(--card-header-bg)', borderColor: panel === provider.id ? 'var(--theme-accent)' : 'var(--card-border)' }"
            >
              <span class="w-5 h-5 rounded-full flex items-center justify-center text-[11px] font-bold text-white" :style="{ backgroundColor: PROVIDER_COLORS[provider.id] }" aria-hidden="true">{{ provider.name.charAt(0) }}</span>
              {{ provider.name }}
            </button>
            <button
              type="button"
              @click="panel = panel === 'ics' ? null : 'ics'"
              :aria-pressed="panel === 'ics'"
              class="flex items-center justify-center gap-2 rounded-xl border px-3 py-2.5 text-sm font-medium transition-colors hover:bg-black/5 dark:hover:bg-white/10"
              :style="{ backgroundColor: 'var(--card-header-bg)', borderColor: panel === 'ics' ? 'var(--theme-accent)' : 'var(--card-border)' }"
            >
              <LinkIcon class="w-4 h-4 text-slate-500 dark:text-slate-400" />
              Lien iCal
            </button>
          </div>

          <!-- Provider sign-in -->
          <div
            v-if="currentProvider"
            class="p-4 rounded-2xl border space-y-4"
            :style="{ backgroundColor: 'var(--card-header-bg)', borderColor: 'var(--card-border)' }"
          >
            <div v-if="providerStep !== 'setup'" class="flex items-center gap-3 text-sm">
              <LoaderCircle class="w-5 h-5 shrink-0 animate-spin theme-accent-text" />
              <span v-if="providerStep === 'waiting'" class="flex-grow">
                Terminez la connexion {{ currentProvider.name }} dans votre navigateur, puis revenez ici.
                <span class="block text-xs text-slate-500 dark:text-slate-400 mt-0.5">
                  Si la page affiche une erreur, annulez puis modifiez les identifiants.
                </span>
              </span>
              <span v-else class="flex-grow">Récupération de vos agendas…</span>
              <button
                v-if="providerStep === 'waiting'"
                type="button"
                @click="cancelConnect"
                class="text-xs font-medium px-3 py-1.5 rounded-lg hover:bg-black/10 dark:hover:bg-white/10 transition-colors"
              >
                Annuler
              </button>
            </div>

            <!-- One-time setup of the application credentials -->
            <form v-else-if="!currentProvider.configured" @submit.prevent="saveProviderAndConnect" class="space-y-4">
              <p class="text-xs text-slate-600 dark:text-slate-300 leading-snug">
                Première connexion {{ currentProvider.name }} : collez les identifiants de l'application créée chez {{ currentProvider.name }}. Ils sont enregistrés sur cet ordinateur et ne seront plus demandés.
              </p>
              <div class="space-y-1.5">
                <label for="provider-client-id" class="text-xs font-medium text-slate-600 dark:text-slate-300">
                  {{ currentProvider.id === 'google' ? 'ID client' : "ID d'application (client)" }}
                </label>
                <input
                  id="provider-client-id"
                  v-model="clientId"
                  type="text"
                  required
                  autocomplete="off"
                  spellcheck="false"
                  class="w-full bg-black/5 dark:bg-white/10 border border-black/10 dark:border-white/10 rounded-lg px-3 py-2 text-sm outline-none theme-accent-ring transition-all"
                />
              </div>
              <div v-if="currentProvider.needsSecret" class="space-y-1.5">
                <label for="provider-client-secret" class="text-xs font-medium text-slate-600 dark:text-slate-300">Code secret du client</label>
                <input
                  id="provider-client-secret"
                  v-model="clientSecret"
                  type="password"
                  required
                  autocomplete="off"
                  class="w-full bg-black/5 dark:bg-white/10 border border-black/10 dark:border-white/10 rounded-lg px-3 py-2 text-sm outline-none theme-accent-ring transition-all"
                />
              </div>
              <button type="submit" class="w-full btn-theme-primary rounded-lg py-2.5 text-sm font-medium active:scale-[0.98]">
                Enregistrer et se connecter
              </button>
            </form>

            <div v-else class="flex items-center justify-between gap-3">
              <button type="button" @click="connect(currentProvider.id)" class="btn-theme-primary rounded-lg px-4 py-2 text-sm font-medium active:scale-[0.98]">
                {{ accounts.some((account) => account.provider === currentProvider?.id) ? `Ajouter un autre compte ${currentProvider.name}` : `Se connecter avec ${currentProvider.name}` }}
              </button>
              <button type="button" @click="editProviderSetup" class="text-xs text-slate-500 dark:text-slate-400 hover:underline">
                Modifier les identifiants
              </button>
            </div>

            <p v-if="providerError" class="text-xs text-red-600 dark:text-red-400" role="alert">{{ providerError }}</p>
          </div>

          <form
            v-if="panel === 'ics'"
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
                Pour iCloud, Outlook et les autres agendas : collez l'adresse d'abonnement du calendrier (iCloud : partager en « Calendrier public » ; Outlook : « Publier un calendrier », lien ICS).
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
              {{ isSubmitting ? 'Vérification du lien…' : 'Ajouter' }}
            </button>
          </form>
        </section>
      </div>
    </div>
  </Teleport>
</template>
