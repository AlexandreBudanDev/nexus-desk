import { call, isTauri } from './backend';

export type ProviderId = 'google' | 'microsoft';

export interface ProviderInfo {
  id: ProviderId;
  name: string;
  // False until the OAuth client of the provider has been entered once
  configured: boolean;
  needsSecret: boolean;
}

export interface AccountInfo {
  id: string;
  provider: ProviderId;
  email: string;
  // Access was revoked or expired: the user has to sign in again
  needsReconnect: boolean;
}

export interface AccountsApi {
  providers(): Promise<ProviderInfo[]>;
  configureProvider(provider: ProviderId, clientId: string, clientSecret?: string): Promise<void>;
  list(): Promise<AccountInfo[]>;
  /** Opens the provider sign-in page in the browser; resolves once the user is back. */
  connect(provider: ProviderId): Promise<AccountInfo>;
  cancelConnect(): Promise<void>;
  remove(id: string): Promise<void>;
}

const tauriApi: AccountsApi = {
  providers: () => call<ProviderInfo[]>('account_providers'),
  configureProvider: (provider, clientId, clientSecret) =>
    call<void>('account_configure_provider', { provider, clientId, clientSecret: clientSecret ?? null }),
  list: () => call<AccountInfo[]>('account_list'),
  connect: (provider) => call<AccountInfo>('account_connect', { provider }),
  cancelConnect: () => call<void>('account_cancel_connect'),
  remove: (id) => call<void>('account_remove', { id }),
};

// Browser preview: no real sign-in, an example account is created after a short delay
const previewProviders: ProviderInfo[] = [
  { id: 'google', name: 'Google', configured: false, needsSecret: true },
  { id: 'microsoft', name: 'Microsoft', configured: false, needsSecret: false },
];
export let previewAccounts: AccountInfo[] = [];
let cancelPreviewConnect: (() => void) | null = null;

const previewApi: AccountsApi = {
  providers: async () => previewProviders.map((provider) => ({ ...provider })),
  configureProvider: async (provider, clientId) => {
    if (!clientId.trim()) throw 'invalid input: client id is empty';
    previewProviders.find((p) => p.id === provider)!.configured = true;
  },
  list: async () => previewAccounts.map((account) => ({ ...account })),
  connect: (provider) =>
    new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        // Each sign-in adds another example account, as picking a different address would
        const rank = previewAccounts.filter((a) => a.provider === provider).length + 1;
        const email = `exemple${rank > 1 ? rank : ''}@${provider === 'google' ? 'gmail.com' : 'ynov.com'}`;
        const account: AccountInfo = { id: crypto.randomUUID(), provider, email, needsReconnect: false };
        previewAccounts.push(account);
        resolve({ ...account });
      }, 1200);
      cancelPreviewConnect = () => {
        clearTimeout(timer);
        reject('cancelled');
      };
    }),
  cancelConnect: async () => cancelPreviewConnect?.(),
  remove: async (id) => {
    previewAccounts = previewAccounts.filter((account) => account.id !== id);
  },
};

export const accountsApi: AccountsApi = isTauri() ? tauriApi : previewApi;
