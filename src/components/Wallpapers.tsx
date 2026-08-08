import { useState } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import { FolderOpen, FolderPlus, ImageIcon, Monitor as MonitorIcon, X } from 'lucide-react';
import { convertFileSrc } from '@tauri-apps/api/core';
import { api } from '../api';
import { useApp, useToasts } from '../store';
import { Button, Card, EmptyState, Modal, SectionHeader, Select } from './ui';
import { FIT_MODES } from '../types';

export function Wallpapers() {
  const { config, wallpapers, monitors, refreshWallpapers } = useApp();
  const toast = useToasts((s) => s.push);
  const [applyFit, setApplyFit] = useState('fill');
  const [perMonitor, setPerMonitor] = useState<string | null>(null);

  if (!config) return null;

  const refresh = async () => {
    await refreshWallpapers();
    toast('info', `Found ${wallpapers.length} wallpapers`);
  };

  const addDir = async () => {
    let path: string | null = null;
    try {
      const res = await open({ title: 'Add wallpaper folder', directory: true, multiple: false });
      path = typeof res === 'string' ? res : null;
    } catch (e) {
      toast('err', `Folder picker failed: ${e}`);
      return;
    }
    if (!path) return;
    try {
      await api.addWallpaperDir(path);
      toast('ok', `Added ${path}`);
    } catch (e) {
      toast('err', `${e}`);
    }
  };

  const removeDir = async (dir: string) => {
    try {
      await api.removeWallpaperDir(dir);
    } catch (e) {
      toast('err', `${e}`);
    }
  };

  const applyWallpaper = async (path: string) => {
    try {
      await api.applyWallpaper(path, applyFit);
      toast('ok', `Applied ${basename(path)}`);
    } catch (e) {
      toast('err', `${e}`);
    }
  };

  return (
    <div>
      <SectionHeader
        title="Wallpapers"
        subtitle="Browse scanned wallpapers and apply them instantly."
        actions={
          <>
            <Select
              value={applyFit}
              onChange={setApplyFit}
              options={FIT_MODES.map((f) => ({ value: f.value, label: `Fit: ${f.label}` }))}
            />
          <Button onClick={() => void refresh()}>Refresh</Button>
          <Button onClick={() => void addDir()} variant="primary">
            <FolderPlus size={16} /> Add folder
          </Button>
          </>
        }
      />

      <div className="mb-5 flex flex-wrap gap-2">
        {config.wallpaperDirs.map((d) => (
          <span
            key={d}
            className="inline-flex items-center gap-1.5 rounded-full border border-white/10 bg-white/5 px-3 py-1 text-xs text-zinc-300"
          >
            <FolderOpen size={13} className="text-amber-300/80" />
            <span className="max-w-[320px] truncate">{d}</span>
            <button
              type="button"
              onClick={() => void removeDir(d)}
              className="text-zinc-500 hover:text-rose-400"
              title="Remove folder"
            >
              <X size={13} />
            </button>
          </span>
        ))}
        {config.wallpaperDirs.length === 0 ? (
          <span className="text-xs text-zinc-600">No folders added yet — add one to scan wallpapers.</span>
        ) : null}
      </div>

      {wallpapers.length === 0 ? (
        <Card>
          <EmptyState
            icon={<ImageIcon className="text-indigo-400" size={36} />}
            text="No wallpapers found in the configured folders."
          />
        </Card>
      ) : (
        <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5">
          {wallpapers.map((w) => (
            <WallpaperTile
              key={w}
              path={w}
              active={config.settings.currentWallpaper === w}
              onApply={() => void applyWallpaper(w)}
              onPerMonitor={() => setPerMonitor(w)}
            />
          ))}
        </div>
      )}

      {perMonitor ? (
        <PerMonitorModal
          path={perMonitor}
          monitors={monitors}
          wallpapers={wallpapers}
          defaultFit={applyFit}
          onClose={() => setPerMonitor(null)}
        />
      ) : null}
    </div>
  );
}

function basename(p: string): string {
  const parts = p.split(/[\\/]/);
  return parts[parts.length - 1];
}

function WallpaperTile({
  path,
  active,
  onApply,
  onPerMonitor,
}: {
  path: string;
  active: boolean;
  onApply: () => void;
  onPerMonitor: () => void;
}) {
  const isVideo = /\.(mp4|webm|mov)$/i.test(path);
  return (
    <div
      className={`group relative aspect-video overflow-hidden rounded-lg border transition ${
        active ? 'border-indigo-500 ring-2 ring-indigo-500/40' : 'border-white/10 hover:border-white/30'
      }`}
      onClick={onApply}
      role="button"
      title={path}
    >
      {isVideo ? (
        <video src={convertFileSrc(path)} muted loop autoPlay playsInline className="h-full w-full object-cover" />
      ) : (
        <img src={convertFileSrc(path)} alt="" loading="lazy" className="h-full w-full object-cover" />
      )}
      <div className="absolute inset-0 flex items-end justify-between bg-gradient-to-t from-black/80 via-transparent to-transparent p-2 opacity-0 transition group-hover:opacity-100">
        <span className="truncate text-[10px] text-zinc-200">{basename(path)}</span>
        <button
          type="button"
          onClick={(e) => {
            e.stopPropagation();
            onPerMonitor();
          }}
          title="Set per monitor"
          className="rounded bg-white/15 p-1 text-white hover:bg-white/30"
        >
          <MonitorIcon size={13} />
        </button>
      </div>
      {active ? (
        <span className="absolute left-1.5 top-1.5 rounded bg-indigo-500/80 px-1.5 py-0.5 text-[9px] font-semibold text-white">
          current
        </span>
      ) : null}
    </div>
  );
}

function PerMonitorModal({
  path,
  monitors,
  wallpapers,
  defaultFit,
  onClose,
}: {
  path: string;
  monitors: { id: string; name: string; deviceName: string }[];
  wallpapers: string[];
  defaultFit: string;
  onClose: () => void;
}) {
  const toast = useToasts((s) => s.push);
  const [assignments, setAssignments] = useState<Record<string, string>>(() => {
    const init: Record<string, string> = {};
    for (const m of monitors) init[m.id] = path;
    return init;
  });
  const [fit, setFit] = useState(defaultFit);

  const apply = async () => {
    const items = monitors.map((m) => ({ monitorId: m.id, path: assignments[m.id] ?? path, fit }));
    try {
      await api.applyMonitorWallpapers(items, fit);
      toast('ok', 'Applied per-monitor wallpapers');
      onClose();
    } catch (e) {
      toast('err', `${e}`);
    }
  };

  return (
    <Modal
      title="Set per-monitor wallpapers"
      onClose={onClose}
      footer={
        <>
          <Button onClick={onClose}>Cancel</Button>
          <Button variant="primary" onClick={() => void apply()}>
            Apply to displays
          </Button>
        </>
      }
    >
      <div className="space-y-3">
        <div className="flex items-center gap-2">
          <span className="text-xs text-zinc-500">Fit:</span>
          <Select value={fit} onChange={setFit} options={FIT_MODES.map((f) => ({ value: f.value, label: f.label }))} />
        </div>
        {monitors.length === 0 ? (
          <p className="text-sm text-zinc-500">No monitors detected.</p>
        ) : (
          monitors.map((m) => (
            <div key={m.id} className="rounded-lg border border-white/10 bg-black/20 p-3">
              <div className="mb-1.5 flex items-center gap-2">
                <MonitorIcon size={14} className="text-indigo-400" />
                <span className="text-sm font-medium text-zinc-200">{m.name || m.deviceName}</span>
              </div>
              <select
                value={assignments[m.id] ?? path}
                onChange={(e) => setAssignments((a) => ({ ...a, [m.id]: e.target.value }))}
                className="w-full rounded-lg border border-white/10 bg-black/30 px-3 py-1.5 text-sm text-zinc-100 outline-none focus:border-indigo-500"
              >
                {wallpapers.map((w) => (
                  <option key={w} value={w}>
                    {basename(w)}
                  </option>
                ))}
              </select>
            </div>
          ))
        )}
      </div>
    </Modal>
  );
}
