# ADR-0013: Companion v2 Opt-In Modules, Blay Sense & Side-by-Side Drawer

- **Status:** Accepted
- **Date:** 2026-12-22
- **Related ADRs:** ADR-0002, ADR-0006, ADR-0007, ADR-0008, ADR-0009, ADR-0011

## Context

`blay.me` started as a lightweight, 100% local-first desktop monitoring and digital wellbeing widget. Users requested an evolution into a daily desktop companion without sacrificing its compact floating widget identity, low CPU/RAM footprint, or strict security boundaries:

1. Distinct **Santai Mode** (normal non-blocking desktop usage) vs **Fokus Mode** (Pomodoro timer + notification filtering, exitable anytime) separated cleanly from the optional fullscreen Break Sanctuary (`RelaxApp`).
2. **Smart Weather Companion** with rain/extreme alerts, manual city search, local SQLite cache, and consent-gated auto-location.
3. **Prayer & Ramadan Companion** (100% optional, 100% offline astronomical calculation, opt-in Azan sound OFF by default).
4. **Daily Life Reminders** (hydration, meals, break, stretch, sleep, work hours, custom).
5. **Blay Sense & Notification Intelligence** (local deterministic rules, DND, Quiet Hours, cooldown, deduplication, priority tiers, history).
6. **Developer Companion** (opt-in Docker Engine monitor, Git workspace branch reader, local dev server port probe; explicit confirmation required before stopping containers; zero auto-deletion).
7. **Side-by-side Expandable Widget** (`380×412` compact card expanding by `+360px` to the right on click) and 3 signature themes (**Mono**, **Soft**, **Terminal**).

## Decision

1. **Zero Frontend Network / Zero Rust Subprocesses Preserved (ADR-0009):**
   - Frontend CSP (`connect-src 'self' ipc: http://ipc.localhost`, `media-src 'none'`) remains unchanged.
   - `crates/blay-weather` executes opt-in HTTPS requests strictly inside Rust (`ureq` + `rustls`) to an allowlisted Open-Meteo endpoint (`api.open-meteo.com`, `geocoding-api.open-meteo.com`) and caches snapshots in SQLite `weather_cache`. Automatic location lookup (`ipwho.is`) refuses to run unless `consent == true`.
   - `crates/blay-prayer` performs 100% offline solar & tabular Hijri astronomy with zero network calls.
   - `crates/blay-dev` communicates directly with the local Docker Engine Unix socket (`/var/run/docker.sock`) or Windows Named Pipe (`\\.\pipe\docker_engine`), reads `.git/HEAD` directly from disk, and probes loopback TCP ports — maintaining **zero** external subprocess spawns (`AC-SEC-06`) and `#![forbid(unsafe_code)]`.
   - Stopping a container validates a strict hex container ID and requires `confirmed: true` from an explicit UI confirmation step. No delete/prune endpoints are exposed.

2. **Schema Migration `0003_companion_modules.sql`:**
   - Keeps all existing SQLite tables and scalar `settings` invariants untouched.
   - Migrates `themes` and `notification_history` CHECK constraints transactionally while preserving all existing user rows.
   - Adds `companion_state`, `weather_cache`, `daily_reminders`, and `developer_workspaces`.

3. **Performance & Rendering Discipline:**
   - Replaced per-pixel React state updates in `BlayMascot3D` with `requestAnimationFrame`-coalesced direct DOM transforms.
   - Paused idle mascot CSS animations whenever the document is hidden or blurred (`data-anim-paused="true"`), and removed full-window `backdrop-filter` recomposition overhead on `.blay-widget`.
   - Local 1s Pomodoro display timer mounts only while a Pomodoro session is actively running.

## Consequences

- Existing features, user settings, history tables, and security tests remain 100% intact.
- Optional modules (`Prayer`, `Developer`) stay disabled and zero-cost until explicitly enabled by the user.
- Every theme (all 12 built-in themes including `Mono`, `Soft`, and `Terminal`) stays centralized in `src/theme/tokens.css` with automated WCAG AA contrast checks (`>= 4.5:1`).
