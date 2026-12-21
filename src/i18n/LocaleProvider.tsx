import {
  createContext,
  useContext,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from "react";
import { listenSettingsChanged } from "../lib/ipc/events";
import type { Language } from "../lib/ipc/types";
import { MESSAGES, type Messages } from "./messages";

export interface LocaleContextValue {
  language: Language;
  messages: Messages;
  localeTag: string;
}

const DEFAULT_LANGUAGE: Language = "id";

function buildLocaleValue(language: Language): LocaleContextValue {
  return {
    language,
    messages: MESSAGES[language],
    localeTag: language === "id" ? "id-ID" : "en-US",
  };
}

const LocaleContext = createContext<LocaleContextValue>(
  buildLocaleValue(DEFAULT_LANGUAGE),
);

interface LocaleProviderProps {
  initialLanguage?: Language;
  children: ReactNode;
}

/**
 * Provides the active UI language (`id` by default) and keeps secondary
 * windows (`widget`, `relax`) synchronized via `settings:changed`.
 */
export function LocaleProvider({
  initialLanguage = DEFAULT_LANGUAGE,
  children,
}: LocaleProviderProps) {
  const [language, setLanguage] = useState<Language>(initialLanguage);

  useEffect(() => {
    setLanguage(initialLanguage);
  }, [initialLanguage]);

  useEffect(() => {
    if (typeof document !== "undefined") {
      document.documentElement.lang = language;
    }
  }, [language]);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    listenSettingsChanged((next) => {
      if (!active) return;
      if (next.language === "id" || next.language === "en") {
        setLanguage(next.language);
      }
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

  const value = useMemo(() => buildLocaleValue(language), [language]);

  return (
    <LocaleContext.Provider value={value}>{children}</LocaleContext.Provider>
  );
}

// eslint-disable-next-line react-refresh/only-export-components
export function useLocale(): LocaleContextValue {
  return useContext(LocaleContext);
}
