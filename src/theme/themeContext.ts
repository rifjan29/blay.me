import { createContext } from "react";
import type { ThemeSelection } from "./themes";

export interface ThemeContextValue {
  /** Effective theme applied to the document (System mode included). */
  theme: ThemeSelection;
  /** The manually selected theme; System mode temporarily overrides display. */
  manualTheme: ThemeSelection;
  followSystem: boolean;
  setTheme: (themeId: string) => Promise<void>;
  setFollowSystem: (enabled: boolean) => Promise<void>;
  isSaving: boolean;
  error: string | null;
  clearError: () => void;
}

export const ThemeContext = createContext<ThemeContextValue | null>(null);
