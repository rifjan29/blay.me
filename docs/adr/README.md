# Architecture Decision Records — blay.me

Semua ADR berstatus **Proposed** sampai paket perencanaan disetujui. Setelah disetujui, status berubah menjadi **Accepted** dan keputusan hanya diubah lewat ADR baru (superseding), bukan diedit diam-diam.

Format: Context → Decision → Consequences → Alternatives → Status.

| ADR | Judul | Status |
|---|---|---|
| [ADR-0001](ADR-0001-tauri2-rust-react-stack.md) | Tauri 2 + Rust backend + React/TypeScript frontend | Proposed |
| [ADR-0002](ADR-0002-sqlite-rusqlite-storage.md) | SQLite via `rusqlite` bundled, single-writer actor, migrations SQL | Proposed |
| [ADR-0003](ADR-0003-modular-workspace-ports-adapters.md) | Cargo workspace modular & ports/adapters | Proposed |
| [ADR-0004](ADR-0004-system-provider-abstraction.md) | `SystemProvider` abstraction & capability honesty | Proposed |
| [ADR-0005](ADR-0005-polling-scheduler-aggregation.md) | Adaptive polling scheduler, ring buffer, tiered aggregation | Proposed |
| [ADR-0006](ADR-0006-window-model-widget.md) | Multi-window model, widget behaviour, Wayland fallback | Proposed |
| [ADR-0007](ADR-0007-theme-token-system.md) | Two-axis CSS token theme system | Proposed |
| [ADR-0008](ADR-0008-wellbeing-idle-state-machine.md) | Wellbeing state machine & native idle detection | Proposed |
| [ADR-0009](ADR-0009-security-ipc-capabilities.md) | Security, IPC validation, Tauri capabilities & CSP | Proposed |
| [ADR-0010](ADR-0010-relax-procedural-media.md) | Relax Mode: procedural scenes & Web Audio | Proposed |
| [ADR-0011](ADR-0011-recommendations-health-score.md) | Rule-based recommendations & transparent health score | Proposed |
| [ADR-0012](ADR-0012-testing-ci-release-gates.md) | Testing strategy, CI matrix, release gates | Proposed |
| [ADR-0013](ADR-0013-companion-v2-opt-in-modules.md) | Companion v2 opt-in modules, Blay Sense & side-by-side drawer | Accepted |
