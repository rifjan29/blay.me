/**
 * Tauri rejects `invoke` with the serialized Rust error value (`AppError`:
 * `{ code, message }`) rather than an `Error` instance. Extract its message
 * when present instead of falling back to a generic string.
 */
export function errorMessage(error: unknown): string {
  if (error instanceof Error && error.message.trim()) {
    return error.message;
  }
  if (typeof error === "string" && error.trim()) {
    return error;
  }
  if (typeof error === "object" && error !== null) {
    const candidate = (error as { message?: unknown }).message;
    if (typeof candidate === "string" && candidate.trim()) {
      return candidate.trim();
    }
  }
  return "An unexpected error occurred.";
}
