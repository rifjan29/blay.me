import { Info, Sparkles } from "lucide-react";
import { useLocale } from "../../i18n/LocaleProvider";
import { SEVERITY_TONES } from "../../lib/health";
import type { DimensionId, Evaluation } from "../../lib/ipc/types";

interface InsightCardsProps {
  evaluation: Evaluation | null;
  loading?: boolean;
  error?: string | null;
  title: string;
  headingId: string;
  filterDimensions?: DimensionId[];
  emptyMessage?: string;
}

/**
 * Renders structured informational recommendations as escaped text cards.
 * There are no action buttons: the engine never performs automatic actions.
 */
export function InsightCards({
  evaluation,
  loading = false,
  error = null,
  title,
  headingId,
  filterDimensions,
  emptyMessage,
}: InsightCardsProps) {
  const { messages } = useLocale();
  const h = messages.health;
  const recommendations = evaluation
    ? evaluation.recommendations.filter(
        (recommendation) =>
          !filterDimensions ||
          filterDimensions.includes(recommendation.dimension),
      )
    : [];

  return (
    <section
      aria-labelledby={headingId}
      className="blay-card p-4 sm:p-5"
      data-insights-status={
        evaluation ? "ready" : loading ? "loading" : error ? "error" : "empty"
      }
    >
      <div className="flex items-center gap-2">
        <Sparkles
          aria-hidden="true"
          size={16}
          className="text-[var(--accent)]"
        />
        <h2
          id={headingId}
          className="text-[15px] font-semibold text-[var(--text-primary)]"
        >
          {title}
        </h2>
      </div>

      {!evaluation ? (
        <p
          role={loading ? "status" : undefined}
          className="mt-2 text-[12px] leading-relaxed text-[var(--text-secondary)]"
        >
          {loading
            ? h.insightsLoading
            : error
              ? h.insightsError
              : h.insightsWaiting}
        </p>
      ) : recommendations.length === 0 ? (
        <p className="mt-2 text-[12px] leading-relaxed text-[var(--text-secondary)]">
          {emptyMessage ?? h.insightsEmpty}
        </p>
      ) : (
        <div className="mt-3 grid gap-3 md:grid-cols-2">
          {recommendations.map((recommendation) => {
            const localized = h.recommendations[recommendation.id];
            const cardTitle = localized?.title ?? recommendation.title;
            const cardSuggestion =
              localized?.suggestion ?? recommendation.suggestion;
            return (
              <article
                key={recommendation.id}
                data-recommendation={recommendation.id}
                data-severity={recommendation.severity}
                className="rounded-[var(--radius-card)] border border-[var(--border-strong-color)] bg-[var(--surface-track)] p-3"
              >
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <h3 className="text-[13px] font-semibold text-[var(--text-primary)]">
                    {cardTitle}
                  </h3>
                  <span
                    className={[
                      "inline-flex items-center rounded-[var(--radius-badge)] border px-2 py-0.5 text-[10px] font-semibold",
                      SEVERITY_TONES[recommendation.severity],
                    ].join(" ")}
                  >
                    {h.severities[recommendation.severity]}
                  </span>
                </div>
                <p className="mt-0.5 text-[10px] uppercase tracking-[0.08em] text-[var(--text-muted)]">
                  {h.dimensions[recommendation.dimension]}
                </p>
                <ul className="mt-2 list-disc space-y-1 pl-4 text-[11px] leading-snug text-[var(--text-secondary)]">
                  {recommendation.facts.map((fact) => (
                    <li key={fact}>{fact}</li>
                  ))}
                </ul>
                <p className="mt-2 text-[11px] leading-snug text-[var(--text-primary)]">
                  {cardSuggestion}
                </p>
              </article>
            );
          })}
        </div>
      )}

      {evaluation ? (
        <p className="mt-3 flex items-start gap-1.5 text-[11px] text-[var(--text-muted)]">
          <Info aria-hidden="true" size={12} className="mt-0.5 shrink-0" />
          {h.insightsInformationalNote}
        </p>
      ) : null}
    </section>
  );
}
