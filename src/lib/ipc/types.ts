import type { ColorTheme, SurfaceStyle } from "../../theme/themes";

// ---------------------------------------------------------------------------
// Theme DTOs (camelCase on the wire, mirroring src-tauri/src/ipc/dto.rs)
// ---------------------------------------------------------------------------

export interface ThemeDto {
  id: string;
  name: string;
  colorTheme: ColorTheme;
  surfaceStyle: SurfaceStyle;
}

export interface ThemeSelectionDto {
  themeId: string;
  name: string;
  colorTheme: ColorTheme;
  surfaceStyle: SurfaceStyle;
  followsSystem: boolean;
}

export interface SetThemeInput {
  themeId: string;
}

export interface ThemeSelectionInput {
  themeId: string;
  followSystem: boolean;
}

// ---------------------------------------------------------------------------
// Settings DTOs
// ---------------------------------------------------------------------------

export type Language = "id" | "en";

export type DisplayMode = "floating" | "tray_only" | "auto_hide";

export interface PollingDto {
  cpuRamSec: number;
  networkSec: number;
  thermalSec: number;
  gpuSec: number;
  batterySec: number;
  storageSec: number;
  systemSec: number;
  processesSec: number;
}

export interface RetentionDto {
  snapshotsDays: number;
  hourlyDays: number;
  dailyDays: number;
  notificationsDays: number;
  activityDays: number;
}

export interface SettingsDto {
  language: Language;
  displayMode: DisplayMode;
  widgetAlwaysOnTop: boolean;
  widgetOpacity: number;
  launchAtStartup: boolean;
  notificationsEnabled: boolean;
  polling: PollingDto;
  retention: RetentionDto;
  wellbeing: WellbeingSettingsDto;
}

export type SettingKey =
  | "language"
  | "displayMode"
  | "widgetAlwaysOnTop"
  | "widgetOpacity"
  | "launchAtStartup"
  | "notificationsEnabled"
  | "monitorCpuRamSec"
  | "monitorNetworkSec"
  | "monitorThermalSec"
  | "monitorGpuSec"
  | "monitorBatterySec"
  | "monitorStorageSec"
  | "monitorSystemSec"
  | "monitorProcessesSec"
  | "retentionSnapshotsDays"
  | "retentionHourlyDays"
  | "retentionDailyDays"
  | "retentionNotificationsDays"
  | "retentionActivityDays"
  | "trackingActivityEnabled"
  | "wellbeingIdleThresholdSec"
  | "wellbeingBreakIntervalMin"
  | "wellbeingBreakDurationMin"
  | "wellbeingSnoozeMin"
  | "wellbeingBreakNotifications"
  | "relaxVolume"
  | "wellbeingDailyTargetMin";

export interface SettingUpdateInput {
  key: SettingKey;
  value: unknown;
}

export type PollingKey =
  | "monitorCpuRamSec"
  | "monitorNetworkSec"
  | "monitorThermalSec"
  | "monitorGpuSec"
  | "monitorBatterySec"
  | "monitorStorageSec"
  | "monitorSystemSec"
  | "monitorProcessesSec";

export type RetentionKey =
  | "retentionSnapshotsDays"
  | "retentionHourlyDays"
  | "retentionDailyDays"
  | "retentionNotificationsDays"
  | "retentionActivityDays";

// ---------------------------------------------------------------------------
// Capabilities and monitors
// ---------------------------------------------------------------------------

export type UnavailabilityReason =
  | "no_hardware"
  | "not_supported"
  | "permission_denied"
  | "read_failed"
  | "not_implemented_on_os"
  | "unknown";

export interface CapabilityDto {
  id: string;
  available: boolean;
  reason: UnavailabilityReason | string | null;
}

export interface MonitorDto {
  name: string | null;
  x: number;
  y: number;
  width: number;
  height: number;
  scaleFactor: number;
  isPrimary: boolean;
}

// ---------------------------------------------------------------------------
// Telemetry
// ---------------------------------------------------------------------------

export type SensorValue<T> =
  | { status: "available"; value: T }
  | { status: "unavailable"; value: UnavailabilityReason };

export interface CpuReading {
  usagePct: SensorValue<number>;
  frequencyMhz: SensorValue<number>;
}

export interface MemoryReading {
  usedBytes: SensorValue<number>;
  totalBytes: SensorValue<number>;
  swapUsedBytes: SensorValue<number>;
  swapTotalBytes: SensorValue<number>;
}

export interface NetworkInterfaceReading {
  name: string;
  rxBps: SensorValue<number>;
  txBps: SensorValue<number>;
  up: SensorValue<boolean>;
}

export interface NetworkReading {
  rxBps: SensorValue<number>;
  txBps: SensorValue<number>;
  rxTotalBytes: SensorValue<number>;
  txTotalBytes: SensorValue<number>;
  interfaces: SensorValue<NetworkInterfaceReading[]>;
}

export interface VolumeUsage {
  name: string;
  mountPoint: string;
  fileSystem: string | null;
  totalBytes: number;
  usedBytes: number;
  availableBytes: number;
  removable: boolean;
}

export interface StorageReading {
  usedBytes: SensorValue<number>;
  totalBytes: SensorValue<number>;
  availableBytes: SensorValue<number>;
  volumes: SensorValue<VolumeUsage[]>;
}

export type BatteryState =
  | "charging"
  | "discharging"
  | "full"
  | "not_charging"
  | "unknown";

export interface BatteryReading {
  percent: SensorValue<number>;
  state: SensorValue<BatteryState>;
  healthPct: SensorValue<number>;
  powerW: SensorValue<number>;
  cycleCount: SensorValue<number>;
}

export interface ThermalReading {
  hottestC: SensorValue<number>;
  hottestLabel: string | null;
  fanRpm: SensorValue<number>;
  sensorCount: number;
}

export interface GpuReading {
  usagePct: SensorValue<number>;
  temperatureC: SensorValue<number>;
}

export interface ProcessInfo {
  pid: number;
  name: string;
  cpuPct: number;
  memoryBytes: number;
}

export interface SystemInfo {
  osName: string;
  osVersion: string;
  kernelVersion: string;
  cpuBrand: string;
  logicalCores: number;
  uptimeSeconds: SensorValue<number>;
}

/**
 * A `null` group has not been sampled yet and renders as "Pending"; an
 * explicit unavailable sensor renders as "N/A" with its reason.
 */
export interface TelemetrySnapshot {
  updatedAt: number;
  cpu: CpuReading | null;
  memory: MemoryReading | null;
  network: NetworkReading | null;
  storage: StorageReading | null;
  battery: BatteryReading | null;
  thermal: ThermalReading | null;
  gpu: GpuReading | null;
  processes: SensorValue<ProcessInfo[]> | null;
  system: SystemInfo | null;
}

export interface SeriesDto {
  cpuPct: number[];
  memoryPct: number[];
  netRxBps: number[];
  netTxBps: number[];
  tempC: number[];
}

export interface TelemetryUpdateDto {
  snapshot: TelemetrySnapshot;
  series: SeriesDto;
}

// ---------------------------------------------------------------------------
// Widget geometry and window state
// ---------------------------------------------------------------------------

export interface WidgetGeometryDto {
  widthLogical: number;
  opacity: number;
  alwaysOnTop: boolean;
}

export interface WindowStateEvent {
  displayMode: DisplayMode;
  widget: WidgetGeometryDto;
  widgetHiddenReasons: string[];
  widgetVisible: boolean;
  widgetCollapsed: boolean;
  mainVisible: boolean;
  relaxVisible: boolean;
}

export type WindowAction =
  | "start_dragging"
  | "start_resize_right"
  | "open_dashboard"
  | "close_dashboard"
  | "hide_widget"
  | "show_widget"
  | "open_relax"
  | "close_relax"
  | "minimize"
  | "minimize_to_widget"
  | "toggle_always_on_top"
  | "quit";

export interface WindowCommandInput {
  action: WindowAction;
}

export interface WidgetGeometryInput {
  width?: number;
  opacity?: number;
  alwaysOnTop?: boolean;
}

export interface TestNotificationInput {
  title: string;
  body: string;
}

// ---------------------------------------------------------------------------
// Bootstrap payload
// ---------------------------------------------------------------------------

export type StorageStatusKind =
  | "healthy"
  | "recovered_from_corruption"
  | "degraded_in_memory";

export interface StorageStatusDto {
  status: StorageStatusKind;
  detail: string | null;
}

export interface BootstrapPayload {
  appVersion: string;
  activeTheme: ThemeDto;
  themeFollowsSystem: boolean;
  settings: SettingsDto;
  widgetGeometry: WidgetGeometryDto;
  capabilities: CapabilityDto[];
  initialTelemetry: TelemetryUpdateDto;
  initialWellbeing: WellbeingStateDto;
  monitors: MonitorDto[];
  environmentNotes: string[];
  windowPositioningSupported: boolean;
  transparencySupported: boolean;
  storageStatus: StorageStatusDto;
}

// ---------------------------------------------------------------------------
// Digital wellbeing & Relax DTOs (Phase 3)
// ---------------------------------------------------------------------------

export type WellbeingState =
  | "initializing"
  | "active"
  | "idle"
  | "locked"
  | "asleep"
  | "paused";

export type BreakSource = "reminder" | "manual";
export type BreakStatus =
  | "in_progress"
  | "completed"
  | "skipped"
  | "snoozed"
  | "interrupted";
export type FocusStatus =
  | "in_progress"
  | "completed"
  | "cancelled"
  | "interrupted";
export type NotificationKind =
  | "break"
  | "thermal"
  | "storage"
  | "battery"
  | "system";
export type NotificationSeverity = "info" | "warning" | "critical";
export type NotificationAction =
  | "shown"
  | "snoozed"
  | "opened_relax"
  | "dismissed";

export interface WellbeingSettingsDto {
  trackingEnabled: boolean;
  idleThresholdSec: number;
  breakIntervalMin: number;
  breakDurationMin: number;
  snoozeMin: number;
  breakNotificationsEnabled: boolean;
  relaxVolume: number;
  dailyTargetMin: number;
}

export interface DailyStatisticsDto {
  dayKey: string;
  activeSeconds: number;
  idleSeconds: number;
  lockedSeconds: number;
  focusSeconds: number;
  breakSeconds: number;
  breaksCompleted: number;
}

export interface HourlyActivityDto {
  hour: number;
  activeSeconds: number;
  idleSeconds: number;
  lockedSeconds: number;
}

export interface BreakScheduleDto {
  activeSinceResetSecs: number;
  intervalSecs: number;
  snoozedUntil: number | null;
  reminderPending: boolean;
}

export interface FocusSessionDto {
  active: boolean;
  startedAt: number | null;
  activeSeconds: number;
}

export interface RelaxSessionDto {
  active: boolean;
  sessionId: number | null;
  startedAt: number | null;
  plannedSeconds: number;
  source: BreakSource | null;
}

export interface NotificationRecordDto {
  id: number;
  ts: number;
  kind: NotificationKind;
  severity: NotificationSeverity;
  action: NotificationAction;
  snoozeUntil: number | null;
}

export interface WellbeingStateDto {
  state: WellbeingState;
  trackingEnabled: boolean;
  dailyTargetSecs: number;
  today: DailyStatisticsDto;
  hourly: HourlyActivityDto[];
  weekly: DailyStatisticsDto[];
  breakSchedule: BreakScheduleDto;
  focus: FocusSessionDto;
  relax: RelaxSessionDto;
  notifications: NotificationRecordDto[];
}

export interface BreakStartedDto {
  sessionId: number;
  startedAt: number;
  plannedSeconds: number;
  source: BreakSource;
}

export interface ToastDto {
  id: string;
  kind: string;
  title: string;
  body: string;
  createdAt: number;
}

export interface RelaxStartInput {
  source: BreakSource;
  plannedSeconds?: number;
}

export type RelaxFinishReason = "timer_finished" | "exited";

export interface RelaxFinishInput {
  reason: RelaxFinishReason;
}

export interface RelaxVolumeInput {
  volume: number;
}

// ---------------------------------------------------------------------------
// Recommendation engine, device health, and data controls (Phase 4)
// ---------------------------------------------------------------------------

export type Category =
  | "good"
  | "normal"
  | "warning"
  | "critical"
  | "unavailable"
  | "insufficient";

export type Severity = "info" | "warning" | "critical";

export type DimensionId =
  | "cpu"
  | "ram"
  | "thermal"
  | "storage"
  | "battery"
  | "wellbeing";

export type MetricUnit = "percent" | "celsius";

/** One transparent health dimension from ADR-0011. Unavailable values are `null`. */
export interface DimensionEvaluation {
  dimension: DimensionId;
  category: Category;
  rawValue: number | null;
  rawUnit: MetricUnit | null;
  subscore: number | null;
  baseWeight: number;
  effectiveWeight: number;
  contribution: number;
  reason: string;
  unavailability: UnavailabilityReason | null;
}

/** Structured informational recommendation. Never an automatic action. */
export interface Recommendation {
  id: string;
  severity: Severity;
  dimension: DimensionId;
  title: string;
  facts: string[];
  suggestion: string;
}

export interface Evaluation {
  rulesetVersion: number;
  status: Category;
  score: number | null;
  coveragePct: number;
  sufficient: boolean;
  hasCriticalDimension: boolean;
  dimensions: DimensionEvaluation[];
  recommendations: Recommendation[];
  disclaimer: string;
}

export interface HealthEvaluationDto {
  evaluation: Evaluation;
  evaluatedAt: number;
}

export interface HistoryDeletionDto {
  snapshots: number;
  hourly: number;
  daily: number;
  activitySessions: number;
  breakSessions: number;
  focusSessions: number;
  notifications: number;
}

export interface BackupInfoDto {
  fileName: string;
  createdAt: number;
  sizeBytes: number;
}

export interface RestoreBackupInput {
  fileName: string;
}

export interface RestoreBackupDto {
  settings: SettingsDto;
  theme: ThemeSelectionDto;
}
