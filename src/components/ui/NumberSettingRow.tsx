import { Check, LoaderCircle } from "lucide-react";
import { useEffect, useRef, useState, type FormEvent } from "react";
import { useLocale } from "../../i18n/LocaleProvider";
import type { SettingKey } from "../../lib/ipc/types";

export interface NumberSettingRowProps {
  id: string;
  label: string;
  description: string;
  min: number;
  max: number;
  value: number;
  unit: string;
  settingKey: SettingKey;
  savingKey: SettingKey | null;
  onApply: (key: SettingKey, value: unknown) => Promise<boolean>;
}

/** Whole-number setting editor that saves on blur or Save button. */
export function NumberSettingRow({
  id,
  label,
  description,
  min,
  max,
  value,
  unit,
  settingKey,
  savingKey,
  onApply,
}: NumberSettingRowProps) {
  const { language } = useLocale();
  const [draft, setDraft] = useState(String(value));
  const inFlight = useRef(false);

  useEffect(() => {
    setDraft(String(value));
  }, [value]);

  const submit = async (event?: FormEvent) => {
    event?.preventDefault();
    if (inFlight.current) return;
    const parsed = Number(draft);
    if (!Number.isInteger(parsed) || parsed === value) {
      if (!Number.isInteger(parsed)) setDraft(String(value));
      return;
    }
    inFlight.current = true;
    try {
      const ok = await onApply(settingKey, parsed);
      if (!ok) setDraft(String(value));
    } finally {
      inFlight.current = false;
    }
  };

  const saving = savingKey === settingKey;

  return (
    <form
      onSubmit={(event) => void submit(event)}
      className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 py-2.5 first:pt-0 last:pb-0"
    >
      <div className="min-w-0 flex-1">
        <label
          htmlFor={id}
          className="text-[12px] font-semibold text-[var(--text-primary)]"
        >
          {label}
        </label>
        <p className="text-[11px] leading-snug text-[var(--text-muted)]">
          {description} · {min}–{max} {unit}
        </p>
      </div>
      <div className="flex shrink-0 items-center gap-1.5">
        <input
          id={id}
          type="number"
          inputMode="numeric"
          min={min}
          max={max}
          step={1}
          value={draft}
          onChange={(event) => setDraft(event.target.value)}
          onBlur={() => void submit()}
          className="blay-input w-20"
        />
        <span className="w-7 text-[11px] text-[var(--text-muted)]">{unit}</span>
        <button
          type="submit"
          disabled={saving}
          className="blay-button min-h-8 px-2.5 text-[11px]"
        >
          {saving ? (
            <LoaderCircle
              aria-hidden="true"
              size={12}
              className="animate-spin"
            />
          ) : (
            <Check aria-hidden="true" size={12} />
          )}
          {language === "id" ? "Simpan" : "Save"}
        </button>
      </div>
    </form>
  );
}
