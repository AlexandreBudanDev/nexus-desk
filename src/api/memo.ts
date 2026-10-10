import { call, isTauri } from './backend';

export interface MemoApi {
  get(): Promise<string>;
  save(content: string): Promise<void>;
}

const tauriApi: MemoApi = {
  get: () => call<string>('memo_get'),
  save: (content) => call<void>('memo_save', { content }),
};

let previewContent = '';
const previewApi: MemoApi = {
  get: async () => previewContent,
  save: async (content) => {
    previewContent = content;
  },
};

export const memoApi: MemoApi = isTauri() ? tauriApi : previewApi;
