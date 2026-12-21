import { HeartPulse, Info, LoaderCircle, ShieldAlert } from "lucide-react";
import { useLocale } from "../../i18n/LocaleProvider";
import {
  CATEGORY_TEXT_TONES,
  CATEGORY_TONES,
  formatHealthValue,
  insufficientExplanation,
} from "../../lib/health";
import type { HealthEvaluationDto } from "../../lib/ipc/types";
import { reasonLabel } from "../../lib/telemetry";

interface HealthSummaryCardProps {
  health: HealthEvaluationDto | null;
  loading: boolean;
  error: string | null;
  onRetry: () => void;
}

const RING_RADIUS = 34;
const RING_CIRCUMFERENCE = 2 * Math.PI * RING_RADIUS;

function ScoreRing({
  score,
  className,
  ariaLabel,
}: {
  score: number;
  className: string;
  ariaLabel: string;
}) {
  const progress = Math.max(0, Math.min(100, score));
  const dash = (RING_CIRCUMFERENCE * progress) / 100;
  return (
    <div
      className={`relative grid h-24 w-24 shrink-0 place-items-center ${className}`}
    >
      <svg
        viewBox="0 0 80 80"
        className="h-24 w-24 -rotate-90"
        role="img"
        aria-label={ariaLabel}
      >
        <circle
          cx="40"
          cy="40"
          r={RING_RADIUS}
          fill="none"
          stroke="var(--surface-track)"
          strokeWidth="7"
        />
        <circle
          cx="40"
          cy="40"
          r={RING_RADIUS}
          fill="none"
          stroke="currentColor"
          strokeWidth="7"
          strokeLinecap="round"
          strokeDasharray={`${dash} ${RING_CIRCUMFERENCE - dash}`}
        />
      </svg>
      <span
        aria-hidden="true"
        className="absolute text-[26px] font-bold leading-none tabular-nums tracking-tight"
      >
        {score}
      </span>
    </div>
  );
}

/**
 * Transparent health summary: numeric score only when the engine reports
 * sufficient coverage, otherwise an honest Insufficient/Unavailable state.
 * The per-dimension breakdown is one click away so everyday users aren't
 * overwhelmed by formula weights on first glance.
 */
export function HealthSummaryCard({
  health,
  loading,
  error,
  onRetry,
}: HealthSummaryCardProps) {
  const { language, localeTag, messages } = useLocale();
  const h = messages.health;
  const evaluation = health?.evaluation ?? null;
  const pending = evaluation === null && loading;
  const failed = evaluation === null && !loading && error !== null;
  const state = pending
    ? "loading"
    : failed
      ? "error"
      : evaluation?.status ?? "loading";

  return (
    <section
      aria-labelledby="health-heading"
      className="blay-card p-4 sm:p-5"
      data-health-status={state}
    >
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <HeartPulse
            aria-hidden="true"
            size={16}
            className="text-[var(--accent)]"
          />
          <h2
            id="health-heading"
            className="text-[15px] font-semibold text-[var(--text-primary)]"
          >
            {h.heading}
          </h2>
        </div>
        {evaluation ? (
          <span
            className={[
              "inline-flex items-center gap-1.5 rounded-[var(--radius-badge)] border px-2.5 py-1 text-[11px] font-semibold",
              CATEGORY_TONES[evaluation.status],
            ].join(" ")}
            data-health-category={evaluation.status}
          >
            {h.categories[evaluation.status]}
          </span>
        ) : null}
      </div>

      {pending ? (
        <div
          role="status"
          className="mt-4 flex items-center gap-2 rounded-[var(--radius-card)] bg-[var(--surface-track)] px-3 py-3 text-[12px] text-[var(--text-secondary)]"
        >
          <LoaderCircle
            aria-hidden="true"
            size={14}
            className="animate-spin text-[var(--accent)]"
          />
          {h.loading}
        </div>
      ) : failed ? (
        <div className="mt-4 space-y-2">
          <div
            role="alert"
            className="rounded-[var(--radius-card)] border border-[var(--danger)] bg-[var(--danger-soft)] px-3 py-2.5 text-[12px] text-[var(--text-primary)]"
          >
            {error}
          </div>
          <button type="button" onClick={onRetry} className="blay-button min-h-8">
            {h.retry}
          </button>
        </div>
      ) : evaluation ? (
        <>
          {error ? (
            <div
              role="alert"
              className="mt-3 rounded-[var(--radius-card)] border border-[var(--danger)] bg-[var(--danger-soft)] px-3 py-2 text-[11px] text-[var(--text-primary)]"
            >
              {error}
            </div>
          ) : null}

          <div className="mt-4 flex flex-wrap items-center gap-4">
            {evaluation.sufficient && evaluation.score !== null ? (
              <ScoreRing
                score={evaluation.score}
                className={CATEGORY_TEXT_TONES[evaluation.status]}
                ariaLabel={`${h.heading} ${evaluation.score} / 100`}
              />
            ) : (
              <div
                aria-hidden="true"
                className="grid h-24 w-24 shrink-0 place-items-center rounded-full border border-dashed border-[var(--border-strong-color)] bg-[var(--surface-track)] text-[24px] font-bold text-[var(--text-muted)]"
              >
                —
              </div>
            )}
            <div className="min-w-0 flex-1 basis-52">
              {evaluation.sufficient && evaluation.score !== null ? (
                <p className="text-[13px] leading-relaxed text-[var(--text-secondary)]">
                  <span
                    className={`font-semibold ${CATEGORY_TEXT_TONES[evaluation.status]}`}
                  >
                    {h.categories[evaluation.status]}
                  </span>{" "}
                  — {h.scoreSummary(
                    h.categories[evaluation.status],
                    evaluation.dimensions.length,
                  )}
                </p>
              ) : (
                <p className="text-[13px] leading-relaxed text-[var(--text-secondary)]">
                  <span className="font-semibold text-[var(--warn)]">
                    {h.categories[evaluation.status]}
                  </span>{" "}
                  —{" "}
                  {insufficientExplanation(
                    evaluation.status,
                    evaluation.coveragePct,
                    language,
                  )}
                </p>
              )}
              <p className="mt-2 text-[11px] text-[var(--text-muted)]">
                {h.coverageLine(
                  evaluation.coveragePct,
                  evaluation.rulesetVersion,
                  health
                    ? new Date(health.evaluatedAt * 1000).toLocaleTimeString(
                        localeTag,
                        {
                          hour: "2-digit",
                          minute: "2-digit",
                          second: "2-digit",
                        },
                      )
                    : undefined,
                )}
              </p>
              <p className="mt-2 inline-flex items-center gap-1.5 rounded-[var(--radius-badge)] border border-[var(--border-strong-color)] bg-[var(--surface-track)] px-2 py-1 text-[11px] font-medium text-[var(--text-secondary)]">
                <Info aria-hidden="true" size={11} />
                {h.disclaimer}
              </p>
            </div>
          </div>

          {evaluation.hasCriticalDimension ? (
            <div
              role="status"
              className="mt-4 flex items-start gap-2 rounded-[var(--radius-card)] border border-[var(--warn)] bg-[var(--warn-soft)] px-3 py-2 text-[12px] text-[var(--text-primary)]"
            >
              <ShieldAlert
                aria-hidden="true"
                size={14}
                className="mt-0.5 shrink-0 text-[var(--warn)]"
              />
              <span>{h.criticalNotice}</span>
            </div>
          ) : null}

          <details className="blay-rule-top mt-4 pt-3">
            <summary className="cursor-pointer list-none text-[12px] font-medium text-[var(--text-secondary)] hover:text-[var(--text-primary)]">
              {h.breakdownToggle}
            </summary>
            <ul
              aria-label={h.breakdownAria}
              className="mt-3 grid gap-2 sm:grid-cols-2"
            >
              {evaluation.dimensions.map((dimension) => (
                <li
                  key={dimension.dimension}
                  data-dimension={dimension.dimension}
                  data-category={dimension.category}
                  className="rounded-[var(--radius-card)] border border-[var(--border-strong-color)] bg-[var(--surface-track)] p-3"
                >
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-[12px] font-semibold text-[var(--text-primary)]">
                      {h.dimensions[dimension.dimension]}
                    </span>
                    <span
                      className={[
                        "inline-flex items-center rounded-[var(--radius-badge)] border px-2 py-0.5 text-[10px] font-semibold",
                        CATEGORY_TONES[dimension.category],
                      ].join(" ")}
                    >
                      {h.categories[dimension.category]}
                    </span>
                  </div>
                  <div className="mt-2 grid grid-cols-2 gap-x-3 gap-y-1 text-[11px]">
                    <span className="text-[var(--text-muted)]">
                      {h.readingLabel}{" "}
                      <span className="font-semibold text-[var(--text-primary)]">
                        {formatHealthValue(
                          dimension.rawValue,
                          dimension.rawUnit,
                        )}
                      </span>
                    </span>
                    <span className="text-[var(--text-muted)]">
                      {h.subscoreLabel}{" "}
                      <span className="font-semibold tabular-nums text-[var(--text-primary)]">
                        {dimension.subscore !== null
                          ? dimension.subscore.toFixed(1)
                          : "—"}
                      </span>
                    </span>
                    <span className="text-[var(--text-muted)]">
                      {h.weightLabel(
                        dimension.effectiveWeight,
                        dimension.baseWeight,
                      )}
                    </span>
                    <span className="text-[var(--text-muted)]">
                      {h.contributionLabel}{" "}
                      <span className="font-semibold tabular-nums text-[var(--text-primary)]">
                        {dimension.subscore !== null
                          ? dimension.contribution.toFixed(1)
                          : "—"}
                      </span>
                    </span>
                  </div>
                  {dimension.unavailability ? (
                    <p className="mt-1.5 text-[11px] text-[var(--text-muted)]">
                      {h.unavailablePrefix(
                        reasonLabel(dimension.unavailability, language),
                      )}
                    </p>
                  ) : null}
                  <p className="mt-1.5 text-[11px] leading-snug text-[var(--text-secondary)]">
                    {dimension.reason}
                  </p>
                </li>
              ))}
            </ul>
          </details>
        </>
      ) : null}
    </section>
  );
}
