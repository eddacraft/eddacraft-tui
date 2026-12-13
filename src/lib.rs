//! # eddacraft-tui
//!
//! Shared Ratatui component library for the `eddacraft` product family.
//!
//! Provides a consistent set of terminal UI building blocks — themed widgets,
//! keyboard handling, shell chrome, and a surface abstraction — so that every
//! `eddacraft` TUI application shares the same look and feel.
//!
//! ## Quick start
//!
//! ```rust,no_run
//! use eddacraft_tui::prelude::*;
//!
//! let theme = EddaCraftTheme;
//! // Use any widget with the theme:
//! // let spinner = Spinner::new(&theme).eddacraft().label("Loading...");
//! // render_shell(frame, area, ShellBranding::Anvil, "anvil", "Watch", "[q] quit", &theme, env!("CARGO_PKG_VERSION"));
//! ```
//!
//! ## Modules
//!
//! | Module | Purpose |
//! |--------|---------|
//! | [`widgets`] | A growing suite of reusable Ratatui widgets (select, text input, progress, data table, tree, modal, toast, overlay, etc.) |
//! | [`animation`] | Lightweight shims over the internal animation runtime |
//! | [`pretext`] | Two-phase prepare/layout text engine — measure once, lay out cheaply |
//! | [`theme`] | `Theme` trait + `EddaCraftTheme` implementation |
//! | [`keyboard`] | `KeyHandler` mapping crossterm events to semantic `Action`s |
//! | `lifecycle` (feature `lifecycle`) | Terminal raw-mode / alternate-screen guard and panic restore |
//! | `runner` (feature `runner`) | Small fallback CLI shell for consumers without their own parser |
//! | [`surface`] | `Surface` trait for multi-screen TUI applications |
//! | [`shell`] | Branded header/footer chrome renderer |
//! | [`compat`] | Terminal detection and minimum-size validation |
//! | [`mode`] | TTY / alt-screen / colour-depth probes returning typed enums (zero new deps) |
//! | [`osc7501`] | Pure safe-Rust OSC 7501 (`Program Status`) encoder and capability-reply scanner (zero new deps) |
//! | `json_render` (feature `json-render`) | Parser, catalogue validation, and the component registry/trait for the `@json-render/core` flat element spec format |
//! | `flow` (feature `flow`) | Themed interactive flow graphs (rataflow): Sugiyama, containers, spotlight, view-preserve, role specs, graph diff, session RAII, elision |
//! | `test_utils` (feature `test-utils`) | Snapshot testing helpers for style-aware buffer serialisation |
//!
//! ## Stability
//!
//! Public items declare an API-stability grade in a `# Stability` rustdoc
//! section (D-TUIN-005). The grade is set on the type / trait / free function;
//! its inherent methods inherit it.
//!
//! - **stable** — committed surface. A breaking change requires a breaking
//!   version bump (a minor bump while the crate is 0.x, per its `SemVer` policy)
//!   *and* an ADR. The downstream extension surface — the [`theme::Theme`]
//!   override hook and the [`surface::Surface`] trait — is stable.
//! - **unstable** — the default for newly added items; may change before being
//!   graded stable.
//! - **experimental** — depend on it at your own risk (e.g. the `test_utils`
//!   snapshot harness and the unproven [`mode`] colour/alt-screen probes).
//!
//! Enforcement is warn-only and baselined: `scripts/check-stability-markers.mjs`
//! warns on *new* public items lacking a `# Stability` section (the existing
//! unmarked surface is recorded in `stability-baseline.txt` and burned down over
//! time). The breaking-change checklist in the release runbook keys off these
//! grades.

#![cfg_attr(docsrs, feature(doc_cfg))]

pub mod animation;
pub mod compat;
#[cfg(feature = "flow")]
#[cfg_attr(docsrs, doc(cfg(feature = "flow")))]
pub mod flow;
#[cfg(feature = "json-render")]
#[cfg_attr(docsrs, doc(cfg(feature = "json-render")))]
pub mod json_render;
pub mod keyboard;
#[cfg(feature = "lifecycle")]
#[cfg_attr(docsrs, doc(cfg(feature = "lifecycle")))]
pub mod lifecycle;
pub mod mode;
pub mod osc7501;
pub mod pretext;
#[cfg(feature = "runner")]
#[cfg_attr(docsrs, doc(cfg(feature = "runner")))]
pub mod runner;
#[cfg(any(feature = "lifecycle", feature = "flow"))]
mod shared_mode;
pub mod shell;
pub mod surface;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_utils;
pub mod theme;
pub mod widgets;

pub mod prelude {
    // Animation shim is owned by this crate so the underlying engine can be
    // swapped without breaking the prelude API.
    pub use crate::animation::{animate_tick, is_animating};
    pub use crate::compat::{TerminalInfo, detect_terminal, validate_minimum_size};
    pub use crate::keyboard::{Action, Binding, KeyHandler};
    #[cfg(feature = "lifecycle")]
    #[cfg_attr(docsrs, doc(cfg(feature = "lifecycle")))]
    pub use crate::lifecycle::{TerminalGuard, restore_terminal};
    pub use crate::mode::{AltScreenSupport, ColourDepth, TtyKind};
    pub use crate::pretext::{
        ExclusionZone, LayoutOverflow, LayoutResult, PositionedWord, PreparedText,
    };
    pub use crate::shell::{ShellBranding, render_shell};
    pub use crate::surface::Surface;
    pub use crate::theme::{EddaCraftTheme, Role, Theme, adapt_buffer, adapt_color};
    pub use crate::widgets::confirm::{Confirm, ConfirmState};
    pub use crate::widgets::container::{Container, ContainerVariant};
    pub use crate::widgets::data_table::{DataTable, DataTableState, SortDirection, SortIndicator};
    pub use crate::widgets::divider::{Divider, DividerVariant};
    pub use crate::widgets::editor::{Editor, EditorState};
    pub use crate::widgets::header::Header;
    pub use crate::widgets::help_bar::HelpBar;
    pub use crate::widgets::log_panel::{LogEntry, LogFilter, LogLevel, LogPanel, LogPanelState};
    pub use crate::widgets::modal::Modal;
    pub use crate::widgets::overlay::{Layer, OverlayStack, Placement};
    pub use crate::widgets::parallel_progress::{
        CheckProgress, CheckStatus, ParallelProgress, ParallelProgressState,
    };
    pub use crate::widgets::pretext::{PretextState, PretextWidget};
    pub use crate::widgets::progress_bar::{ProgressBar, ProgressBarState};
    pub use crate::widgets::select::{Select, SelectItem, SelectState};
    pub use crate::widgets::spinner::{Spinner, SpinnerPreset, SpinnerState, anvil, eddacraft};
    pub use crate::widgets::status_badge::{BadgeStatus, StatusBadge};
    pub use crate::widgets::status_bar::StatusBar;
    pub use crate::widgets::text_input::{TextInput, TextInputState};
    pub use crate::widgets::toast::{Toast, ToastPlacement, ToastStack};
    pub use crate::widgets::tree::{Tree, TreeNode, TreeState};
    pub use crate::widgets::wrappers::{Disableable, Hideable, Padded};

    #[cfg(feature = "big-text")]
    #[cfg_attr(docsrs, doc(cfg(feature = "big-text")))]
    pub use crate::widgets::big_banner::BigBanner;
    #[cfg(feature = "image")]
    #[cfg_attr(docsrs, doc(cfg(feature = "image")))]
    pub use crate::widgets::image_pane::ImagePane;
}
