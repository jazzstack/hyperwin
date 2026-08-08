import { useEffect, useState } from 'react';
import {
  Battery,
  BatteryCharging,
  CircleDot,
  Compass,
  FolderOpen,
  Image as ImageIcon,
  Keyboard,
  Layers,
  Settings as SettingsIcon,
  Wallpaper,
  X,
  Zap,
} from 'lucide-react';
import { useApp, useToasts } from './store';
import { Profiles } from './components/Profiles';
import { Wallpapers } from './components/Wallpapers';
import { Explore } from './components/Explore';
import { Automation } from './components/Automation';
import { Hotkeys } from './components/Hotkeys';
import { Settings as SettingsPanel } from './components/Settings';

type Section = 'explore' | 'profiles' | 'wallpapers' | 'automation' | 'hotkeys' | 'settings';

const NAV: { id: Section; label: string; icon: typeof Layers }[] = [
  { id: 'explore', label: 'Explore', icon: Compass },
  { id: 'profiles', label: 'Profiles', icon: Layers },
  { id: 'wallpapers', label: 'Wallpapers', icon: Wallpaper },
  { id: 'automation', label: 'Automation', icon: Zap },
  { id: 'hotkeys', label: 'Hotkeys', icon: Keyboard },
  { id: 'settings', label: 'Settings', icon: SettingsIcon },
];

export default function App() {
  const { ready, load, watch, refreshStatus, config, status } = useApp();
  const toasts = useToasts((s) => s.toasts);
  const dismiss = useToasts((s) => s.dismiss);
  const [section, setSection] = useState<Section>('profiles');

  useEffect(() => {
    void load();
  }, [load]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    void watch().then((u) => {
      unlisten = u;
    });
    const timer = window.setInterval(() => void refreshStatus(), 10000);
    return () => {
      if (unlisten) unlisten();
      window.clearInterval(timer);
    };
  }, [watch, refreshStatus]);

  const activeProfileName =
    config?.profiles.find((p) => p.id === config.settings.activeProfileId)?.name ?? null;

  return (
    <div className="flex h-full">
      {/* Sidebar */}
      <aside className="flex w-56 shrink-0 flex-col border-r border-white/10 bg-[#0e1017]">
        <div className="flex items-center gap-2 px-4 py-4">
          <img src="/logo.jpg" alt="HyperWin" className="h-8 w-8 shrink-0 rounded-lg object-cover" />
          <div>
            <div className="text-sm font-bold text-white">HyperWin</div>
            <div className="text-[10px] text-zinc-500">theme switcher</div>
          </div>
        </div>

        <nav className="flex-1 space-y-0.5 px-2 py-2">
          {NAV.map((n) => {
            const Icon = n.icon;
            const active = section === n.id;
            return (
              <button
                key={n.id}
                type="button"
                onClick={() => setSection(n.id)}
                className={`flex w-full items-center gap-2.5 rounded-lg px-3 py-2 text-sm transition ${
                  active ? 'bg-indigo-500/20 text-indigo-200' : 'text-zinc-400 hover:bg-white/5 hover:text-zinc-200'
                }`}
              >
                <Icon size={16} />
                {n.label}
              </button>
            );
          })}
        </nav>

        <div className="border-t border-white/10 px-4 py-3 text-[10px] text-zinc-600">
          v0.1.0 · running on Windows
        </div>
      </aside>

      {/* Main */}
      <div className="flex min-w-0 flex-1 flex-col">
        <StatusBar
          activeProfile={activeProfileName}
          currentWallpaper={status?.currentWallpaper ?? null}
          enhanced={status?.enhancedRenderer ?? false}
          battery={status?.battery ?? null}
          foregroundApp={status?.foregroundApp ?? null}
        />

        <main className="min-h-0 flex-1 overflow-y-auto p-6">
          {!ready ? (
            <div className="flex h-full items-center justify-center text-sm text-zinc-500">Loading…</div>
          ) : (
            <>
              {section === 'explore' ? <Explore /> : null}
              {section === 'profiles' ? <Profiles /> : null}
              {section === 'wallpapers' ? <Wallpapers /> : null}
              {section === 'automation' ? <Automation /> : null}
              {section === 'hotkeys' ? <Hotkeys /> : null}
              {section === 'settings' ? <SettingsPanel /> : null}
            </>
          )}
        </main>
      </div>

      {/* Toasts */}
      <div className="pointer-events-none fixed right-4 top-4 z-[100] flex w-80 flex-col gap-2">
        {toasts.map((t) => (
          <div
            key={t.id}
            className={`pointer-events-auto flex items-start gap-2 rounded-lg border px-3 py-2.5 text-sm shadow-lg backdrop-blur ${
              t.kind === 'ok'
                ? 'border-emerald-500/40 bg-emerald-950/80 text-emerald-100'
                : t.kind === 'err'
                  ? 'border-rose-500/40 bg-rose-950/80 text-rose-100'
                  : 'border-indigo-500/40 bg-indigo-950/80 text-indigo-100'
            }`}
          >
            <span className="flex-1">{t.text}</span>
            <button type="button" onClick={() => dismiss(t.id)} className="text-current/60 hover:text-white">
              <X size={14} />
            </button>
          </div>
        ))}
      </div>
    </div>
  );
}

function StatusBar({
  activeProfile,
  currentWallpaper,
  enhanced,
  battery,
  foregroundApp,
}: {
  activeProfile: string | null;
  currentWallpaper: string | null;
  enhanced: boolean;
  battery: { percent: number; charging: boolean } | null;
  foregroundApp: string | null;
}) {
  const parts: { icon: typeof CircleDot; text: string; title?: string }[] = [];

  if (activeProfile) {
    parts.push({ icon: Layers, text: activeProfile, title: 'Active profile' });
  } else {
    parts.push({ icon: Layers, text: 'no profile', title: 'Active profile' });
  }

  if (currentWallpaper) {
    parts.push({
      icon: ImageIcon,
      text: currentWallpaper.startsWith('composite:') ? 'Per-monitor composite' : basename(currentWallpaper),
      title: currentWallpaper,
    });
  }

  if (enhanced) {
    parts.push({ icon: Wallpaper, text: 'enhanced renderer', title: 'Enhanced renderer active' });
  }

  return (
    <header className="flex h-12 shrink-0 items-center gap-2 overflow-x-auto border-b border-white/10 bg-white/[0.02] px-4">
      <div className="flex items-center gap-2 text-xs text-zinc-500">
        <FolderOpen size={13} />
        <span>Status</span>
      </div>
      <div className="flex flex-1 items-center gap-1 overflow-hidden">
        {parts.map((p, i) => {
          const Icon = p.icon;
          return (
            <span
              key={i}
              title={p.title}
              className="inline-flex shrink-0 items-center gap-1.5 rounded-full border border-white/10 bg-white/5 px-2.5 py-0.5 text-xs text-zinc-300"
            >
              <Icon size={12} className="text-indigo-400" />
              <span className="max-w-[200px] truncate">{p.text}</span>
            </span>
          );
        })}
        {foregroundApp ? (
          <span className="ml-auto shrink-0 inline-flex items-center gap-1.5 text-xs text-zinc-500">
            <CircleDot size={12} className="text-emerald-400" />
            {foregroundApp}
          </span>
        ) : null}
      </div>
      {battery ? (
        <span className="inline-flex shrink-0 items-center gap-1.5 text-xs text-zinc-400" title="Battery">
          {battery.charging ? <BatteryCharging size={14} className="text-emerald-400" /> : <Battery size={14} />}
          {battery.percent}%
        </span>
      ) : null}
    </header>
  );
}

function basename(p: string): string {
  const parts = p.split(/[\\/]/);
  return parts[parts.length - 1];
}
