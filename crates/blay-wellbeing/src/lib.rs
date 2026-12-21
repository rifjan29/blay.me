//! Digital wellbeing engine: screen-time state machine, break scheduling,
//! focus accounting helpers, and a timestamp-based Relax timer (ADR-0008,
//! ADR-0010).
//!
//! The engine is pure: callers supply monotonic milliseconds and wall-clock
//! seconds on each tick and receive explicit effects (segment flushes,
//! reminder signals, gap notices). No OS, SQLite, or Tauri types appear here.

#![forbid(unsafe_code)]

pub mod break_scheduler;
pub mod engine;
pub mod relax_timer;
pub mod state_machine;

pub use break_scheduler::{BreakScheduleSnapshot, BreakScheduler, BreakSignal};
pub use engine::{
    EngineSignal, SegmentUpdate, StepInput, StepOutcome, WellbeingEngine, DEFAULT_TICK_MS,
    GAP_MARGIN_MS, PARTIAL_FLUSH_MS,
};
pub use relax_timer::RelaxTimer;
pub use state_machine::{evaluate, Observation};
