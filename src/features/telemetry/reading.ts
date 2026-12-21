import type {
  BatteryState,
  ProcessInfo,
  SensorValue,
  TelemetrySnapshot,
} from "../../lib/ipc/types";

/** UI state for one metric group: pending (no sample yet), unavailable (N/A + reason), or available. */
export type Reading<T> =
  | { status: "pending" }
  | { status: "unavailable"; reason: string }
  | { status: "available"; value: T };

export function fromSensor<T>(sensor: SensorValue<T> | undefined): Reading<T> {
  if (!sensor) return { status: "pending" };
  if (sensor.status === "unavailable") {
    return { status: "unavailable", reason: sensor.value };
  }
  return { status: "available", value: sensor.value };
}

export function cpuUsage(snapshot: TelemetrySnapshot): Reading<number> {
  if (!snapshot.cpu) return { status: "pending" };
  return fromSensor(snapshot.cpu.usagePct);
}

export function cpuFrequency(snapshot: TelemetrySnapshot): Reading<number> {
  if (!snapshot.cpu) return { status: "pending" };
  return fromSensor(snapshot.cpu.frequencyMhz);
}

function ratioPercent(
  groupPresent: boolean,
  used: SensorValue<number> | undefined,
  total: SensorValue<number> | undefined,
): Reading<number> {
  if (!groupPresent || !used || !total) return { status: "pending" };
  if (used.status === "unavailable") {
    return { status: "unavailable", reason: used.value };
  }
  if (total.status === "unavailable") {
    return { status: "unavailable", reason: total.value };
  }
  if (!(total.value > 0)) {
    return { status: "unavailable", reason: "read_failed" };
  }
  return { status: "available", value: (used.value / total.value) * 100 };
}

export function memoryPercent(snapshot: TelemetrySnapshot): Reading<number> {
  return ratioPercent(
    snapshot.memory !== null,
    snapshot.memory?.usedBytes,
    snapshot.memory?.totalBytes,
  );
}

export function storagePercent(snapshot: TelemetrySnapshot): Reading<number> {
  return ratioPercent(
    snapshot.storage !== null,
    snapshot.storage?.usedBytes,
    snapshot.storage?.totalBytes,
  );
}

export function batteryPercent(snapshot: TelemetrySnapshot): Reading<number> {
  if (!snapshot.battery) return { status: "pending" };
  return fromSensor(snapshot.battery.percent);
}

export function batteryCharging(
  snapshot: TelemetrySnapshot,
): Reading<BatteryState> {
  if (!snapshot.battery) return { status: "pending" };
  return fromSensor(snapshot.battery.state);
}

export function networkRates(
  snapshot: TelemetrySnapshot,
): Reading<{ rxBps: number; txBps: number }> {
  if (!snapshot.network) return { status: "pending" };
  const rx = fromSensor(snapshot.network.rxBps);
  if (rx.status === "unavailable") return rx;
  const tx = fromSensor(snapshot.network.txBps);
  if (tx.status === "unavailable") return tx;
  if (rx.status === "pending" || tx.status === "pending") {
    return { status: "pending" };
  }
  return { status: "available", value: { rxBps: rx.value, txBps: tx.value } };
}

export function thermalHottest(snapshot: TelemetrySnapshot): Reading<number> {
  if (!snapshot.thermal) return { status: "pending" };
  return fromSensor(snapshot.thermal.hottestC);
}

export function gpuUsage(snapshot: TelemetrySnapshot): Reading<number> {
  if (!snapshot.gpu) return { status: "pending" };
  return fromSensor(snapshot.gpu.usagePct);
}

export function mapReading<T, U>(
  reading: Reading<T>,
  map: (value: T) => U,
): Reading<U> {
  if (reading.status !== "available") return reading;
  return { status: "available", value: map(reading.value) };
}

export function topProcesses(
  snapshot: TelemetrySnapshot,
): Reading<ProcessInfo[]> {
  const processes = snapshot.processes;
  if (!processes) return { status: "pending" };
  if (processes.status === "unavailable") {
    return { status: "unavailable", reason: processes.value };
  }
  return { status: "available", value: processes.value };
}
