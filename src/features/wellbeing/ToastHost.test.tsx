import { act, fireEvent, render, screen, within } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ToastDto } from "../../lib/ipc/types";
import { ToastHost } from "./ToastHost";

const listeners = vi.hoisted(() => ({
  appToast: null as ((toast: ToastDto) => void) | null,
  listenAppToast: vi.fn(),
}));

vi.mock("../../lib/ipc/events", () => ({
  listenAppToast: listeners.listenAppToast,
}));

function emitToast(id: string, title = "Kelamaan melototin layar nih") {
  act(() => {
    listeners.appToast?.({
      id,
      kind: "break_reminder",
      title,
      body: "Rehat bentar yuk.",
      createdAt: 1766230000,
    });
  });
}

describe("ToastHost", () => {
  beforeEach(() => {
    listeners.appToast = null;
    listeners.listenAppToast.mockReset();
    listeners.listenAppToast.mockImplementation(
      (handler: (toast: ToastDto) => void) => {
        listeners.appToast = handler;
        return Promise.resolve(() => {});
      },
    );
  });

  it("renders incoming reminders and triggers their actions", async () => {
    const onStartBreak = vi.fn();
    const onSnooze = vi.fn();
    const onDismiss = vi.fn();
    const view = render(
      <ToastHost
        onStartBreak={onStartBreak}
        onSnooze={onSnooze}
        onDismiss={onDismiss}
      />,
    );
    await act(async () => {
      await Promise.resolve();
    });
    expect(screen.queryByRole("status")).not.toBeInTheDocument();

    emitToast("one");
    const toast = screen.getByRole("status", {
      name: "Kelamaan melototin layar nih",
    });
    expect(within(toast).getByText("Rehat bentar yuk.")).toBeInTheDocument();

    fireEvent.click(within(toast).getByRole("button", { name: "Mulai rehat" }));
    expect(onStartBreak).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole("status")).not.toBeInTheDocument();

    emitToast("two");
    fireEvent.click(screen.getByRole("button", { name: "Tunda bentar" }));
    expect(onSnooze).toHaveBeenCalledTimes(1);

    emitToast("three");
    fireEvent.click(screen.getByRole("button", { name: "Nanti aja" }));
    expect(onDismiss).toHaveBeenCalledTimes(1);

    emitToast("four");
    fireEvent.click(screen.getByRole("button", { name: "Tutup pengingat" }));
    expect(screen.queryByRole("status")).not.toBeInTheDocument();
    view.unmount();
  });

  it("keeps at most three toasts visible", async () => {
    render(
      <ToastHost onStartBreak={vi.fn()} onSnooze={vi.fn()} onDismiss={vi.fn()} />,
    );
    await act(async () => {
      await Promise.resolve();
    });

    emitToast("a", "First reminder");
    emitToast("b", "Second reminder");
    emitToast("c", "Third reminder");
    emitToast("d", "Fourth reminder");

    const statuses = screen.getAllByRole("status");
    expect(statuses).toHaveLength(3);
    expect(screen.queryByText("First reminder")).not.toBeInTheDocument();
    expect(screen.getByText("Second reminder")).toBeInTheDocument();
    expect(screen.getByText("Fourth reminder")).toBeInTheDocument();
  });
});
