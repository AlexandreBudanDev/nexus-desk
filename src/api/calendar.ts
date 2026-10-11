import { call, isTauri } from './backend';
import { previewAccounts } from './accounts';

export interface CalendarInfo {
  id: string;
  name: string;
  color: string;
  // 'ics' for a subscription link, otherwise the provider of the account it belongs to
  source: 'ics' | 'google' | 'microsoft';
  accountId: string | null;
  enabled: boolean;
  // Only the host of the subscription link is exposed, never the link itself
  host: string;
  fetchedAt: number | null;
  lastError: string | null;
}

export interface CalendarEvent {
  id: string;
  calendarId: string;
  calendarName: string;
  color: string;
  title: string;
  // Milliseconds since the Unix epoch
  start: number;
  end: number;
  allDay: boolean;
  location: string | null;
  category: string | null;
}

export interface CalendarInput {
  name: string;
  url: string;
  color: string;
}

export interface CalendarApi {
  list(): Promise<CalendarInfo[]>;
  add(input: CalendarInput): Promise<CalendarInfo>;
  update(id: string, input: Pick<CalendarInput, 'name' | 'color'>): Promise<void>;
  remove(id: string): Promise<void>;
  setEnabled(id: string, enabled: boolean): Promise<void>;
  /** Syncs connected accounts and downloads every calendar again; returns their new status. */
  refresh(): Promise<CalendarInfo[]>;
  /** Events of the local day `date` (`YYYY-MM-DD`), all-day events first. */
  events(date: string): Promise<CalendarEvent[]>;
}

const tauriApi: CalendarApi = {
  list: () => call<CalendarInfo[]>('calendar_list'),
  add: (input) => call<CalendarInfo>('calendar_add', { ...input }),
  update: (id, input) => call<void>('calendar_update', { id, ...input }),
  remove: (id) => call<void>('calendar_remove', { id }),
  setEnabled: (id, enabled) => call<void>('calendar_set_enabled', { id, enabled }),
  refresh: () => call<CalendarInfo[]>('calendar_refresh'),
  events: (date) => call<CalendarEvent[]>('calendar_events', { date }),
};

// Browser preview: calendars live in memory and every calendar gets the same sample day
let previewCalendars: CalendarInfo[] = [];

const previewEvents = (calendar: CalendarInfo, date: string): CalendarEvent[] => {
  const at = (hours: number, minutes = 0) => new Date(`${date}T00:00:00`).setHours(hours, minutes);
  const base = { calendarId: calendar.id, calendarName: calendar.name, color: calendar.color, location: null };
  return [
    { ...base, id: `${calendar.id}:day`, title: 'Exemple sur la journée', start: at(0), end: at(24), allDay: true, category: null },
    { ...base, id: `${calendar.id}:am`, title: 'Exemple du matin', start: at(9, 30), end: at(10), allDay: false, category: 'Réunion' },
    { ...base, id: `${calendar.id}:pm`, title: "Exemple de l'après-midi", start: at(14), end: at(15, 30), allDay: false, category: null, location: 'Salle 2' },
  ];
};

const previewApi: CalendarApi = {
  list: async () => previewCalendars.map((calendar) => ({ ...calendar })),
  add: async ({ name, url, color }) => {
    let host: string;
    try {
      host = new URL(url.trim().replace(/^webcal:\/\//i, 'https://')).host;
    } catch {
      throw 'invalid input: calendar link is not a valid URL';
    }
    if (!name.trim()) throw 'invalid input: calendar name is empty';
    const calendar: CalendarInfo = {
      id: crypto.randomUUID(), name: name.trim(), color, source: 'ics', accountId: null, enabled: true,
      host, fetchedAt: Date.now(), lastError: null,
    };
    previewCalendars.push(calendar);
    return { ...calendar };
  },
  update: async (id, { name, color }) => {
    const calendar = previewCalendars.find((c) => c.id === id);
    if (calendar) Object.assign(calendar, { name: name.trim(), color });
  },
  remove: async (id) => {
    previewCalendars = previewCalendars.filter((c) => c.id !== id);
  },
  setEnabled: async (id, enabled) => {
    const calendar = previewCalendars.find((c) => c.id === id);
    if (calendar) calendar.enabled = enabled;
  },
  refresh: async () => {
    // Mirror the backend: each connected account brings its calendars, and takes them away
    previewCalendars = previewCalendars.filter(
      (calendar) => !calendar.accountId || previewAccounts.some((account) => account.id === calendar.accountId),
    );
    for (const account of previewAccounts) {
      if (previewCalendars.some((calendar) => calendar.accountId === account.id)) continue;
      const base = { source: account.provider, accountId: account.id, host: '', fetchedAt: null, lastError: null };
      previewCalendars.push(
        { ...base, id: crypto.randomUUID(), name: account.email, color: '#6366F1', enabled: true },
        { ...base, id: crypto.randomUUID(), name: 'Jours fériés', color: '#10B981', enabled: false },
      );
    }
    previewCalendars.forEach((calendar) => (calendar.fetchedAt = Date.now()));
    return previewCalendars.map((calendar) => ({ ...calendar }));
  },
  events: async (date) =>
    previewCalendars
      .filter((calendar) => calendar.enabled)
      .flatMap((calendar) => previewEvents(calendar, date))
      .sort((a, b) => Number(b.allDay) - Number(a.allDay) || a.start - b.start),
};

export const calendarApi: CalendarApi = isTauri() ? tauriApi : previewApi;
