export interface MonitorInfo {
  id: string;
  name: string;
  deviceName: string;
  x: number;
  y: number;
  width: number;
  height: number;
  isPrimary: boolean;
}

export interface BatteryInfo {
  acLineStatus: number;
  batteryFlag: number;
  percent: number;
  charging: boolean;
}

export interface PaletteColor {
  hex: string;
  ratio: number;
}

export interface ColorExtraction {
  accent: string;
  palette: PaletteColor[];
}

export interface MediaRequest {
  path: string;
  fit: string;
  transition: string;
}

export interface AppStatus {
  currentWallpaper: string | null;
  activeProfileId: string | null;
  automationEnabled: boolean;
  transition: string;
  enhancedRenderer: boolean;
  battery: BatteryInfo;
  foregroundApp: string | null;
  monitors: MonitorInfo[];
}

export interface Profile {
  id: string;
  name: string;
  description: string | null;
  wallpaper: string | null;
  wallpaperPerMonitor: Record<string, string> | null;
  fitMode: string;
  accentColor: string | null;
  darkMode: boolean | null;
  applyAccent: boolean;
  applyDarkMode: boolean;
  transition: string | null;
  tags: string[];
  pinned: boolean;
}

export type RuleKind =
  | { kind: 'time'; start: string; end: string; days: number[] }
  | { kind: 'appFocus'; apps: string[] }
  | { kind: 'battery'; levelBelow: number };

export interface TriggerRule {
  id: string;
  name: string;
  profileId: string;
  kind: RuleKind;
  enabled: boolean;
  cooldownSecs: number;
}

export interface AutomationConfig {
  rules: TriggerRule[];
}

export interface HotkeyConfig {
  nextWallpaper: string;
  prevWallpaper: string;
  cycleProfile: string;
  toggleAutomation: string;
}

export interface Settings {
  startOnLogin: boolean;
  automationEnabled: boolean;
  transition: string;
  trayShowProfiles: boolean;
  closeToTray: boolean;
  applyProfileOnStartup: string | null;
  activeProfileId: string | null;
  activeAccent: string | null;
  activeDarkMode: boolean | null;
  currentWallpaper: string | null;
  enhancedRenderer: boolean;
  wallhavenApiKey: string | null;
  wallhavenAllowSketchy: boolean;
}

export interface AppConfig {
  version: number;
  settings: Settings;
  profiles: Profile[];
  automation: AutomationConfig;
  hotkeys: HotkeyConfig;
  wallpaperDirs: string[];
}

export interface WallhavenThumbs {
  large: string;
  original: string;
  small: string;
}

export interface WallhavenItem {
  id: string;
  url: string;
  width: number;
  height: number;
  resolution: string;
  path: string;
  colors: string[];
  thumbs: WallhavenThumbs;
  category: string;
  purity: string;
  favorites: number;
  fileSize: number;
}

export interface WallhavenPage {
  items: WallhavenItem[];
  currentPage: number;
  lastPage: number;
  total: number;
  rateLimitRemaining: number | null;
}

export interface CachedWallhavenPage {
  fetchedAt: number;
  queryUrl: string;
  page: WallhavenPage;
}

export const WALLHAVEN_RANGES = [
  { value: '1d', label: '24 hours' },
  { value: '3d', label: '3 days' },
  { value: '1w', label: '1 week' },
  { value: '1M', label: '1 month' },
  { value: '3M', label: '3 months' },
  { value: '6M', label: '6 months' },
  { value: '1y', label: '1 year' },
] as const;

export const WALLHAVEN_RESOLUTIONS = [
  { value: '', label: 'Any resolution' },
  { value: '1920x1080', label: '1920×1080' },
  { value: '2560x1440', label: '2560×1440' },
  { value: '3840x2160', label: '3840×2160' },
] as const;

export const WALLHAVEN_COLORS = [
  { hex: 'ff0000', label: 'Red' },
  { hex: 'ff8c00', label: 'Orange' },
  { hex: 'ffff00', label: 'Yellow' },
  { hex: '00ff00', label: 'Green' },
  { hex: '00bfff', label: 'Cyan' },
  { hex: '0000ff', label: 'Blue' },
  { hex: '8a2be2', label: 'Purple' },
  { hex: 'ff1493', label: 'Pink' },
  { hex: 'a0522d', label: 'Brown' },
  { hex: 'ffffff', label: 'White' },
  { hex: '000000', label: 'Black' },
  { hex: '808080', label: 'Gray' },
] as const;

export const FIT_MODES = [
  { value: 'fill', label: 'Fill' },
  { value: 'fit', label: 'Fit' },
  { value: 'stretch', label: 'Stretch' },
  { value: 'center', label: 'Center' },
  { value: 'span', label: 'Span (all monitors)' },
] as const;

export const TRANSITIONS = [
  { value: 'instant', label: 'Instant' },
  { value: 'fade', label: 'Fade' },
  { value: 'crossfade', label: 'Crossfade' },
  { value: 'slide', label: 'Slide' },
  { value: 'zoom', label: 'Zoom' },
  { value: 'wipe', label: 'Wipe' },
] as const;

export const DAY_LABELS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];

export function newId(): string {
  if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
    return crypto.randomUUID();
  }
  return `id-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 10)}`;
}
