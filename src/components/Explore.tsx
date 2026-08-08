import { useCallback, useEffect, useRef, useState } from 'react';
import {
  Check,
  Download,
  Globe,
  Heart,
  Loader2,
  Monitor as MonitorIcon,
  Palette,
  Search,
  SlidersHorizontal,
} from 'lucide-react';
import { api } from '../api';
import { fetchTopWallpapers, downloadWallpaper, getCachedResults } from '../services/wallhaven';
import { useApp, useToasts } from '../store';
import { Button, Card, EmptyState, Field, Modal, Select, TextInput } from './ui';
import {
  FIT_MODES,
  WALLHAVEN_COLORS,
  WALLHAVEN_RANGES,
  WALLHAVEN_RESOLUTIONS,
  type WallhavenItem,
} from '../types';

interface Filters {
  range: string;
  query: string;
  colors: string[];
  resolution: string;
}

const EMPTY_FILTERS: Filters = { range: '1M', query: '', colors: [], resolution: '' };

function filtersEqual(a: Filters, b: Filters): boolean {
  return (
    a.range === b.range &&
    a.query === b.query &&
    a.resolution === b.resolution &&
    a.colors.length === b.colors.length &&
    a.colors.every((c, i) => c === b.colors[i])
  );
}

export function Explore() {
  const { config } = useApp();
  const toast = useToasts((s) => s.push);

  const [filters, setFilters] = useState<Filters>(EMPTY_FILTERS);
  const [appliedFilters, setAppliedFilters] = useState<Filters>(EMPTY_FILTERS);
  const [items, setItems] = useState<WallhavenItem[]>([]);
  const [page, setPage] = useState(1);
  const [lastPage, setLastPage] = useState(1);
  const [total, setTotal] = useState(0);
  const [loading, setLoading] = useState(false);
  const [loadingMore, setLoadingMore] = useState(false);
  const [cachedAt, setCachedAt] = useState<number | null>(null);
  const [rateLeft, setRateLeft] = useState<number | null>(null);
  const [showFilters, setShowFilters] = useState(false);
  const [fit, setFit] = useState('fill');
  const [syncAccent, setSyncAccent] = useState(true);
  const [detail, setDetail] = useState<WallhavenItem | null>(null);
  const [busyId, setBusyId] = useState<string | null>(null);

  const sentinelRef = useRef<HTMLDivElement | null>(null);
  const busyRef = useRef(false);
  busyRef.current = busyId !== null;
  const prefetchTimer = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => {
    return () => {
      if (prefetchTimer.current) clearTimeout(prefetchTimer.current);
    };
  }, []);

  const purity = config?.settings.wallhavenApiKey
    ? config.settings.wallhavenAllowSketchy
      ? '110'
      : '100'
    : '100';

  const runSearch = useCallback(
    async (f: Filters, targetPage: number, append: boolean) => {
      if (busyRef.current) return;
      busyRef.current = true;
      if (append) setLoadingMore(true);
      else setLoading(true);
      try {
        const res = await fetchTopWallpapers({
          page: targetPage,
          range: f.range,
          query: f.query,
          colors: f.colors,
          resolution: f.resolution,
          purity,
        });
        setItems((prev) => (append ? dedupe([...prev, ...res.items]) : res.items));
        setPage(res.currentPage);
        setLastPage(res.lastPage);
        setTotal(res.total);
        setRateLeft(res.rateLimitRemaining);
        if (!append) setCachedAt(null);

        // Warm the backend cache for the next page so scrolling feels instant.
        if (res.currentPage < res.lastPage) {
          if (prefetchTimer.current) clearTimeout(prefetchTimer.current);
          const next = res.currentPage + 1;
          prefetchTimer.current = setTimeout(() => {
            if (busyRef.current) return;
            void fetchTopWallpapers({
              page: next,
              range: f.range,
              query: f.query,
              colors: f.colors,
              resolution: f.resolution,
              purity,
              prefetch: true,
            }).catch(() => undefined);
          }, 900);
        }
      } catch (e) {
        toast('err', `${e}`);
      } finally {
        busyRef.current = false;
        setLoading(false);
        setLoadingMore(false);
      }
    },
    [toast, purity],
  );

  // Initial load: cached results first (offline / instant), then fresh page 1.
  // Runs once on mount; later changes go through runSearch directly.
  useEffect(() => {
    let cancelled = false;
    void getCachedResults()
      .then((cached) => {
        if (cancelled || !cached) return;
        setItems(cached.page.items);
        setPage(cached.page.currentPage);
        setLastPage(cached.page.lastPage);
        setTotal(cached.page.total);
        setCachedAt(cached.fetchedAt);
      })
      .catch(() => undefined)
      .finally(() => {
        if (!cancelled) void runSearch(EMPTY_FILTERS, 1, false);
      });
    return () => {
      cancelled = true;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Infinite scroll
  useEffect(() => {
    const el = sentinelRef.current;
    if (!el) return;
    const observer = new IntersectionObserver(
      (entries) => {
        const entry = entries[0];
        if (entry.isIntersecting && !loading && !loadingMore && page < lastPage) {
          void runSearch(appliedFilters, page + 1, true);
        }
      },
      { rootMargin: '600px' },
    );
    observer.observe(el);
    return () => observer.disconnect();
  }, [loading, loadingMore, page, lastPage, runSearch, appliedFilters]);

  const applyFilters = () => {
    if (prefetchTimer.current) clearTimeout(prefetchTimer.current);
    setItems([]);
    setCachedAt(null);
    setAppliedFilters(filters);
    void runSearch(filters, 1, false);
  };

  const resetFilters = () => {
    if (prefetchTimer.current) clearTimeout(prefetchTimer.current);
    setFilters(EMPTY_FILTERS);
    setAppliedFilters(EMPTY_FILTERS);
    setItems([]);
    void runSearch(EMPTY_FILTERS, 1, false);
  };

  const toggleColor = (hex: string) => {
    setFilters((f) => {
      const has = f.colors.includes(hex);
      const colors = has ? f.colors.filter((c) => c !== hex) : [...f.colors, hex].slice(0, 2);
      return { ...f, colors };
    });
  };

  const applyItem = async (item: WallhavenItem) => {
    if (busyRef.current) return;
    setBusyId(item.id);
    try {
      const path = await downloadWallpaper(item.path);
      await api.applyWallpaper(path, fit);
      if (syncAccent) {
        try {
          const cx = await api.extractColors(path);
          if (cx && cx.accent) await api.setAccent(cx.accent);
        } catch {
          /* accent sync is best-effort */
        }
      }
      toast('ok', `Applied Wallhaven wallpaper ${item.id}`);
      setDetail(null);
    } catch (e) {
      toast('err', `${e}`);
    } finally {
      setBusyId(null);
    }
  };

  const downloadOnly = async (item: WallhavenItem) => {
    if (busyRef.current) return;
    setBusyId(item.id);
    try {
      const path = await downloadWallpaper(item.path);
      toast('ok', `Saved to ${path}`);
    } catch (e) {
      toast('err', `${e}`);
    } finally {
      setBusyId(null);
    }
  };

  if (!config) return null;

  return (
    <div>
      <div className="mb-5">
        <div className="flex items-start justify-between gap-4">
          <div>
            <h2 className="text-xl font-semibold text-white">Explore</h2>
            <p className="mt-1 text-sm text-zinc-400">
              Top wallpapers from Wallhaven — click to preview, apply or download.
              {cachedAt ? (
                <span className="ml-2 text-xs text-amber-300/80">showing cached results</span>
              ) : null}
            </p>
          </div>
          <div className="flex shrink-0 items-center gap-2">
            {rateLeft !== null ? (
              <span className="text-xs text-zinc-500" title="Wallhaven API requests remaining this minute">
                {rateLeft} reqs left
              </span>
            ) : null}
            <Select
              value={fit}
              onChange={setFit}
              options={FIT_MODES.map((f) => ({ value: f.value, label: `Fit: ${f.label}` }))}
            />
            <label className="inline-flex items-center gap-1.5 text-xs text-zinc-400">
              <input
                type="checkbox"
                checked={syncAccent}
                onChange={(e) => setSyncAccent(e.target.checked)}
                className="accent-indigo-500"
              />
              Sync accent
            </label>
            <Button onClick={() => setShowFilters((s) => !s)} variant={showFilters ? 'primary' : 'secondary'}>
              <SlidersHorizontal size={15} /> Filters
            </Button>
          </div>
        </div>

        {showFilters ? (
          <Card className="mt-4 p-4">
            <div className="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-4">
              <Field label="Time range">
                <Select
                  value={filters.range}
                  onChange={(v) => setFilters((f) => ({ ...f, range: v }))}
                  options={WALLHAVEN_RANGES.map((r) => ({ value: r.value, label: r.label }))}
                />
              </Field>
              <Field label="Resolution">
                <Select
                  value={filters.resolution}
                  onChange={(v) => setFilters((f) => ({ ...f, resolution: v }))}
                  options={WALLHAVEN_RESOLUTIONS.map((r) => ({ value: r.value, label: r.label }))}
                />
              </Field>
              <div className="md:col-span-2">
                <Field label="Search query">
                  <div className="flex gap-2">
                    <TextInput
                      value={filters.query}
                      onChange={(v) => setFilters((f) => ({ ...f, query: v }))}
                      placeholder="e.g. mountains, cyberpunk, nature…"
                      onKeyDown={(e) => e.key === 'Enter' && applyFilters()}
                    />
                    <Button onClick={applyFilters} variant="primary">
                      <Search size={15} />
                    </Button>
                  </div>
                </Field>
              </div>
            </div>

            <div className="mt-4">
              <div className="mb-1.5 flex items-center gap-2 text-xs font-medium uppercase tracking-wide text-zinc-500">
                <Palette size={13} /> Dominant color (up to 2)
              </div>
              <div className="flex flex-wrap gap-1.5">
                {WALLHAVEN_COLORS.map((c) => {
                  const active = filters.colors.includes(c.hex);
                  return (
                    <button
                      key={c.hex}
                      type="button"
                      title={c.label}
                      onClick={() => toggleColor(c.hex)}
                      className={`h-7 w-7 rounded-full border-2 transition ${
                        active ? 'scale-110 border-indigo-400' : 'border-white/20 hover:scale-105'
                      }`}
                      style={{ backgroundColor: `#${c.hex}` }}
                    >
                      {active ? <Check size={14} className="mx-auto text-white drop-shadow" /> : null}
                    </button>
                  );
                })}
              </div>
            </div>

            <div className="mt-4 flex items-center gap-2">
              <Button onClick={applyFilters} variant="primary" disabled={filtersEqual(filters, appliedFilters)}>
                Apply filters
              </Button>
              <Button onClick={resetFilters}>Reset</Button>
            </div>
          </Card>
        ) : null}
      </div>

      {loading ? (
        <div className="flex items-center justify-center gap-2 py-20 text-zinc-500">
          <Loader2 size={20} className="animate-spin" /> Loading top wallpapers…
        </div>
      ) : items.length === 0 ? (
        <Card>
          <EmptyState
            icon={<Globe className="text-indigo-400" size={36} />}
            text="No wallpapers matched. Try different filters or check your connection."
          />
        </Card>
      ) : (
        <>
          <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5">
            {items.map((item) => (
              <WallhavenCard
                key={item.id}
                item={item}
                busy={busyId === item.id}
                onOpen={() => setDetail(item)}
                onApply={() => void applyItem(item)}
                onDownload={() => void downloadOnly(item)}
              />
            ))}
          </div>
          <div ref={sentinelRef} className="h-16" />
          {loadingMore ? (
            <div className="flex items-center justify-center gap-2 py-6 text-zinc-500">
              <Loader2 size={18} className="animate-spin" /> Loading more…
            </div>
          ) : null}
          <p className="mt-2 text-center text-xs text-zinc-600">
            {total > 0 ? `${total} wallpapers` : ''} · page {page} of {lastPage}
          </p>
        </>
      )}

      {detail ? (
        <DetailModal
          item={detail}
          busy={busyId === detail.id}
          fit={fit}
          onClose={() => setDetail(null)}
          onApply={() => void applyItem(detail)}
          onDownload={() => void downloadOnly(detail)}
        />
      ) : null}
    </div>
  );
}

function dedupe(items: WallhavenItem[]): WallhavenItem[] {
  const seen = new Set<string>();
  return items.filter((i) => {
    if (seen.has(i.id)) return false;
    seen.add(i.id);
    return true;
  });
}

function WallhavenCard({
  item,
  busy,
  onOpen,
  onApply,
  onDownload,
}: {
  item: WallhavenItem;
  busy: boolean;
  onOpen: () => void;
  onApply: () => void;
  onDownload: () => void;
}) {
  return (
    <div className="group relative aspect-video overflow-hidden rounded-lg border border-white/10 transition hover:border-white/30">
      <div
        className="absolute inset-0 cursor-pointer"
        onClick={onOpen}
        role="button"
        title={`${item.resolution} · ${item.id}`}
      >
        <img
          src={item.thumbs.large}
          alt={item.id}
          loading="lazy"
          className="h-full w-full object-cover transition duration-300 group-hover:scale-105"
        />
        <div className="absolute inset-x-0 top-0 flex items-center justify-between p-1.5 text-[10px] text-zinc-200">
          <span className="rounded bg-black/40 px-1.5 py-0.5">{item.resolution}</span>
          <span className="inline-flex items-center gap-1 rounded bg-black/40 px-1.5 py-0.5">
            <Heart size={9} className="fill-amber-400 text-amber-400" /> {item.favorites.toLocaleString()}
          </span>
        </div>
        {item.purity !== 'sfw' ? (
          <span className="absolute left-1.5 bottom-1.5 rounded bg-rose-500/80 px-1.5 py-0.5 text-[9px] font-semibold text-white">
            {item.purity}
          </span>
        ) : null}
      </div>
      <div className="absolute inset-x-0 bottom-0 flex items-center gap-1 bg-gradient-to-t from-black/80 to-transparent p-2 opacity-0 transition group-hover:opacity-100">
        <Button onClick={onApply} variant="primary" className="flex-1 !py-1 text-xs" disabled={busy}>
          {busy ? <Loader2 size={13} className="animate-spin" /> : <Check size={13} />} Apply
        </Button>
        <Button onClick={onDownload} className="!py-1" disabled={busy} title="Download only">
          <Download size={13} />
        </Button>
      </div>
    </div>
  );
}

function DetailModal({
  item,
  busy,
  fit,
  onClose,
  onApply,
  onDownload,
}: {
  item: WallhavenItem;
  busy: boolean;
  fit: string;
  onClose: () => void;
  onApply: () => void;
  onDownload: () => void;
}) {
  return (
    <Modal
      title={`${item.id} · ${item.resolution}`}
      onClose={onClose}
      footer={
        <>
          <Button onClick={onDownload} disabled={busy}>
            <Download size={15} /> Download
          </Button>
          <Button onClick={onApply} variant="primary" disabled={busy}>
            {busy ? <Loader2 size={15} className="animate-spin" /> : <Check size={15} />} Apply (fit: {fit})
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-3">
        <img
          src={item.path}
          alt={item.id}
          loading="lazy"
          className="max-h-[55vh] w-full rounded-lg border border-white/10 object-contain"
        />
        <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-zinc-400">
          <span className="inline-flex items-center gap-1">
            <MonitorIcon size={13} /> {item.width}×{item.height}
          </span>
          <span className="inline-flex items-center gap-1">
            <Heart size={13} className="fill-amber-400 text-amber-400" /> {item.favorites.toLocaleString()}
          </span>
          <span>{(item.fileSize / 1024 / 1024).toFixed(1)} MB</span>
          <span className="capitalize">
            {item.category} · {item.purity}
          </span>
          {item.colors.length ? (
            <span className="inline-flex items-center gap-1">
              {item.colors.map((c) => (
                <span
                  key={c}
                  className="h-3.5 w-3.5 rounded-full border border-white/20"
                  style={{ backgroundColor: c }}
                  title={c}
                />
              ))}
            </span>
          ) : null}
        </div>
        <a href={item.url} target="_blank" className="text-xs text-indigo-300 underline hover:text-indigo-200">
          View on Wallhaven ↗
        </a>
      </div>
    </Modal>
  );
}
