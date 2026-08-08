import { useState } from 'react';
import { useApp, useToasts } from '../store';
import { Button, Card, Field, SectionHeader, TextInput } from './ui';
import type { HotkeyConfig } from '../types';

const FIELDS: { key: keyof HotkeyConfig; label: string; hint: string }[] = [
  { key: 'nextWallpaper', label: 'Next wallpaper', hint: 'Rotate forward' },
  { key: 'prevWallpaper', label: 'Previous wallpaper', hint: 'Rotate backward' },
  { key: 'cycleProfile', label: 'Cycle profile', hint: 'Apply the next profile' },
  { key: 'toggleAutomation', label: 'Toggle automation', hint: 'Turn automation on / off' },
];

const PRESETS = ['Ctrl+Alt+Right', 'Ctrl+Alt+Left', 'Ctrl+Alt+P', 'Ctrl+Alt+U', 'Ctrl+Shift+W', 'Alt+Space'];

function validateCombo(combo: string): boolean {
  const mods = ['ctrl', 'control', 'alt', 'shift', 'win', 'cmd', 'super'];
  const parts = combo.split('+').map((p) => p.trim().toLowerCase()).filter(Boolean);
  if (parts.length < 2) return false;
  const hasMod = parts.some((p) => mods.includes(p));
  const key = parts.filter((p) => !mods.includes(p));
  return hasMod && key.length === 1 && key[0].length > 0;
}

export function Hotkeys() {
  const { config, saveConfig } = useApp();
  const toast = useToasts((s) => s.push);
  const [draft, setDraft] = useState<HotkeyConfig | null>(config ? { ...config.hotkeys } : null);

  if (!config || !draft) return null;

  const save = async () => {
    if (!Object.values(draft).every(validateCombo)) {
      toast('err', 'Every hotkey needs a modifier plus a key (e.g. Ctrl+Alt+P)');
      return;
    }
    const next = { ...config, hotkeys: draft };
    try {
      await saveConfig(next);
      toast('ok', 'Hotkeys saved');
    } catch {
      /* toast */
    }
  };

  return (
    <div>
      <SectionHeader
        title="Hotkeys"
        subtitle="Global shortcuts work anywhere on Windows. RegisterHotKey is applied on save."
        actions={
          <Button variant="primary" onClick={() => void save()}>
            Save hotkeys
          </Button>
        }
      />

      <div className="max-w-xl space-y-4">
        {FIELDS.map((f) => (
          <Card key={f.key} className="p-4">
            <Field label={f.label} hint={f.hint}>
              <TextInput value={draft[f.key]} onChange={(v) => setDraft((d) => (d ? { ...d, [f.key]: v } : d))} placeholder="Ctrl+Alt+Right" />
            </Field>
          </Card>
        ))}

        <Card className="p-4">
          <div className="mb-1.5 text-xs font-medium uppercase tracking-wide text-zinc-500">Quick presets</div>
          <div className="flex flex-wrap gap-2">
            {PRESETS.map((p) => (
              <button
                key={p}
                type="button"
                onClick={() => setDraft((d) => (d ? { ...d, nextWallpaper: p } : d))}
                className="rounded-md border border-white/10 bg-white/5 px-2.5 py-1 font-mono text-xs text-zinc-300 hover:border-white/30"
              >
                {p}
              </button>
            ))}
          </div>
          <p className="mt-2 text-xs text-zinc-600">
            Valid key names: single letters, digits, F1–F24, Space, Enter, Tab, Esc, Arrows, punctuation.
          </p>
        </Card>
      </div>
    </div>
  );
}
