/*
 * Pre-paint theme cache.
 *
 * SQLite is the source of truth. This tiny cache only prevents a flash of the
 * wrong theme while the Rust bootstrap response is in flight. It is updated by
 * ThemeProvider after a theme has been applied successfully.
 *
 * System mode maps the OS color scheme onto dark:glass / light:glass, so the
 * cached flag is read before first paint as well.
 */
(function () {
  try {
    var root = document.documentElement;
    var search = window.location.search || "";
    if (search.indexOf("window=widget") !== -1) {
      root.setAttribute("data-window", "widget");
    } else if (search.indexOf("window=relax") !== -1) {
      root.setAttribute("data-window", "relax");
    } else {
      root.setAttribute("data-window", "main");
    }

    var colors = ["dark", "light", "neon"];
    var surfaces = ["glass", "flat", "clay"];
    var followSystem =
      window.localStorage.getItem("blay.followSystem.v1") === "true";
    var color;
    var surface;

    if (followSystem) {
      var prefersDark = true;
      if (typeof window.matchMedia === "function") {
        prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
      }
      color = prefersDark ? "dark" : "light";
      surface = "glass";
    } else {
      var raw = window.localStorage.getItem("blay.theme.v1");
      if (!raw) return;
      var parts = raw.split(":");
      if (
        parts.length !== 2 ||
        colors.indexOf(parts[0]) === -1 ||
        surfaces.indexOf(parts[1]) === -1
      ) {
        return;
      }
      color = parts[0];
      surface = parts[1];
    }

    root.setAttribute("data-color", color);
    root.setAttribute("data-surface", surface);
    root.style.colorScheme = color === "light" ? "light" : "dark";
  } catch {
    /* A missing or unavailable localStorage must never block startup. */
  }
})();
