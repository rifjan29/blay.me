import { useCallback, useEffect, useState } from "react";
import { updateSetting } from "../lib/ipc/commands";
import { errorMessage } from "../lib/ipc/errors";
import { listenSettingsChanged } from "../lib/ipc/events";
import type { SettingKey, SettingsDto } from "../lib/ipc/types";

export interface SettingsState {
  settings: SettingsDto;
  savingKey: SettingKey | null;
  error: string | null;
  clearError: () => void;
  applySetting: (key: SettingKey, value: unknown) => Promise<boolean>;
  markSaving: (key: SettingKey | null) => void;
  adoptSettings: (settings: SettingsDto) => void;
}

/** Cached settings from bootstrap plus `settings:changed` broadcasts. */
export function useSettings(initial: SettingsDto): SettingsState {
  const [settings, setSettings] = useState<SettingsDto>(initial);
  const [savingKey, setSavingKey] = useState<SettingKey | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    listenSettingsChanged((next) => {
      if (active) setSettings(next);
    })
      .then((stop) => {
        if (active) unlisten = stop;
        else stop();
      })
      .catch(() => {
        /* Browser preview mode has no event bridge. */
      });
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  const applySetting = useCallback(
    async (key: SettingKey, value: unknown): Promise<boolean> => {
      setSavingKey(key);
      setError(null);
      try {
        const next = await updateSetting(key, value);
        setSettings(next);
        return true;
      } catch (cause) {
        setError(errorMessage(cause));
        return false;
      } finally {
        setSavingKey(null);
      }
    },
    [],
  );

  return {
    settings,
    savingKey,
    error,
    clearError: () => setError(null),
    applySetting,
    markSaving: setSavingKey,
    adoptSettings: (next: SettingsDto) => {
      setSettings(next);
      setError(null);
    },
  };
}
