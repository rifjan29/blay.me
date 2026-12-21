import "@testing-library/jest-dom/vitest";
import { cleanup } from "@testing-library/react";
import { afterEach } from "vitest";

afterEach(() => {
  cleanup();
  window.localStorage.clear();
  delete document.documentElement.dataset.color;
  delete document.documentElement.dataset.surface;
  document.documentElement.style.colorScheme = "";
});
