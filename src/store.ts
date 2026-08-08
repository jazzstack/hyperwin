import { create } from 'zustand';
import { api, onAutomationTriggered, onConfigChanged, onProfileApplied, onWallpaperApplied, onWallpapersScanned } from './api';
import type { AppConfig, AppStatus, MonitorInfo } from './types';

export type ToastKind = 'ok' | 'err' | 'info';

interface Toast {
  id: number;
  kind: ToastKind;
  text: string;
}

interface ToastState {
  toasts: Toast[];
  push: (kind: ToastKind, text: string) => void;
  dismiss: (id: number) => void;
}

let toastSeq = 0;

export const useToasts = create<ToastState>((set) => ({
  toasts: [],
  push: (kind, text) => {
    const id = ++toastSeq;
    set((s) => ({ toasts: [...s.toasts, { id, kind, text }] }));
    window.setTimeout(() => {
      set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) }));
    }, 3500);
  },
  dismiss: (id) => set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) })),
}));

interface AppStore {
  config: AppConfig | null;
  status: AppStatus | null;
  wallpapers: string[];
  monitors: MonitorInfo[];
  ready: boolean;
  load: () => Promise<void>;
  refreshStatus: () => Promise<void>;
  refreshWallpapers: () => Promise<void>;
  replaceConfig: (cfg: AppConfig) => void;
  saveConfig: (cfg: AppConfig) => Promise<void>;
  watch: () => Promise<() => void>;
}

export const useApp = create<AppStore>((set, get) => ({
  config: null,
  status: null,
  wallpapers: [],
  monitors: [],
  ready: false,

  load: async () => {
    try {
      const [config, status, monitors, wallpapers] = await Promise.all([
        api.getConfig(),
        api.getStatus(),
        api.getMonitors(),
        api.scanWallpapers(),
      ]);
      set({ config, status, monitors, wallpapers, ready: true });
    } catch (e) {
      set({ ready: true });
      useToasts.getState().push('err', `Failed to load app state: ${e}`);
    }
  },

  refreshStatus: async () => {
    try {
      const status = await api.getStatus();
      set({ status });
    } catch {
      /* ignore transient poll failures */
    }
  },

  refreshWallpapers: async () => {
    try {
      const wallpapers = await api.scanWallpapers();
      set({ wallpapers });
    } catch {
      /* ignore */
    }
  },

  replaceConfig: (cfg) => {
    set({ config: cfg });
    void get().refreshStatus();
  },

  saveConfig: async (cfg) => {
    try {
      const saved = await api.saveConfig(cfg);
      set({ config: saved });
      void get().refreshStatus();
    } catch (e) {
      useToasts.getState().push('err', `${e}`);
      throw e;
    }
  },

  watch: async () => {
    const unlisteners = await Promise.all([
      onConfigChanged((cfg) => {
        set({ config: cfg });
        void get().refreshStatus();
      }),
      onWallpapersScanned(() => void get().refreshWallpapers()),
      onProfileApplied((p) => {
        useToasts.getState().push('ok', `Applied profile “${p.name}”`);
        void get().refreshStatus();
      }),
      onWallpaperApplied(() => void get().refreshStatus()),
      onAutomationTriggered(({ profileId }) => {
        const name =
          get().config?.profiles.find((p) => p.id === profileId)?.name ?? profileId;
        useToasts.getState().push('info', `Automation applied profile “${name}”`);
        void get().refreshStatus();
      }),
    ]);
    return () => {
      for (const u of unlisteners) void u();
    };
  },
}));
