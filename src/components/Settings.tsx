import { open, save } from '@tauri-apps/plugin-dialog';
import { Download, FolderOpen, Globe, MonitorUp, Power } from 'lucide-react';
import { api } from '../api';
import { useApp, useToasts } from '../store';
import { Button, Card, Field, SectionHeader, Select, TextInput, Toggle } from './ui';
import { TRANSITIONS } from '../types';

export function Settings() {
  const { config, saveConfig } = useApp();
  const toast = useToasts((s) => s.push);

  if (!config) return null;

  const s = config.settings;

  const update = (patch: Partial<typeof s>) => {
    const next = { ...config, settings: { ...s, ...patch } };
    void saveConfig(next);
  };

  const exportConfig = async () => {
    let path: string | null = null;
    try {
      path = await save({
        title: 'Export configuration',
        defaultPath: 'hyperwin-config.json',
        filters: [{ name: 'HyperWin config', extensions: ['json'] }],
      });
    } catch (e) {
      toast('err', `Save dialog failed: ${e}`);
      return;
    }
    if (!path) return;
    try {
      await api.exportConfig(path);
      toast('ok', 'Configuration exported');
    } catch (e) {
      toast('err', `${e}`);
    }
  };

  const importConfig = async () => {
    let path: string | null = null;
    try {
      const res = await open({ title: 'Import configuration', multiple: false, filters: [{ name: 'JSON', extensions: ['json'] }] });
      path = typeof res === 'string' ? res : null;
    } catch (e) {
      toast('err', `File picker failed: ${e}`);
      return;
    }
    if (!path) return;
    try {
      const cfg = await api.importConfig(path);
      toast('ok', `Imported configuration (${cfg.profiles.length} profiles)`);
    } catch (e) {
      toast('err', `${e}`);
    }
  };

  const toggleEnhanced = async (enabled: boolean) => {
    try {
      await api.setEnhancedRenderer(enabled);
    } catch (e) {
      toast('err', `${e}`);
    }
  };

  return (
    <div>
      <SectionHeader title="Settings" subtitle="Behaviour, renderer and data management." />

      <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
        <Card className="p-4">
          <div className="mb-3 text-sm font-semibold text-white">General</div>
          <div className="space-y-4">
            <div className="flex items-center justify-between">
              <span className="text-sm text-zinc-300">Start on login</span>
              <Toggle checked={s.startOnLogin} onChange={(v) => update({ startOnLogin: v })} />
            </div>
            <div className="flex items-center justify-between">
              <span className="text-sm text-zinc-300">Minimize to tray on close</span>
              <Toggle checked={s.closeToTray} onChange={(v) => update({ closeToTray: v })} />
            </div>
            <div className="flex items-center justify-between">
              <span className="text-sm text-zinc-300">Show profiles in tray menu</span>
              <Toggle checked={s.trayShowProfiles} onChange={(v) => update({ trayShowProfiles: v })} />
            </div>
            <div className="flex items-center justify-between">
              <span className="text-sm text-zinc-300">Automation enabled</span>
              <Toggle checked={s.automationEnabled} onChange={(v) => update({ automationEnabled: v })} />
            </div>
            <Field label="Default transition">
              <Select value={s.transition} onChange={(v) => update({ transition: v })} options={TRANSITIONS.map((t) => ({ value: t.value, label: t.label }))} />
            </Field>
            <Field label="Apply profile on startup">
              <Select
                value={s.applyProfileOnStartup ?? ''}
                onChange={(v) => update({ applyProfileOnStartup: v || null })}
                options={[{ value: '', label: 'None' }, ...config.profiles.map((p) => ({ value: p.id, label: p.name }))]}
              />
            </Field>
          </div>
        </Card>

        <div className="space-y-4">
          <Card className="p-4">
            <div className="mb-3 flex items-center gap-2 text-sm font-semibold text-white">
              <MonitorUp size={16} className="text-indigo-400" /> Enhanced renderer
            </div>
            <p className="mb-4 text-sm text-zinc-500">
              Draws the wallpaper in a WebView pinned behind the desktop icons. Required for animated GIFs and
              videos, and enables smooth transitions.
            </p>
            <Toggle checked={s.enhancedRenderer} onChange={(v) => void toggleEnhanced(v)} label={s.enhancedRenderer ? 'Enabled' : 'Disabled'} />
          </Card>

          <Card className="p-4">
            <div className="mb-3 flex items-center gap-2 text-sm font-semibold text-white">
              <Globe size={16} className="text-indigo-400" /> Wallhaven online source
            </div>
            <div className="space-y-4">
              <div className="flex items-center justify-between gap-3">
                <span className="text-sm text-zinc-300">Allow sketchy content</span>
                <Toggle
                  checked={s.wallhavenAllowSketchy}
                  onChange={(v) => update({ wallhavenAllowSketchy: v })}
                />
              </div>
              <Field label="Wallhaven API key (optional)" hint="Enables sketchy content. Get one at wallhaven.cc/settings/account.">
                <TextInput
                  type="password"
                  value={s.wallhavenApiKey ?? ''}
                  onChange={(v) => update({ wallhavenApiKey: v || null })}
                  placeholder="Paste your API key"
                />
              </Field>
              <p className="text-xs text-zinc-600">
                Downloads are cached locally in %APPDATA%\hyperwin\wallpapers\Wallhaven and appear in the Wallpapers tab.
              </p>
            </div>
          </Card>

          <Card className="p-4">
            <div className="mb-3 flex items-center gap-2 text-sm font-semibold text-white">
              <Power size={16} className="text-indigo-400" /> Quick system toggles
            </div>
            <div className="flex flex-wrap gap-2">
              <Button onClick={() => void api.setDarkMode(!(s.activeDarkMode ?? false)).then(() => update({ activeDarkMode: !(s.activeDarkMode ?? false) }))}>
                Toggle dark mode
              </Button>
              <Button onClick={() => void api.getAccent().then((a) => toast('info', a ? `Current accent: ${a}` : 'No accent set'))}>
                Read accent color
              </Button>
            </div>
          </Card>

          <Card className="p-4">
            <div className="mb-3 flex items-center gap-2 text-sm font-semibold text-white">
              <Download size={16} className="text-indigo-400" /> Data
            </div>
            <div className="flex flex-wrap gap-2">
              <Button onClick={() => void exportConfig()}>Export config</Button>
              <Button onClick={() => void importConfig()}>Import config</Button>
              <Button onClick={() => void api.openDataDir()}>
                <FolderOpen size={15} /> Open data folder
              </Button>
            </div>
            <p className="mt-3 text-xs text-zinc-600">Profiles, automation and hotkeys live in %APPDATA%\\hyperwin\\config.json.</p>
          </Card>
        </div>
      </div>
    </div>
  );
}
