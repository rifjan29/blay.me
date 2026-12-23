import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { isTauriRuntime } from "./commands";
import type {
  CompanionAlertEvent,
  CompanionStateDto,
  HealthEvaluationDto,
  PetCursorEvent,
  SettingsDto,
  TelemetryUpdateDto,
  ThemeSelectionDto,
  ToastDto,
  WellbeingStateDto,
  WindowStateEvent,
} from "./types";

async function listenTo<T>(
  eventName: string,
  handler: (payload: T) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {
      /* no desktop event bridge in browser preview mode */
    };
  }
  return listen<T>(eventName, (event) => {
    handler(event.payload);
  });
}

export function listenSettingsChanged(
  handler: (settings: SettingsDto) => void,
): Promise<UnlistenFn> {
  return listenTo("settings:changed", handler);
}

export function listenThemeSelectionChanged(
  handler: (selection: ThemeSelectionDto) => void,
): Promise<UnlistenFn> {
  return listenTo("theme:selection_changed", handler);
}

export function listenTelemetryUpdate(
  handler: (update: TelemetryUpdateDto) => void,
): Promise<UnlistenFn> {
  return listenTo("telemetry:update", handler);
}

export function listenWindowState(
  handler: (state: WindowStateEvent) => void,
): Promise<UnlistenFn> {
  return listenTo("window:state", handler);
}

export function listenNavigate(
  handler: (destination: string) => void,
): Promise<UnlistenFn> {
  return listenTo("navigate", handler);
}

export function listenWellbeingUpdate(
  handler: (state: WellbeingStateDto) => void,
): Promise<UnlistenFn> {
  return listenTo("wellbeing:update", handler);
}

export function listenAppToast(
  handler: (toast: ToastDto) => void,
): Promise<UnlistenFn> {
  return listenTo("app:toast", handler);
}

export function listenHealthUpdate(
  handler: (health: HealthEvaluationDto) => void,
): Promise<UnlistenFn> {
  return listenTo("health:update", handler);
}

export function listenCompanionUpdate(
  handler: (state: CompanionStateDto) => void,
): Promise<UnlistenFn> {
  return listenTo("companion:update", handler);
}

export function listenCompanionAlert(
  handler: (alert: CompanionAlertEvent) => void,
): Promise<UnlistenFn> {
  return listenTo("companion:alert", handler);
}

export function listenPetCursor(
  handler: (cursor: PetCursorEvent) => void,
): Promise<UnlistenFn> {
  return listenTo("pet:cursor", handler);
}
