import { useEffect, useState } from "react";
import { fetchHealthEvaluation } from "../lib/ipc/commands";
import { errorMessage } from "../lib/ipc/errors";
import { listenHealthUpdate } from "../lib/ipc/events";
import type { HealthEvaluationDto } from "../lib/ipc/types";

export interface HealthState {
  health: HealthEvaluationDto | null;
  loading: boolean;
  error: string | null;
  refresh: () => void;
}

/**
 * Loads the deterministic health evaluation and subscribes to
 * `health:update`. The engine runs in Rust; the UI never computes or invents
 * a score from partial readings.
 */
export function useHealth(): HealthState {
  const [health, setHealth] = useState<HealthEvaluationDto | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;

    const apply = (next: HealthEvaluationDto) => {
      if (!active) return;
      setHealth((previous) =>
        previous === null || next.evaluatedAt >= previous.evaluatedAt
          ? next
          : previous,
      );
      setLoading(false);
      setError(null);
    };

    listenHealthUpdate(apply)
      .then((stop) => {
        if (active) unlisten = stop;
        else stop();
      })
      .catch(() => {
        /* Browser preview has no event bridge; the fetch error shows below. */
      });

    fetchHealthEvaluation()
      .then(apply)
      .catch((cause: unknown) => {
        if (!active) return;
        setLoading(false);
        setError(errorMessage(cause));
      });

    return () => {
      active = false;
      unlisten?.();
    };
  }, [attempt]);

  return {
    health,
    loading,
    error,
    refresh: () => {
      setLoading(true);
      setError(null);
      setAttempt((value) => value + 1);
    },
  };
}
