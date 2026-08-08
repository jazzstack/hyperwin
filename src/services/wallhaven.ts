import { invoke } from '@tauri-apps/api/core';
import type {
  CachedWallhavenPage,
  WallhavenItem,
  WallhavenPage,
} from '../types';

export interface WallhavenFilters {
  page?: number;
  range?: string;
  query?: string;
  colors?: string[];
  resolution?: string;
  purity?: string;
  prefetch?: boolean;
}

export function fetchTopWallpapers(filters: WallhavenFilters = {}): Promise<WallhavenPage> {
  return invoke<WallhavenPage>('wallhaven_search', {
    args: {
      page: filters.page ?? 1,
      range: filters.range ?? '1M',
      query: filters.query ?? '',
      colors: filters.colors?.length ? filters.colors : null,
      resolution: filters.resolution ?? '',
      purity: filters.purity ?? '100',
      prefetch: filters.prefetch ?? false,
    },
  });
}

export function getWallpaperById(id: string): Promise<WallhavenItem> {
  return invoke<WallhavenItem>('wallhaven_get_by_id', { id });
}

export function downloadWallpaper(url: string, savePath?: string): Promise<string> {
  return invoke<string>('wallhaven_download', { url, savePath: savePath ?? null });
}

export function getCachedResults(): Promise<CachedWallhavenPage | null> {
  return invoke<CachedWallhavenPage | null>('wallhaven_cached');
}
