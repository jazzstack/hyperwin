import { useState } from 'react';
import { AlarmClock, BatteryCharging, Clock, Focus, Pencil, Plus, Trash2 } from 'lucide-react';
import { useApp, useToasts } from '../store';
import { Button, Card, EmptyState, Field, Modal, SectionHeader, Select, TextInput, Toggle } from './ui';
import { DAY_LABELS, newId, type RuleKind, type TriggerRule } from '../types';

const KIND_OPTIONS = [
  { value: 'time', label: 'Time of day' },
  { value: 'appFocus', label: 'App focused' },
  { value: 'battery', label: 'Battery level' },
];

export function Automation() {
  const { config, saveConfig } = useApp();
  const toast = useToasts((s) => s.push);
  const [editing, setEditing] = useState<TriggerRule | null>(null);

  if (!config) return null;

  const rules = config.automation.rules;
  const enabled = config.settings.automationEnabled;

  const toggleEnabled = async () => {
    const next = { ...config, settings: { ...config.settings, automationEnabled: !enabled } };
    try {
      await saveConfig(next);
    } catch {
      /* toast */
    }
  };

  const toggleRule = async (id: string) => {
    const next = { ...config };
    next.automation = { rules: next.automation.rules.map((r) => (r.id === id ? { ...r, enabled: !r.enabled } : r)) };
    await saveConfig(next);
  };

  const removeRule = async (id: string) => {
    const next = { ...config };
    next.automation = { rules: next.automation.rules.filter((r) => r.id !== id) };
    await saveConfig(next);
    toast('ok', 'Rule removed');
  };

  const upsert = async (rule: TriggerRule) => {
    const next = { ...config };
    const idx = next.automation.rules.findIndex((r) => r.id === rule.id);
    if (idx >= 0) next.automation.rules[idx] = rule;
    else next.automation.rules.push(rule);
    try {
      await saveConfig(next);
      toast('ok', 'Rule saved');
      setEditing(null);
    } catch {
      /* toast */
    }
  };

  return (
    <div>
      <SectionHeader
        title="Automation"
        subtitle="Switch profiles automatically based on time, app focus or battery level."
        actions={
          <div className="flex items-center gap-3">
            <Toggle checked={enabled} onChange={() => void toggleEnabled()} label={enabled ? 'Enabled' : 'Disabled'} />
            <Button variant="primary" onClick={() => setEditing(blankRule(config.profiles[0]?.id ?? ''))}>
              <Plus size={16} /> New rule
            </Button>
          </div>
        }
      />

      {rules.length === 0 ? (
        <Card>
          <EmptyState icon={<Clock className="text-indigo-400" size={36} />} text="No automation rules yet." />
        </Card>
      ) : (
        <div className="space-y-2">
          {rules.map((r) => (
            <RuleRow key={r.id} rule={r} enabled={enabled} onToggle={() => void toggleRule(r.id)} onEdit={() => setEditing(r)} onDelete={() => void removeRule(r.id)} />
          ))}
        </div>
      )}

      {editing ? (
        <RuleEditor
          rule={editing}
          profiles={config.profiles}
          onCancel={() => setEditing(null)}
          onSave={(r) => void upsert(r)}
        />
      ) : null}
    </div>
  );
}

function blankRule(profileId: string): TriggerRule {
  return {
    id: newId(),
    name: '',
    profileId,
    kind: { kind: 'time', start: '09:00', end: '18:00', days: [] },
    enabled: true,
    cooldownSecs: 300,
  };
}

function ruleLabel(r: TriggerRule): { icon: typeof Clock; text: string } {
  switch (r.kind.kind) {
    case 'time':
      return { icon: AlarmClock, text: `Every ${r.kind.days.length ? r.kind.days.map((d) => DAY_LABELS[d] ?? d).join(', ') : 'day'} · ${r.kind.start}–${r.kind.end}` };
    case 'appFocus':
      return { icon: Focus, text: `When ${r.kind.apps.join(', ') || '…'} is focused` };
    case 'battery':
      return { icon: BatteryCharging, text: `When battery ≤ ${r.kind.levelBelow}%` };
  }
}

function RuleRow({
  rule,
  enabled,
  onToggle,
  onEdit,
  onDelete,
}: {
  rule: TriggerRule;
  enabled: boolean;
  onToggle: () => void;
  onEdit: () => void;
  onDelete: () => void;
}) {
  const { icon: Icon, text } = ruleLabel(rule);
  const profileName = useApp((s) => s.config?.profiles.find((p) => p.id === rule.profileId)?.name ?? rule.profileId);
  return (
    <Card className="flex items-center gap-3 p-3">
      <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg bg-indigo-500/15 text-indigo-300">
        <Icon size={17} />
      </div>
      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-2">
          <span className="font-medium text-white">{rule.name || 'Untitled rule'}</span>
          {!rule.enabled ? <span className="text-[10px] text-zinc-500">paused</span> : null}
        </div>
        <div className="truncate text-xs text-zinc-500">
          {text} → <span className="text-indigo-300">{profileName}</span>
        </div>
      </div>
      <Toggle checked={rule.enabled && enabled} onChange={onToggle} />
      <Button onClick={onEdit} title="Edit">
        <Pencil size={15} />
      </Button>
      <Button onClick={onDelete} title="Delete" variant="ghost">
        <Trash2 size={15} className="text-rose-400" />
      </Button>
    </Card>
  );
}

function RuleEditor({
  rule,
  profiles,
  onCancel,
  onSave,
}: {
  rule: TriggerRule;
  profiles: { id: string; name: string }[];
  onCancel: () => void;
  onSave: (r: TriggerRule) => void;
}) {
  const [draft, setDraft] = useState<TriggerRule>(rule);
  const kind = draft.kind.kind;
  const set = (patch: Partial<TriggerRule>) => setDraft((d) => ({ ...d, ...patch }));

  return (
    <Modal
      title={draft.name ? `Edit “${draft.name}”` : 'New rule'}
      onClose={onCancel}
      footer={
        <>
          <Button onClick={onCancel}>Cancel</Button>
          <Button variant="primary" disabled={!draft.name.trim() || !draft.profileId} onClick={() => onSave({ ...draft, name: draft.name.trim() })}>
            Save rule
          </Button>
        </>
      }
    >
      <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
        <Field label="Rule name">
          <TextInput value={draft.name} onChange={(v) => set({ name: v })} placeholder="e.g. Evening relax" />
        </Field>
        <Field label="Profile to apply">
          <Select value={draft.profileId} onChange={(v) => set({ profileId: v })} options={profiles.map((p) => ({ value: p.id, label: p.name }))} />
        </Field>
      </div>

      <div className="mt-4 grid grid-cols-1 gap-4 md:grid-cols-2">
        <Field label="Trigger type">
          <Select value={kind} onChange={(v) => set({ kind: blankKind(v) })} options={KIND_OPTIONS} />
        </Field>
        <Field label="Cooldown (seconds)">
          <TextInput
            type="number"
            value={String(draft.cooldownSecs)}
            onChange={(v) => set({ cooldownSecs: Math.max(0, Number(v) || 0) })}
          />
        </Field>
      </div>

      <div className="mt-4">
        <KindFields kind={draft.kind} onChange={(k) => set({ kind: k })} />
      </div>

      <div className="mt-4">
        <Toggle checked={draft.enabled} onChange={(v) => set({ enabled: v })} label="Rule enabled" />
      </div>
    </Modal>
  );
}

function blankKind(kind: string): RuleKind {
  switch (kind) {
    case 'time':
      return { kind: 'time', start: '09:00', end: '18:00', days: [] };
    case 'appFocus':
      return { kind: 'appFocus', apps: [] };
    case 'battery':
      return { kind: 'battery', levelBelow: 20 };
    default:
      return { kind: 'time', start: '09:00', end: '18:00', days: [] };
  }
}

function KindFields({ kind, onChange }: { kind: RuleKind; onChange: (k: RuleKind) => void }) {
  const [appInput, setAppInput] = useState('');
  switch (kind.kind) {
    case 'time':
      return (
        <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
          <Field label="Start (HH:MM)">
            <TextInput value={kind.start} onChange={(v) => onChange({ ...kind, start: v })} placeholder="09:00" />
          </Field>
          <Field label="End (HH:MM)">
            <TextInput value={kind.end} onChange={(v) => onChange({ ...kind, end: v })} placeholder="18:00" />
          </Field>
          <div className="md:col-span-2">
            <div className="mb-1.5 text-xs font-medium uppercase tracking-wide text-zinc-500">Days (empty = every day)</div>
            <div className="flex flex-wrap gap-1.5">
              {DAY_LABELS.map((label, i) => {
                const on = kind.days.includes(i);
                return (
                  <button
                    key={label}
                    type="button"
                    onClick={() => onChange({ ...kind, days: on ? kind.days.filter((d) => d !== i) : [...kind.days, i].sort() })}
                    className={`rounded-md border px-2.5 py-1 text-xs transition ${
                      on ? 'border-indigo-500 bg-indigo-500/25 text-indigo-200' : 'border-white/10 text-zinc-400 hover:border-white/30'
                    }`}
                  >
                    {label}
                  </button>
                );
              })}
            </div>
          </div>
        </div>
      );
    case 'appFocus': {
      const addApp = () => {
        const v = appInput.trim();
        if (!v || kind.apps.includes(v)) return;
        onChange({ ...kind, apps: [...kind.apps, v] });
        setAppInput('');
      };
      return (
        <Field label="Apps (name as shown in foreground — use .exe names)">
          <div className="flex gap-2">
            <TextInput value={appInput} onChange={setAppInput} placeholder="e.g. code.exe" onKeyDown={(e) => e.key === 'Enter' && (e.preventDefault(), addApp())} />
            <Button onClick={addApp}>Add</Button>
          </div>
          {kind.apps.length ? (
            <div className="mt-2 flex flex-wrap gap-1">
              {kind.apps.map((a) => (
                <span key={a} className="inline-flex items-center gap-1 rounded-full bg-white/10 px-2 py-0.5 text-xs text-zinc-300">
                  {a}
                  <button type="button" onClick={() => onChange({ ...kind, apps: kind.apps.filter((x) => x !== a) })} className="text-zinc-500 hover:text-rose-400">
                    ×
                  </button>
                </span>
              ))}
            </div>
          ) : null}
        </Field>
      );
    }
    case 'battery':
      return (
        <Field label="Trigger below battery %" hint="Applied once per cooldown window while the condition holds.">
          <TextInput
            type="number"
            value={String(kind.levelBelow)}
            onChange={(v) => onChange({ ...kind, levelBelow: Math.min(100, Math.max(0, Number(v) || 0)) })}
          />
        </Field>
      );
  }
}
