import { useCallback, useEffect, useState } from "react";
import { fetchBootstrap } from "./ipc/commands";
import { errorMessage } from "./ipc/errors";
import type { BootstrapPayload } from "./ipc/types";

export type BootstrapState =
  | { status: "loading" }
  | { status: "ready"; data: BootstrapPayload }
  | { status: "error"; message: string };

export function useBootstrap() {
  const [state, setState] = useState<BootstrapState>({ status: "loading" });
  const [attempt, setAttempt] = useState(0);

  const retry = useCallback(() => {
    setState({ status: "loading" });
    setAttempt((current) => current + 1);
  }, []);

  useEffect(() => {
    let active = true;
    fetchBootstrap()
      .then((data) => {
        if (active) setState({ status: "ready", data });
      })
      .catch((cause: unknown) => {
        if (active) {
          setState({ status: "error", message: errorMessage(cause) });
        }
      });
    return () => {
      active = false;
    };
  }, [attempt]);

  return { state, retry };
}
