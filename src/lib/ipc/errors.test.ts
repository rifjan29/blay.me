import { describe, expect, it } from "vitest";
import { errorMessage } from "./errors";

describe("errorMessage", () => {
  it("reads messages from Error instances and strings", () => {
    expect(errorMessage(new Error("Storage offline"))).toBe("Storage offline");
    expect(errorMessage("Permission denied")).toBe("Permission denied");
  });

  it("reads the serialized AppError shape returned by Tauri commands", () => {
    expect(
      errorMessage({
        code: "Validation",
        message: "The requested theme is not available.",
      }),
    ).toBe("The requested theme is not available.");
  });

  it("falls back for empty or unrecognized errors without exposing objects", () => {
    expect(errorMessage(new Error(""))).toBe("An unexpected error occurred.");
    expect(errorMessage({ code: "Internal" })).toBe(
      "An unexpected error occurred.",
    );
    expect(errorMessage(null)).toBe("An unexpected error occurred.");
  });
});
