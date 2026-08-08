import { useState } from 'react';
import { open, save } from '@tauri-apps/plugin-dialog';
import { ImageIcon, MapPin, Pencil, Pin, PinOff, Plus, Sparkles, Star, Trash2 } from 'lucide-react';
import { convertFileSrc } from '@tauri-apps/api/core';
import { api } from '../api';
import { useApp, useToasts } from '../store';
import { Button, Card, EmptyState, Field, Modal, SectionHeader, Select, Tag, TextInput, Toggle } from './ui';
import { FIT_MODES, TRANSITIONS, newId, type Profile } from '../types';

export function Profiles() {
  const { config, saveConfig } = useApp();
  const toast = useToasts((s) => s.push);
  const [editing, setEditing] = useState<Profile | null>(null);
  const [creating, setCreating] = useState(false);

  if (!config) return null;

  const profiles = config.profiles;

  const openNew = () => {
    setEditing({
      id: newId(),
      name: '',
      description: null,
      wallpaper: null,
      wallpaperPerMonitor: null,
      fitMode: 'fill',
      accentColor: null,
      darkMode: null,
      applyAccent: false,
      applyDarkMode: false,
      transition: null,
      tags: [],
      pinned: false,
    });
    setCreating(true);
  };

  const close = () => {
    setEditing(null);
    setCreating(false);
  };

  const upsert = async (p: Profile) => {
    const next = { ...config };
    const idx = next.profiles.findIndex((x) => x.id === p.id);
    if (idx >= 0) next.profiles[idx] = p;
    else next.profiles.push(p);
    try {
      await saveConfig(next);
      toast('ok', creating ? `Created profile “${p.name}”` : `Saved profile “${p.name}”`);
      close();
    } catch {
      /* toast already pushed */
    }
  };

  const remove = async (p: Profile) => {
    const next = { ...config };
    next.profiles = next.profiles.filter((x) => x.id !== p.id);
    await saveConfig(next);
    toast('ok', `Deleted profile “${p.name}”`);
  };

  const togglePin = async (p: Profile) => {
    const next = { ...config };
    const idx = next.profiles.findIndex((x) => x.id === p.id);
    next.profiles[idx] = { ...p, pinned: !p.pinned };
    await saveConfig(next);
  };

  const applyProfile = async (id: string) => {
    try {
      await api.applyProfile(id);
    } catch (e) {
      toast('err', `${e}`);
    }
  };

  const importProfile = async () => {
    let path: string | null = null;
    try {
      const res = await open({
        title: 'Import profile',
        multiple: false,
        filters: [{ name: 'HyperWin profile', extensions: ['json'] }],
      });
      path = typeof res === 'string' ? res : null;
    } catch (e) {
      toast('err', `File picker failed: ${e}`);
      return;
    }
    if (!path) return;
    try {
      await api.importProfile(path);
      toast('ok', 'Profile imported');
    } catch (e) {
      toast('err', `${e}`);
    }
  };

  const exportProfile = async (p: Profile) => {
    let path: string | null = null;
    try {
      const res = await save({
        title: 'Export profile',
        defaultPath: `${p.name.replace(/[^\w.-]+/g, '_')}.json`,
        filters: [{ name: 'HyperWin profile', extensions: ['json'] }],
      });
      path = res;
    } catch (e) {
      toast('err', `Save dialog failed: ${e}`);
      return;
    }
    if (!path) return;
    try {
      await api.exportProfile(path, p.id);
      toast('ok', 'Profile exported');
    } catch (e) {
      toast('err', `${e}`);
    }
  };

  return (
    <div>
      <SectionHeader
        title="Profiles"
        subtitle="One-click theme bundles: wallpaper, accent color and dark mode."
        actions={
          <>
            <Button onClick={importProfile}>Import</Button>
            <Button onClick={openNew} variant="primary">
              <Plus size={16} /> New profile
            </Button>
          </>
        }
      />

      {profiles.length === 0 ? (
        <Card>
          <EmptyState
            icon={<Sparkles className="text-indigo-400" size={36} />}
            text="No profiles yet. Create one to bundle a wallpaper, accent and dark mode."
          />
        </Card>
      ) : (
        <div className="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3">
          {[...profiles]
            .sort((a, b) => Number(b.pinned) - Number(a.pinned))
            .map((p) => (
              <ProfileCard
                key={p.id}
                profile={p}
                active={config.settings.activeProfileId === p.id}
                onApply={() => void applyProfile(p.id)}
                onEdit={() => {
                  setEditing(p);
                  setCreating(false);
                }}
                onDelete={() => void remove(p)}
                onPin={() => void togglePin(p)}
                onExport={() => void exportProfile(p)}
              />
            ))}
        </div>
      )}

      {editing ? (
        <ProfileEditor
          profile={editing}
          creating={creating}
          onCancel={close}
          onSave={(p) => void upsert(p)}
        />
      ) : null}
    </div>
  );
}

function ProfileCard({
  profile,
  active,
  onApply,
  onEdit,
  onDelete,
  onPin,
  onExport,
}: {
  profile: Profile;
  active: boolean;
  onApply: () => void;
  onEdit: () => void;
  onDelete: () => void;
  onPin: () => void;
  onExport: () => void;
}) {
  const thumb = profile.wallpaper && !profile.wallpaper.startsWith('composite:') ? convertFileSrc(profile.wallpaper) : null;
  const perMonitor = profile.wallpaperPerMonitor && Object.keys(profile.wallpaperPerMonitor).length > 0;

  return (
    <Card className={`flex flex-col p-4 ${active ? 'ring-1 ring-indigo-500' : ''}`}>
      <div className="flex items-start gap-3">
        <div className="flex h-16 w-16 shrink-0 items-center justify-center overflow-hidden rounded-lg border border-white/10 bg-black/40">
          {thumb ? (
            <img src={thumb} alt="" className="h-full w-full object-cover" />
          ) : (
            <ImageIcon className="text-zinc-600" size={22} />
          )}
        </div>
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-1.5">
            <span className="truncate font-semibold text-white">{profile.name || 'Untitled'}</span>
            {profile.pinned ? <Star size={14} className="shrink-0 fill-amber-400 text-amber-400" /> : null}
            {active ? (
              <span className="shrink-0 rounded-full bg-indigo-500/20 px-2 py-0.5 text-[10px] font-medium text-indigo-300">
                active
              </span>
            ) : null}
          </div>
          <div className="mt-1 flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-zinc-500">
            <span>{perMonitor ? 'per-monitor' : profile.wallpaper ? 'wallpaper set' : 'no wallpaper'}</span>
            {profile.applyAccent ? <span>accent</span> : null}
            {profile.applyDarkMode && profile.darkMode !== null ? (
              <span>{profile.darkMode ? 'dark' : 'light'}</span>
            ) : null}
          </div>
        </div>
      </div>

      {profile.description ? <p className="mt-3 line-clamp-2 text-sm text-zinc-400">{profile.description}</p> : null}
      {profile.tags.length > 0 ? (
        <div className="mt-3 flex flex-wrap gap-1">
          {profile.tags.map((t) => (
            <Tag key={t}>{t}</Tag>
          ))}
        </div>
      ) : null}

      <div className="mt-4 flex items-center gap-1.5 border-t border-white/5 pt-3">
        <Button onClick={onApply} variant="primary" className="flex-1">
          Apply
        </Button>
        <Button onClick={onEdit} title="Edit">
          <Pencil size={15} />
        </Button>
        <Button onClick={onPin} title={profile.pinned ? 'Unpin' : 'Pin'}>
          {profile.pinned ? <PinOff size={15} /> : <Pin size={15} />}
        </Button>
        <Button onClick={onExport} title="Export">
          <MapPin size={15} className="rotate-45" />
        </Button>
        <Button onClick={onDelete} title="Delete" variant="ghost">
          <Trash2 size={15} className="text-rose-400" />
        </Button>
      </div>
    </Card>
  );
}

function ProfileEditor({
  profile,
  creating,
  onCancel,
  onSave,
}: {
  profile: Profile;
  creating: boolean;
  onCancel: () => void;
  onSave: (p: Profile) => void;
}) {
  const { wallpapers, monitors } = useApp();
  const toast = useToasts((s) => s.push);
  const [draft, setDraft] = useState<Profile>(profile);
  const [tagInput, setTagInput] = useState('');
  const [perMonitorOpen, setPerMonitorOpen] = useState(false);

  const set = (patch: Partial<Profile>) => setDraft((d) => ({ ...d, ...patch }));

  const browse = async () => {
    let path: string | null = null;
    try {
      const res = await open({
        title: 'Choose wallpaper',
        multiple: false,
        filters: [
          { name: 'Images', extensions: ['png', 'jpg', 'jpeg', 'webp', 'gif'] },
          { name: 'Videos', extensions: ['mp4', 'webm', 'mov'] },
        ],
      });
      path = typeof res === 'string' ? res : null;
    } catch (e) {
      toast('err', `File picker failed: ${e}`);
      return;
    }
    if (path) set({ wallpaper: path });
  };

  const addTag = () => {
    const t = tagInput.trim();
    if (!t || draft.tags.includes(t)) return;
    set({ tags: [...draft.tags, t] });
    setTagInput('');
  };

  const setMonitorPath = (monitorId: string, path: string) => {
    const map = { ...(draft.wallpaperPerMonitor ?? {}) };
    if (path) map[monitorId] = path;
    else delete map[monitorId];
    set({ wallpaperPerMonitor: Object.keys(map).length ? map : null });
  };

  const perMonitorPaths = draft.wallpaperPerMonitor ?? {};

  return (
    <Modal
      title={creating ? 'New profile' : `Edit profile`}
      onClose={onCancel}
      footer={
        <>
          <Button onClick={onCancel}>Cancel</Button>
          <Button
            variant="primary"
            disabled={!draft.name.trim()}
            onClick={() =>
              onSave({
                ...draft,
                description: draft.description?.trim() ? draft.description.trim() : null,
                tags: draft.tags,
              })
            }
          >
            {creating ? 'Create' : 'Save'}
          </Button>
        </>
      }
    >
      <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
        <Field label="Name">
          <TextInput value={draft.name} onChange={(v) => set({ name: v })} placeholder="e.g. Work" />
        </Field>
        <Field label="Description">
          <TextInput value={draft.description ?? ''} onChange={(v) => set({ description: v })} placeholder="Optional" />
        </Field>
      </div>

      <div className="mt-4 grid grid-cols-1 gap-4 md:grid-cols-2">
        <Field label="Fit mode">
          <Select
            value={draft.fitMode}
            onChange={(v) => set({ fitMode: v })}
            options={FIT_MODES.map((f) => ({ value: f.value, label: f.label }))}
          />
        </Field>
        <Field label="Transition override">
          <Select
            value={draft.transition ?? ''}
            onChange={(v) => set({ transition: v || null })}
            options={[{ value: '', label: 'Default transition' }, ...TRANSITIONS.map((t) => ({ value: t.value, label: t.label }))]}
          />
        </Field>
      </div>

      <div className="mt-4">
        <Field label="Wallpaper">
          <div className="flex gap-2">
            <TextInput value={draft.wallpaper ?? ''} onChange={(v) => set({ wallpaper: v })} placeholder="Path or pick from library" />
            <Button onClick={() => void browse()}>Browse…</Button>
          </div>
        </Field>
      </div>

      <div className="mt-3">
        <Button variant="ghost" onClick={() => setPerMonitorOpen((o) => !o)}>
          Per-monitor wallpapers ({Object.keys(perMonitorPaths).length})
        </Button>
      </div>

      {perMonitorOpen ? (
        <div className="mt-2 space-y-2 rounded-lg border border-white/10 bg-black/20 p-3">
          {monitors.map((m) => (
            <div key={m.id} className="flex items-center gap-2">
              <span className="w-40 truncate text-xs text-zinc-400">
                {m.name || m.deviceName}
              </span>
              <TextInput
                value={perMonitorPaths[m.id] ?? ''}
                placeholder="Wallpaper path"
                onChange={(v) => setMonitorPath(m.id, v)}
                className="text-xs"
              />
            </div>
          ))}
          <p className="text-[11px] text-zinc-600">Applies per monitor only when more than one display is active.</p>
        </div>
      ) : null}

      <div className="mt-4 grid grid-cols-1 gap-4 md:grid-cols-2">
        <Card className="p-3">
          <Toggle checked={draft.applyAccent} onChange={(v) => set({ applyAccent: v })} label="Apply accent color" />
          <div className="mt-2 flex items-center gap-2">
            <input
              type="color"
              value={draft.accentColor ?? '#6366f1'}
              onChange={(e) => set({ accentColor: e.target.value })}
              disabled={!draft.applyAccent}
              className="h-8 w-10 cursor-pointer rounded border border-white/10 bg-transparent disabled:opacity-40"
            />
            <TextInput value={draft.accentColor ?? ''} onChange={(v) => set({ accentColor: v })} placeholder="#6366f1" disabled={!draft.applyAccent} className="text-xs" />
          </div>
        </Card>

        <Card className="p-3">
          <Toggle checked={draft.applyDarkMode} onChange={(v) => set({ applyDarkMode: v })} label="Apply dark / light mode" />
          <div className="mt-2">
            <Select
              value={draft.darkMode === null ? '' : String(draft.darkMode)}
              onChange={(v) => set({ darkMode: v === '' ? null : v === 'true' })}
              disabled={!draft.applyDarkMode}
              options={[
                { value: '', label: 'Don’t change' },
                { value: 'true', label: 'Dark mode' },
                { value: 'false', label: 'Light mode' },
              ]}
              className="w-full"
            />
          </div>
        </Card>
      </div>

      <div className="mt-4">
        <Field label="Tags">
          <div className="flex gap-2">
            <TextInput value={tagInput} onChange={setTagInput} placeholder="Add tag, press Enter" onKeyDown={(e) => e.key === 'Enter' && (e.preventDefault(), addTag())} />
            <Button onClick={addTag}>Add</Button>
          </div>
          {draft.tags.length > 0 ? (
            <div className="mt-2 flex flex-wrap gap-1">
              {draft.tags.map((t) => (
                <Tag key={t} onRemove={() => set({ tags: draft.tags.filter((x) => x !== t) })}>
                  {t}
                </Tag>
              ))}
            </div>
          ) : null}
        </Field>
      </div>

      <div className="mt-4">
        <div className="mb-1.5 text-xs font-medium uppercase tracking-wide text-zinc-500">From library</div>
        <div className="grid max-h-56 grid-cols-4 gap-2 overflow-y-auto pr-1 sm:grid-cols-6">
          {wallpapers.map((w) => {
            const isVideo = /\.(mp4|webm|mov)$/i.test(w);
            const selected = draft.wallpaper === w;
            return (
              <button
                key={w}
                type="button"
                onClick={() => set({ wallpaper: w })}
                title={w}
                className={`group relative aspect-video overflow-hidden rounded-md border transition ${
                  selected ? 'border-indigo-500 ring-2 ring-indigo-500/40' : 'border-white/10 hover:border-white/30'
                }`}
              >
                {isVideo ? (
                  <video src={convertFileSrc(w)} muted className="h-full w-full object-cover" />
                ) : (
                  <img src={convertFileSrc(w)} alt="" loading="lazy" className="h-full w-full object-cover" />
                )}
                {selected ? <div className="absolute inset-0 bg-indigo-500/20" /> : null}
              </button>
            );
          })}
          {wallpapers.length === 0 ? (
            <p className="col-span-full py-4 text-center text-xs text-zinc-600">
              No wallpapers scanned yet. Add a folder in the Wallpapers tab.
            </p>
          ) : null}
        </div>
      </div>
    </Modal>
  );
}
