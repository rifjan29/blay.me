import {
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useState,
  type ReactNode,
} from "react";
import { setThemeSelection } from "../lib/ipc/commands";
import { listenThemeSelectionChanged } from "../lib/ipc/events";
import { errorMessage } from "../lib/ipc/errors";
import { ThemeContext } from "./themeContext";
import {
  FOLLOW_SYSTEM_CACHE_KEY,
  THEME_CACHE_KEY,
  systemThemeFor,
  themeFromId,
  type ThemeSelection,
} from "./themes";

const DARK_QUERY = "(prefers-color-scheme: dark)";

function systemPrefersDark(): boolean {
  if (typeof window === "undefined" || typeof window.matchMedia !== "function") {
    return true;
  }
  return window.matchMedia(DARK_QUERY).matches;
}

function applyThemeToDocument(theme: ThemeSelection, followSystem: boolean): void {
  const root = document.documentElement;
  root.dataset.color = theme.color;
  root.dataset.surface = theme.surface;
  root.style.colorScheme = theme.color === "light" ? "light" : "dark";

  // Cache is only a pre-paint hint; SQLite remains the source of truth.
  try {
    window.localStorage.setItem(THEME_CACHE_KEY, theme.id);
    window.localStorage.setItem(FOLLOW_SYSTEM_CACHE_KEY, followSystem ? "true" : "false");
  } catch {
    /* Storage can be unavailable in hardened environments. */
  }
}

interface ThemeProviderProps {
  initialTheme: ThemeSelection;
  /** Whether the stored selection follows the OS color preference. */
  initialFollowSystem?: boolean;
  /** Set to false for isolated UI tests and design previews. */
  persist?: boolean;
  children: ReactNode;
}

export function ThemeProvider({
  initialTheme,
  initialFollowSystem = false,
  persist = true,
  children,
}: ThemeProviderProps) {
  const [manualTheme, setManualTheme] = useState<ThemeSelection>(initialTheme);
  const [followSystem, setFollowSystemState] = useState(initialFollowSystem);
  const [prefersDark, setPrefersDark] = useState(systemPrefersDark);
  const [isSaving, setIsSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const systemTheme = useMemo(() => systemThemeFor(prefersDark), [prefersDark]);
  const theme = followSystem ? systemTheme : manualTheme;

  useEffect(() => {
    if (typeof window === "undefined" || typeof window.matchMedia !== "function") {
      return;
    }
    const query = window.matchMedia(DARK_QUERY);
    const onChange = (event: MediaQueryListEvent) => setPrefersDark(event.matches);
    setPrefersDark(query.matches);
    query.addEventListener("change", onChange);
    return () => query.removeEventListener("change", onChange);
  }, []);

  // Layout effect: document attributes change before the browser paints the
  // newly selected theme, so live switches never show the wrong tokens.
  useLayoutEffect(() => {
    applyThemeToDocument(theme, followSystem);
  }, [theme, followSystem]);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;

    if (persist) {
      listenThemeSelectionChanged((event) => {
        if (!active) return;
        const next = themeFromId(event.themeId);
        if (next) setManualTheme(next);
        setFollowSystemState(event.followsSystem);
      })
        .then((stop) => {
          if (active) unlisten = stop;
          else stop();
        })
        .catch(() => {
          /* Event bridge may be unavailable in browser preview mode. */
        });
    }

    return () => {
      active = false;
      unlisten?.();
    };
  }, [persist]);

  const persistSelection = useCallback(
    async (themeId: string, follow: boolean) => {
      if (persist) {
        await setThemeSelection(themeId, follow);
      }
    },
    [persist],
  );

  const setTheme = useCallback(
    async (themeId: string) => {
      const requested = themeFromId(themeId);
      if (!requested) {
        setError(`Unknown theme: ${themeId}`);
        return;
      }

      setError(null);
      setIsSaving(true);
      try {
        await persistSelection(themeId, false);
        setManualTheme(requested);
        setFollowSystemState(false);
      } catch (cause) {
        setError(errorMessage(cause));
      } finally {
        setIsSaving(false);
      }
    },
    [persistSelection],
  );

  const setFollowSystem = useCallback(
    async (enabled: boolean) => {
      setError(null);
      setIsSaving(true);
      // Enabling System mode stores the OS-derived theme; disabling it keeps
      // whichever theme is currently on screen instead of a stale manual pick.
      const nextManual = enabled ? systemTheme : theme;
      try {
        await persistSelection(nextManual.id, enabled);
        setManualTheme(nextManual);
        setFollowSystemState(enabled);
      } catch (cause) {
        setError(errorMessage(cause));
      } finally {
        setIsSaving(false);
      }
    },
    [persistSelection, systemTheme, theme],
  );

  const clearError = useCallback(() => setError(null), []);

  const value = useMemo(
    () => ({
      theme,
      manualTheme,
      followSystem,
      setTheme,
      setFollowSystem,
      isSaving,
      error,
      clearError,
    }),
    [theme, manualTheme, followSystem, setTheme, setFollowSystem, isSaving, error, clearError],
  );

  return (
    <ThemeContext.Provider value={value}>{children}</ThemeContext.Provider>
  );
}
