import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  AppConfig,
  AppStatus,
  BatteryInfo,
  ColorExtraction,
  MediaRequest,
  MonitorInfo,
  Profile,
} from './types';

export interface MonitorWallpaper {
  monitorId: string;
  path: string;
  fit: string;
}

export const api = {
  getConfig: () => invoke<AppConfig>('get_config'),
  saveConfig: (config: AppConfig) => invoke<AppConfig>('save_config', { config }),
  applyProfile: (id: string) => invoke<Profile>('apply_profile', { id }),
  applyWallpaper: (path: string, fit: string) => invoke<void>('apply_wallpaper', { path, fit }),
  applyMonitorWallpapers: (items: MonitorWallpaper[], fallbackFit: string) =>
    invoke<void>('apply_monitor_wallpapers', { items, fallbackFit }),
  getMonitors: () => invoke<MonitorInfo[]>('get_monitors'),
  getWallpapers: (dir: string) => invoke<string[]>('get_wallpapers', { dir }),
  scanWallpapers: () => invoke<string[]>('scan_wallpapers'),
  getBattery: () => invoke<BatteryInfo>('get_battery'),
  getForegroundApp: () => invoke<string | null>('get_foreground_app'),
  extractColors: (path: string) => invoke<ColorExtraction>('extract_colors', { path }),
  setAccent: (hex: string) => invoke<void>('set_accent', { hex }),
  setDarkMode: (dark: boolean) => invoke<void>('set_dark_mode', { dark }),
  getAccent: () => invoke<string | null>('get_accent'),
  getDarkModeState: () => invoke<boolean | null>('get_dark_mode_state'),
  getStatus: () => invoke<AppStatus>('get_status'),
  addWallpaperDir: (path: string) => invoke<void>('add_wallpaper_dir', { path }),
  removeWallpaperDir: (path: string) => invoke<void>('remove_wallpaper_dir', { path }),
  exportConfig: (path: string) => invoke<void>('export_config', { path }),
  importConfig: (path: string) => invoke<AppConfig>('import_config', { path }),
  exportProfile: (path: string, profileId: string) =>
    invoke<void>('export_profile', { path, profileId }),
  importProfile: (path: string) => invoke<Profile>('import_profile', { path }),
  setEnhancedRenderer: (enabled: boolean) => invoke<void>('set_enhanced_renderer', { enabled }),
  toggleAutomation: () => invoke<boolean>('toggle_automation'),
  rendererMedia: () => invoke<MediaRequest | null>('renderer_media'),
  showMain: () => invoke<void>('show_main'),
  openDataDir: () => invoke<void>('open_data_dir'),
  quitApp: () => invoke<void>('quit_app'),
};

export function onConfigChanged(cb: (cfg: AppConfig) => void): Promise<UnlistenFn> {
  return listen<AppConfig>('config_changed', (e) => cb(e.payload));
}

export function onWallpapersScanned(cb: () => void): Promise<UnlistenFn> {
  return listen('wallpapers_scanned', () => cb());
}

export function onProfileApplied(cb: (p: Profile) => void): Promise<UnlistenFn> {
  return listen<Profile>('profile_applied', (e) => cb(e.payload));
}

export function onWallpaperApplied(cb: (p: { path: string }) => void): Promise<UnlistenFn> {
  return listen<{ path: string }>('wallpaper_applied', (e) => cb(e.payload));
}

export function onAutomationTriggered(cb: (p: { ruleId: string; profileId: string }) => void): Promise<UnlistenFn> {
  return listen<{ ruleId: string; profileId: string }>('automation_triggered', (e) => cb(e.payload));
}

export function onSetMedia(cb: (req: MediaRequest) => void): Promise<UnlistenFn> {
  return listen<MediaRequest>('set-media', (e) => cb(e.payload));
}
