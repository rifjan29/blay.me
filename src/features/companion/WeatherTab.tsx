import {
  AlertTriangle,
  Cloud,
  CloudRain,
  Droplets,
  LocateFixed,
  RefreshCw,
  Search,
  Sun,
  Wind,
} from "lucide-react";
import { useState } from "react";
import {
  DEFAULT_COMPANION_CONFIG,
  type CompanionController,
} from "../../hooks/useCompanion";
import type { Language, LocationCandidate } from "../../lib/ipc/types";

interface WeatherTabProps {
  companion: CompanionController;
  language: Language;
}

const CONDITION_LABELS: Record<string, { id: string; en: string }> = {
  clear: { id: "Cerah", en: "Clear" },
  partly_cloudy: { id: "Berawan ringan", en: "Partly cloudy" },
  overcast: { id: "Mendung", en: "Overcast" },
  fog: { id: "Berkabut", en: "Foggy" },
  drizzle: { id: "Gerimis", en: "Drizzle" },
  rain: { id: "Hujan", en: "Rain" },
  snow: { id: "Salju", en: "Snow" },
  thunderstorm: { id: "Badai petir", en: "Thunderstorm" },
  cloudy: { id: "Berawan", en: "Cloudy" },
};

function formatLastUpdated(ts: number, isId: boolean): string {
  const dt = new Date(ts * 1000);
  const hh = String(dt.getHours()).padStart(2, "0");
  const mm = String(dt.getMinutes()).padStart(2, "0");
  return isId ? `Diperbarui ${hh}:${mm}` : `Updated ${hh}:${mm}`;
}

export function WeatherTab({ companion, language }: WeatherTabProps) {
  const isId = language === "id";
  const cfg = companion.state?.config ?? DEFAULT_COMPANION_CONFIG;
  const weather = companion.state?.weather ?? null;
  const weatherErr = companion.state?.weatherError ?? null;

  const [query, setQuery] = useState("");
  const [results, setResults] = useState<LocationCandidate[]>([]);
  const [searching, setSearching] = useState(false);
  const [confirmAuto, setConfirmAuto] = useState(false);

  const handleSearch = async () => {
    if (query.trim().length < 2) return;
    setSearching(true);
    const list = await companion.searchLocations(query.trim());
    setResults(list);
    setSearching(false);
  };

  const handlePickLocation = async (loc: LocationCandidate) => {
    const label = loc.country ? `${loc.name}, ${loc.country}` : loc.name;
    setResults([]);
    setQuery("");
    await companion.saveConfig({
      ...cfg,
      weather: {
        ...cfg.weather,
        enabled: true,
        locationName: label,
        latitude: loc.latitude,
        longitude: loc.longitude,
      },
      prayer: {
        ...cfg.prayer,
        locationName: label,
        latitude: loc.latitude,
        longitude: loc.longitude,
      },
    });
  };

  const condLabel = weather
    ? isId
      ? (CONDITION_LABELS[weather.conditionKey]?.id ?? weather.conditionKey)
      : (CONDITION_LABELS[weather.conditionKey]?.en ?? weather.conditionKey)
    : "";

  return (
    <div className="space-y-2.5">
      {/* Search & Location Bar */}
      <div className="blay-widget-surface space-y-2 p-2.5">
        <div className="flex items-center gap-1.5">
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter") void handleSearch();
            }}
            placeholder={
              isId ? "Cari kota manual (mis. Bandung)..." : "Search city manually..."
            }
            className="blay-input min-w-0 flex-1 text-[11px]"
          />
          <button
            type="button"
            disabled={searching || query.trim().length < 2}
            onClick={() => void handleSearch()}
            aria-label={isId ? "Cari lokasi" : "Search location"}
            className="grid h-8 w-8 shrink-0 place-items-center rounded-[var(--radius-button)] border border-[var(--border-strong-color)] bg-[var(--surface-tile)] text-[var(--text-primary)] hover:bg-[var(--surface-tile-hover)]"
          >
            <Search aria-hidden="true" size={12} />
          </button>
          <button
            type="button"
            disabled={companion.busy}
            onClick={() => void companion.doRefreshWeather()}
            aria-label={isId ? "Segarkan cuaca" : "Refresh weather"}
            className="grid h-8 w-8 shrink-0 place-items-center rounded-[var(--radius-button)] border border-[var(--border-strong-color)] bg-[var(--surface-tile)] text-[var(--text-primary)] hover:bg-[var(--surface-tile-hover)]"
          >
            <RefreshCw
              aria-hidden="true"
              size={12}
              className={companion.busy ? "animate-spin" : ""}
            />
          </button>
        </div>

        {results.length > 0 ? (
          <div className="divide-y divide-[var(--border-color)] rounded-[var(--radius-button)] border border-[var(--border-color)] bg-[var(--surface-base)]">
            {results.map((item) => (
              <button
                key={`${item.name}-${item.latitude}-${item.longitude}`}
                type="button"
                onClick={() => void handlePickLocation(item)}
                className="flex w-full items-center justify-between px-2.5 py-1.5 text-left text-[10px] hover:bg-[var(--surface-tile-hover)]"
              >
                <span className="truncate font-semibold text-[var(--text-primary)]">
                  {item.name}
                  {item.admin1 ? `, ${item.admin1}` : ""}
                </span>
                <span className="shrink-0 text-[var(--text-muted)]">
                  {item.country}
                </span>
              </button>
            ))}
          </div>
        ) : null}

        {/* Explicit-consent automatic location */}
        <div className="flex items-center justify-between gap-2 text-[10px]">
          <span className="truncate text-[var(--text-muted)]">
            {cfg.weather.locationName}
          </span>
          {confirmAuto ? (
            <div className="flex shrink-0 items-center gap-1">
              <button
                type="button"
                onClick={() => {
                  setConfirmAuto(false);
                  void companion.detectLocation(true);
                }}
                className="rounded bg-[var(--accent)] px-2 py-0.5 font-semibold text-[var(--accent-text)]"
              >
                {isId ? "Izinkan" : "Allow"}
              </button>
              <button
                type="button"
                onClick={() => setConfirmAuto(false)}
                className="rounded border border-[var(--border-color)] px-1.5 py-0.5 text-[var(--text-secondary)]"
              >
                {isId ? "Batal" : "Cancel"}
              </button>
            </div>
          ) : (
            <button
              type="button"
              onClick={() => setConfirmAuto(true)}
              className="inline-flex shrink-0 items-center gap-1 text-[var(--accent)] hover:underline"
            >
              <LocateFixed aria-hidden="true" size={11} />
              {isId ? "Deteksi otomatis" : "Auto-detect"}
            </button>
          )}
        </div>
      </div>

      {/* Extreme Alert Banner */}
      {weather?.extremeAlert ? (
        <div className="flex items-start gap-2 rounded-[var(--radius-card)] border border-[var(--danger)] bg-[var(--danger-soft)] p-2.5 text-[10px] text-[var(--text-primary)]">
          <AlertTriangle
            aria-hidden="true"
            size={14}
            className="mt-0.5 shrink-0 text-[var(--danger)]"
          />
          <div>
            <div className="font-bold text-[var(--danger)]">
              {isId ? "Peringatan Cuaca Ekstrem" : "Extreme Weather Alert"}
            </div>
            <div>
              {isId
                ? "Terdeteksi potensi cuaca ekstrem di lokasimu. Tetap waspada dan aman."
                : "Severe weather detected for your location. Stay safe indoors."}
            </div>
          </div>
        </div>
      ) : null}

      {/* Current Weather Summary */}
      {weather ? (
        <>
          <div className="blay-widget-surface p-3">
            <div className="flex items-center justify-between gap-2">
              <div>
                <div className="text-[22px] font-bold tabular-nums leading-none text-[var(--text-primary)]">
                  {Math.round(weather.currentTempC)}°C
                </div>
                <div className="mt-1 text-[11px] font-semibold text-[var(--text-secondary)]">
                  {condLabel} · {isId ? "Terasa" : "Feels"}{" "}
                  {Math.round(weather.feelsLikeC)}°C
                </div>
              </div>
              <div className="grid h-10 w-10 place-items-center rounded-full bg-[var(--accent-soft)] text-[var(--accent)]">
                {weather.isRainingNow ? (
                  <CloudRain aria-hidden="true" size={20} />
                ) : weather.conditionKey === "clear" ? (
                  <Sun aria-hidden="true" size={20} />
                ) : (
                  <Cloud aria-hidden="true" size={20} />
                )}
              </div>
            </div>

            <div className="mt-2.5 grid grid-cols-3 gap-1.5 text-[10px]">
              <div className="blay-widget-cell px-2 py-1 text-center">
                <div className="flex items-center justify-center gap-1 text-[var(--text-muted)]">
                  <Droplets aria-hidden="true" size={10} />
                  {isId ? "Hujan" : "Rain"}
                </div>
                <div className="font-bold tabular-nums text-[var(--text-primary)]">
                  {weather.nextRainProbPct}%
                </div>
              </div>
              <div className="blay-widget-cell px-2 py-1 text-center">
                <div className="text-[var(--text-muted)]">
                  {isId ? "Lembap" : "Humid"}
                </div>
                <div className="font-bold tabular-nums text-[var(--text-primary)]">
                  {weather.humidityPct}%
                </div>
              </div>
              <div className="blay-widget-cell px-2 py-1 text-center">
                <div className="flex items-center justify-center gap-1 text-[var(--text-muted)]">
                  <Wind aria-hidden="true" size={10} />
                  {isId ? "Angin" : "Wind"}
                </div>
                <div className="font-bold tabular-nums text-[var(--text-primary)]">
                  {Math.round(weather.windKmh)} km/h
                </div>
              </div>
            </div>
          </div>

          {/* Hourly Forecast */}
          {weather.hourly.length > 0 ? (
            <div className="blay-widget-surface p-2.5">
              <div className="mb-1.5 text-[10px] font-semibold uppercase tracking-[0.07em] text-[var(--text-muted)]">
                {isId ? "Prakiraan Per Jam" : "Hourly Forecast"}
              </div>
              <div className="grid grid-cols-6 gap-1 text-center text-[10px]">
                {weather.hourly.slice(0, 6).map((h) => {
                  const hh = h.time.slice(11, 16) || h.time;
                  return (
                    <div
                      key={h.time}
                      className="rounded-[var(--radius-button)] bg-[var(--surface-tile)] py-1"
                    >
                      <div className="text-[9px] text-[var(--text-muted)]">
                        {hh}
                      </div>
                      <div className="font-bold tabular-nums text-[var(--text-primary)]">
                        {Math.round(h.tempC)}°
                      </div>
                      <div className="text-[9px] tabular-nums text-[var(--secondary)]">
                        {h.precipProbPct}%
                      </div>
                    </div>
                  );
                })}
              </div>
            </div>
          ) : null}

          {/* Daily Forecast */}
          {weather.daily.length > 0 ? (
            <div className="blay-widget-surface divide-y divide-[var(--border-color)] px-2.5 py-1">
              {weather.daily.slice(0, 5).map((d) => (
                <div
                  key={d.date}
                  className="flex items-center justify-between py-1 text-[10px]"
                >
                  <span className="font-medium tabular-nums text-[var(--text-secondary)]">
                    {d.date.slice(5)}
                  </span>
                  <span className="text-[var(--secondary)] tabular-nums">
                    {d.precipProbMaxPct}% {isId ? "hujan" : "rain"}
                  </span>
                  <span className="font-semibold tabular-nums text-[var(--text-primary)]">
                    {Math.round(d.tempMinC)}° / {Math.round(d.tempMaxC)}°
                  </span>
                </div>
              ))}
            </div>
          ) : null}

          {/* Cache footer */}
          <div className="flex items-center justify-between px-0.5 text-[9px] text-[var(--text-muted)]">
            <span>
              {formatLastUpdated(weather.fetchedAt, isId)}
              {weather.fromCache ? (isId ? " · Cache lokal" : " · Local cache") : ""}
            </span>
            <span>{weather.source}</span>
          </div>
        </>
      ) : (
        <div className="blay-widget-surface p-3 text-[11px] text-[var(--text-secondary)]">
          {weatherErr
            ? weatherErr
            : isId
              ? "Belum ada data cuaca tersimpan. Klik tombol segarkan di atas untuk mengambil prakiraan."
              : "No cached weather yet. Click refresh above to load forecast."}
        </div>
      )}
    </div>
  );
}
