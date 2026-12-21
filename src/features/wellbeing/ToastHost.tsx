import { Coffee, BellRing, X } from "lucide-react";
import { useEffect, useState } from "react";
import { useLocale } from "../../i18n/LocaleProvider";
import { listenAppToast } from "../../lib/ipc/events";
import type { ToastDto } from "../../lib/ipc/types";

interface ToastHostProps {
  onStartBreak: () => void;
  onSnooze: () => void;
  onDismiss: () => void;
}

const MAX_VISIBLE_TOASTS = 3;

/** Renders transient in-app reminders pushed through `app:toast`. */
export function ToastHost({
  onStartBreak,
  onSnooze,
  onDismiss,
}: ToastHostProps) {
  const { messages } = useLocale();
  const [toasts, setToasts] = useState<ToastDto[]>([]);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    listenAppToast((toast) => {
      if (!active) return;
      setToasts((previous) => {
        const withoutDuplicate = previous.filter((item) => item.id !== toast.id);
        return [...withoutDuplicate, toast].slice(-MAX_VISIBLE_TOASTS);
      });
    })
      .then((stop) => {
        if (active) unlisten = stop;
        else stop();
      })
      .catch(() => {
        /* Browser preview mode has no event bridge. */
      });
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  if (toasts.length === 0) return null;

  const remove = (id: string) =>
    setToasts((previous) => previous.filter((item) => item.id !== id));

  return (
    <div
      aria-label={messages.toast.regionAria}
      className="pointer-events-none fixed bottom-4 right-4 z-50 flex w-[min(22rem,calc(100vw-2rem))] flex-col gap-2"
    >
      {toasts.map((toast) => (
        <section
          key={toast.id}
          role="status"
          aria-label={toast.title}
          className="blay-card-elevated pointer-events-auto p-3.5 shadow-xl"
        >
          <div className="flex items-start gap-2.5">
            <span className="mt-0.5 grid h-7 w-7 shrink-0 place-items-center rounded-full bg-[var(--accent-soft)] text-[var(--accent)]">
              <BellRing aria-hidden="true" size={14} />
            </span>
            <div className="min-w-0 flex-1">
              <p className="text-[12px] font-semibold text-[var(--text-primary)]">
                {toast.title}
              </p>
              <p className="mt-0.5 text-[11px] leading-snug text-[var(--text-secondary)]">
                {toast.body}
              </p>
            </div>
            <button
              type="button"
              aria-label={messages.toast.closeAria}
              onClick={() => remove(toast.id)}
              className="rounded p-0.5 text-[var(--text-muted)] hover:text-[var(--text-primary)]"
            >
              <X aria-hidden="true" size={13} />
            </button>
          </div>
          <div className="mt-3 flex flex-wrap gap-1.5">
            <button
              type="button"
              onClick={() => {
                remove(toast.id);
                onStartBreak();
              }}
              className="blay-button blay-button-primary min-h-8 px-2.5 text-[11px]"
            >
              <Coffee aria-hidden="true" size={12} />
              {messages.toast.startBreak}
            </button>
            <button
              type="button"
              onClick={() => {
                remove(toast.id);
                onSnooze();
              }}
              className="blay-button min-h-8 px-2.5 text-[11px]"
            >
              {messages.toast.snooze}
            </button>
            <button
              type="button"
              onClick={() => {
                remove(toast.id);
                onDismiss();
              }}
              className="blay-button blay-button-ghost min-h-8 px-2.5 text-[11px]"
            >
              {messages.toast.dismiss}
            </button>
          </div>
        </section>
      ))}
    </div>
  );
}
