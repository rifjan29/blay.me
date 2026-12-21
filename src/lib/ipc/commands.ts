import { invoke } from "@tauri-apps/api/core";
import type {
  BackupInfoDto,
  BootstrapPayload,
  BreakStartedDto,
  HealthEvaluationDto,
  HistoryDeletionDto,
  RelaxFinishInput,
  RelaxStartInput,
  RestoreBackupDto,
  SettingKey,
  SettingUpdateInput,
  SettingsDto,
  TestNotificationInput,
  ThemeDto,
  ThemeSelectionDto,
  ThemeSelectionInput,
  TelemetryUpdateDto,
  WellbeingStateDto,
  WidgetGeometryDto,
  WidgetGeometryInput,
  WindowAction,
  WindowCommandInput,
} from "./types";

/**
 * The UI can also be opened in a plain browser during design work. In that
 * mode there is no Tauri IPC bridge, so callers must show an honest
 * "desktop runtime required" state instead of inventing data.
 */
export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauriRuntime()) {
    throw new Error(
      "The blay.me desktop runtime is not available. Run the app through Tauri.",
    );
  }
  return invoke<T>(command, args);
}

export type VoiceClipId =
  | "blay_greet"
  | "welcome_back"
  | "coffee"
  | "pat"
  | "poke_happy"
  | "poke_annoyed"
  | "charger_in"
  | "mood_gaspol"
  | "mood_mumet"
  | "mood_ngantuk"
  | "breathe_in"
  | "breathe_out"
  | "focus_done"
  | "break_alert";

export function fetchVoiceClip(
  language: "id" | "en",
  clip: VoiceClipId,
): Promise<ArrayBuffer> {
  return call<ArrayBuffer>("get_voice_clip", {
    input: { language, clip },
  });
}

export function fetchBootstrap(): Promise<BootstrapPayload> {
  return call<BootstrapPayload>("bootstrap");
}

export function fetchTelemetry(): Promise<TelemetryUpdateDto> {
  return call<TelemetryUpdateDto>("get_telemetry");
}

export function fetchSettings(): Promise<SettingsDto> {
  return call<SettingsDto>("get_settings");
}

export function updateSetting(
  key: SettingKey,
  value: unknown,
): Promise<SettingsDto> {
  const input: SettingUpdateInput = { key, value };
  return call<SettingsDto>("update_setting", { input });
}

export function setTheme(themeId: string): Promise<ThemeDto> {
  return call<ThemeDto>("set_theme", { input: { themeId } });
}

export function setThemeSelection(
  themeId: string,
  followSystem: boolean,
): Promise<ThemeSelectionDto> {
  const input: ThemeSelectionInput = { themeId, followSystem };
  return call<ThemeSelectionDto>("set_theme_selection", { input });
}

export function fetchThemeFollowsSystem(): Promise<boolean> {
  return call<boolean>("get_theme_follows_system");
}

export function windowCommand(action: WindowAction): Promise<void> {
  const input: WindowCommandInput = { action };
  return call<void>("window_command", { input });
}

export function widgetSetGeometry(
  geometry: WidgetGeometryInput,
): Promise<WidgetGeometryDto> {
  return call<WidgetGeometryDto>("widget_set_geometry", { input: geometry });
}

export function testNotification(title: string, body: string): Promise<void> {
  const input: TestNotificationInput = { title, body };
  return call<void>("test_notification", { input });
}

export function fetchWellbeingState(): Promise<WellbeingStateDto> {
  return call<WellbeingStateDto>("get_wellbeing_state");
}

export function startBreak(): Promise<BreakStartedDto> {
  return call<BreakStartedDto>("wellbeing_start_break");
}

export function snoozeBreak(): Promise<WellbeingStateDto> {
  return call<WellbeingStateDto>("wellbeing_snooze");
}

export function dismissBreak(): Promise<WellbeingStateDto> {
  return call<WellbeingStateDto>("wellbeing_dismiss");
}

export function deleteWellbeingHistory(): Promise<WellbeingStateDto> {
  return call<WellbeingStateDto>("wellbeing_delete_history");
}

export function focusStart(): Promise<WellbeingStateDto> {
  return call<WellbeingStateDto>("focus_start");
}

export function focusStop(): Promise<WellbeingStateDto> {
  return call<WellbeingStateDto>("focus_stop");
}

export function relaxSessionStart(
  input: RelaxStartInput,
): Promise<WellbeingStateDto> {
  return call<WellbeingStateDto>("relax_session_start", { input });
}

export function relaxSessionFinish(
  input: RelaxFinishInput,
): Promise<WellbeingStateDto> {
  return call<WellbeingStateDto>("relax_session_finish", { input });
}

export function relaxSetVolume(volume: number): Promise<SettingsDto> {
  return call<SettingsDto>("relax_set_volume", { input: { volume } });
}

// ---------------------------------------------------------------------------
// Recommendation engine, device health, and data controls (Phase 4)
// ---------------------------------------------------------------------------

export function fetchHealthEvaluation(): Promise<HealthEvaluationDto> {
  return call<HealthEvaluationDto>("get_health_evaluation");
}

export function deleteMetricsHistory(): Promise<HistoryDeletionDto> {
  return call<HistoryDeletionDto>("delete_metrics_history");
}

export function deleteNotificationHistory(): Promise<HistoryDeletionDto> {
  return call<HistoryDeletionDto>("delete_notification_history");
}

export function deleteAllHistory(): Promise<HistoryDeletionDto> {
  return call<HistoryDeletionDto>("delete_all_history");
}

export function createBackup(): Promise<BackupInfoDto> {
  return call<BackupInfoDto>("create_backup");
}

export function listBackups(): Promise<BackupInfoDto[]> {
  return call<BackupInfoDto[]>("list_backups");
}

export function restoreBackup(fileName: string): Promise<RestoreBackupDto> {
  return call<RestoreBackupDto>("restore_backup", {
    input: { fileName },
  });
}
