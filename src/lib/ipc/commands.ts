import { invoke } from "@tauri-apps/api/core";
import type {
  ActivityMode,
  BackupInfoDto,
  BootstrapPayload,
  BreakStartedDto,
  CompanionConfig,
  CompanionStateDto,
  DailyReminder,
  DeveloperWorkspace,
  HealthEvaluationDto,
  HistoryDeletionDto,
  LocationCandidate,
  PetGeometryDto,
  PetMoveResultDto,
  RelaxFinishInput,
  RelaxStartInput,
  RestoreBackupDto,
  RichNotificationDto,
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

export function widgetSetExpanded(expanded: boolean): Promise<boolean> {
  return call<boolean>("widget_set_expanded", { input: { expanded } });
}

// ---------------------------------------------------------------------------
// Desktop pet commands
// ---------------------------------------------------------------------------

export function petGetState(): Promise<PetGeometryDto> {
  return call<PetGeometryDto>("pet_get_state");
}

export function petMove(
  x: number,
  y: number,
  allowPartial = false,
): Promise<PetMoveResultDto> {
  return call<PetMoveResultDto>("pet_move", {
    input: { x: Math.round(x), y: Math.round(y), allowPartial },
  });
}

export function petResetPosition(): Promise<PetGeometryDto> {
  return call<PetGeometryDto>("pet_reset_position");
}

export function petSetPointerCapture(active: boolean): Promise<void> {
  return call<void>("pet_set_pointer_capture", { input: { active } });
}

export function petSetResting(
  resting: boolean,
  restMs?: number | null,
): Promise<void> {
  return call<void>("pet_set_resting", {
    input: {
      resting,
      ...(typeof restMs === "number" && Number.isFinite(restMs) && restMs > 0
        ? { restMs: Math.round(restMs) }
        : {}),
    },
  });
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

// ---------------------------------------------------------------------------
// Companion v2 commands
// ---------------------------------------------------------------------------

export function fetchCompanionState(): Promise<CompanionStateDto> {
  return call<CompanionStateDto>("get_companion_state");
}

export function updateCompanionConfig(
  config: CompanionConfig,
): Promise<CompanionStateDto> {
  return call<CompanionStateDto>("update_companion_config", { config });
}

export function setActivityMode(mode: ActivityMode): Promise<CompanionStateDto> {
  return call<CompanionStateDto>("set_activity_mode", { input: { mode } });
}

export function pomodoroStart(
  workMin?: number,
  breakMin?: number,
): Promise<CompanionStateDto> {
  return call<CompanionStateDto>("pomodoro_start", {
    input: { workMin: workMin ?? null, breakMin: breakMin ?? null },
  });
}

export function pomodoroStop(): Promise<CompanionStateDto> {
  return call<CompanionStateDto>("pomodoro_stop");
}

export function refreshWeather(): Promise<CompanionStateDto> {
  return call<CompanionStateDto>("refresh_weather");
}

export function searchWeatherLocations(
  query: string,
): Promise<LocationCandidate[]> {
  return call<LocationCandidate[]>("search_weather_locations", {
    input: { query },
  });
}

export function detectWeatherLocation(
  consent: boolean,
): Promise<CompanionStateDto> {
  return call<CompanionStateDto>("detect_weather_location", {
    input: { consent },
  });
}

export function upsertDailyReminder(
  reminder: DailyReminder,
): Promise<CompanionStateDto> {
  return call<CompanionStateDto>("upsert_daily_reminder", { reminder });
}

export function deleteDailyReminder(id: string): Promise<CompanionStateDto> {
  return call<CompanionStateDto>("delete_daily_reminder", { input: { id } });
}

export function snoozeDailyReminder(
  id: string,
  minutes: number,
): Promise<CompanionStateDto> {
  return call<CompanionStateDto>("snooze_daily_reminder", {
    input: { id, minutes },
  });
}

export function dismissBlaySense(ruleId: string): Promise<CompanionStateDto> {
  return call<CompanionStateDto>("dismiss_blay_sense", {
    input: { ruleId },
  });
}

export function listNotificationHistory(
  limit?: number,
): Promise<RichNotificationDto[]> {
  return call<RichNotificationDto[]>("list_notification_history", {
    limit: limit ?? 30,
  });
}

export function refreshDeveloperSnapshot(): Promise<CompanionStateDto> {
  return call<CompanionStateDto>("refresh_developer_snapshot");
}

export function stopDockerContainer(
  containerId: string,
  confirmed: boolean,
): Promise<CompanionStateDto> {
  return call<CompanionStateDto>("stop_docker_container", {
    input: { containerId, confirmed },
  });
}

export function upsertDeveloperWorkspace(
  workspace: DeveloperWorkspace,
): Promise<CompanionStateDto> {
  return call<CompanionStateDto>("upsert_developer_workspace", { workspace });
}

export function deleteDeveloperWorkspace(
  id: string,
): Promise<CompanionStateDto> {
  return call<CompanionStateDto>("delete_developer_workspace", {
    input: { id },
  });
}
