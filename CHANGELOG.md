# Changelog

All notable changes to `eddacraft-tui` are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). For 0.x releases, a
minor version bump indicates a breaking change.

## [Unreleased]

### Added

- **`theme::DASHED_BORDER`** (experimental): plain corners with light dashed
  edges (`┌╌┐`, `╎`), the brand's mark for a boxed state that could not be
  determined. It is drawn at every colour depth, since the dash is the cue
  that survives without colour.
- **`ContainerVariant::Unknown`**: the unknown status colour on the dashed
  border. `ContainerVariant` is not `#[non_exhaustive]`, so an exhaustive
  `match` on it needs the new arm; this makes the next release a minor bump.
- **json-render `Alert` with `type: "unknown"`** draws the dashed border in
  the unknown status colour.
- **`BadgeStatus::marker()`**: the bracket marker for a status (`[ OK ]`,
  `[ ERR ]`, `[ WARN ]`, `[ i ]`, `[ .. ]`, `[ N/A ]`, `[ BLOCKED ]`,
  `[ ?? ]`), so text outside a badge can carry a status the same way
  (ADR-195). `StatusBadge` draws it.
- **`LayoutResult::overflow` and `pretext::LayoutOverflow`** (unstable):
  pretext layout reports where it stopped when the text needs rows past
  `u16::MAX`, or when exclusions block every row left for it. `LayoutResult`
  is not `#[non_exhaustive]`, so code that builds one with a struct literal
  needs the new field.

### Changed

- **`Modal` and `Toast` with `BadgeStatus::Unknown`** draw the dashed border
  in place of the rounded one.
- **`Toast` leads with the full bracket marker** in place of `✓ ✖ ! i · ?`.
  The message wraps in the columns beside the marker; when the toast has too
  few rows for it, the message is cut with an ellipsis and the marker is never
  cut. `measured_height` counts word-wrapped lines, so it matches what renders.
  A custom `icon()` still replaces the marker.
- **`ParallelProgress` and `LogPanel` lead with bracket markers** in place of
  `◆ ✖ ○ ⚡` and `✖ ◈ ◇ ▪` (ADR-195). A check reads `[ OK ]`, `[ ERR ]`,
  `[ N/A ]` or `[ .. ]`; a running check keeps its spinner beside `[ .. ]`; a
  cached check reads `[ OK ]` and says "cached". A log row reads `[ ERR ]`,
  `[ WARN ]` or `[ i ]` (Debug keeps its disabled style), padded to the widest
  marker so messages stay aligned.

### Fixed

- **`TerminalGuard` leaves the alternate screen only once after a panic.**
  On xterm and VTE, a second leave moved the cursor above the panic message
  so subsequent output could overwrite it. A failed leave is still retried
  on the next restore (GH #8376).
- **A `Spinner` cycles through the frames it draws.** Rendering now pins
  `SpinnerState` to the widget's preset and wraps `frame` into its range, so
  `tick()` advances against the frames on screen. A default state rendered by
  an `.anvil()` spinner used to tick through five positions against four
  glyphs and show `-` twice in a row (GH #6605).

- **`StatusBar` right items sit at the right edge.** The right-hand items are
  now right-aligned in their half, in the order given; they used to start at
  the middle of the bar. When they overflow their half, the leftmost text is
  cut rather than the rightmost (GH #6605).

- **`flow::themed_from_specs` keeps isolated nodes without inventing edges.**
  The flow holds every `NodeSpec` and only the supplied `EdgeSpec`s. Nodes no
  edge touches sit in one row beneath the laid-out graph. Specs with no edges
  used to be chained together with invented edges, a lone node returned a
  self-referential-edge error, and a node missing from every edge was dropped
  when other edges existed. An elision portal is now always in the flow, even
  when no kept node links to the collapsed ones, and eliding a graph whose
  kept nodes share no edge no longer errors (GH #6605).

- **json-render work per frame is bounded by what the terminal can show.**
  `render_spec` visits at most the new, experimental `MAX_RENDER_ELEMENTS`
  (4,096) elements per call. A spec that lists the same children under many
  parents passes `validate` and stays under `MAX_DEPTH`, but it used to
  expand to exponentially many visits. Past the budget the renderer draws one
  `[render budget reached]` marker and stops. `LineChart` and
  `SparklineChart` now read at most the first 1,000 `data` entries, so a long
  non-numeric prefix is no longer scanned in full on every frame. Numbers
  after the first 1,000 entries are dropped, as they are for `BarChart`.
  `Table` stringifies only the columns kept for the area's width (one cell
  per row when there are no headers), at most one row per line of height,
  and only the text of each cell that fits in the area's width. `Table` no
  longer turns columns, rows or text that are never drawn into strings, and
  cuts cell text at whole grapheme clusters. Before sanitising, `render_spec`
  reads each string prop and key only as far as the element's area could
  show (four characters per cell, at least 1,024), so a huge clean string is
  no longer scanned in full every frame (GH #6572).

- **`AltScreenSupport` reports an unset `TERM` on a terminal as `Supported`.**
  Windows consoles and Windows Terminal set no `TERM` and do host an
  alternate screen, so `AltScreenSupport::resolve(true, None)` now returns
  `Supported`; it returned `Unsupported` before. `TERM=dumb`, a `TERM` that
  is set but empty, and a non-TTY stay `Unsupported`. `detect()` reads a
  `TERM` that is not valid Unicode as a set value, where it used to read it
  as unset. The anvil CLI's full-screen decision now calls this probe, so
  the two give one answer (GH #7470).

- **`TextInputState` survives a direct write to `value`.** Replacing the
  public `value` with a shorter, empty or multi-byte string no longer leaves
  a cursor that panics the next `insert`, `backspace`, `delete`,
  `move_left`, `move_right` or render. Each of these first clamps the cursor
  to the end of `value` and snaps it back to a char boundary, and `cursor()`
  reports the repaired offset (GH #6604).

- **Nested terminal guards no longer tear down an outer session.** Live
  `lifecycle::TerminalGuard`s share one session: the first enters raw mode
  and the alternate screen, and only the last to leave or drop restores
  them. `flow::MouseCaptureGuard` (and so `FlowSession`) shares mouse
  capture the same way. A failed `enter` still rolls back and counts no
  guard. A failed `leave` retries the restore best effort and releases the
  guard before returning the original error, so no guard joins a
  half-restored session. A failed mouse-capture enable is rolled back and
  holds nothing, so a later `enable` tries again. After the panic hook or
  `restore_terminal()` restores the terminal under a surviving guard, the
  next `TerminalGuard::enter` enters raw mode and the alternate screen
  again. Previously, dropping or leaving any guard restored the terminal
  while another guard was still live (GH #6557).

- **`ProgressBar` keeps its percentage and label in view.** The percentage is
  reserved first, right-aligned in four columns so the bar does not shift as
  the digits change; the label comes next and the bar fills what is left.
  When there is no room for a bar, the label is cut with an ellipsis and the
  percentage stays whole. Previously the bar took the full width and the
  percentage was clipped on every bar.

- **`Toast` wraps a marker that leaves no room for the message.** A custom
  `icon()` wider than the toast wraps across rows by display column, never
  inside a grapheme cluster (a ZWJ emoji or a base with its variation
  selector), and the message goes below it at the full inner width;
  `measured_height` counts both. Previously the icon was clipped and the
  message dropped.

- **Bottom-placed `ToastStack` stays on the bottom edge when it overflows.**
  It shows the newest toasts that fit whole, counting gaps, and drops older
  ones. Previously it started at the top row, drew the oldest toasts, and
  gave the newest too few rows to draw.

- **json-render `Stack` reports children past the layout cap.** A `Stack`
  with more than 512 children fails `validate` with
  `ValidationError::TooManyChildren`. The renderer still maps at most 512
  children, so a hostile spec cannot force an unbounded layout solve, and
  it draws a note naming how many were left out. Tracks past the terminal
  axis stay paired with an empty rect up to that cap, instead of being fed
  to the solver (which rejects that many `Fill` constraints).

- **pretext keeps words that are too wide out of exclusion zones.** A word
  wider than its row's band is split between display clusters, one piece per
  row, so each piece fits the band it lands on and keeps its style runs.
  Display clusters are extended grapheme clusters: a combining mark stays with
  its base, an emoji modifier with its emoji, and an emoji ZWJ sequence is
  never cut. A style change streamed inside a cluster takes effect at the next
  cluster, so `PositionedWord::style_runs` offsets always fall on cluster
  boundaries and each cluster draws whole in the style of its first character.
  A glyph wider than the band (a two-column glyph in a one-column band) moves
  down to the next row that can hold it. Only a glyph wider than the
  container itself is placed past its band, where the container edge clips
  it. A split word is now several `PositionedWord`s, and
  `LayoutOverflow::first_unplaced_word` names the first word not placed in
  full.
- **Key releases are not actions.** `KeyHandler::map` and
  `KeyHandler::map_text_entry` return `Action::None` for a key release
  before they look at the key. Press and repeat events keep their mapping,
  so a held key still repeats and a release does not fire the binding
  again.

- **Contextual editor load keeps file endings.**
  `EditorState::from_file_with_context` splits lines the same way as
  `from_string`: an empty file is one empty line, and a trailing newline is
  kept. Saving without edits writes the original bytes back.
- **`EditorState` keeps CRLF line endings.** Each line keeps the terminator
  it was loaded with (`\n` or `\r\n`), so `content()` and `save` write a
  CRLF or mixed-ending file back unchanged, and the editor no longer drops
  the `\r`s. A line made by splitting takes the file's first terminator.
  Joining two lines keeps the lower line's terminator. A `\r` not followed by
  `\n` stays in the line text.
- **`EditorState::save` no longer truncates the file before writing.** The
  content goes to a staging file beside the target, which is synced and then
  renamed over it, so a failed save leaves the previous file whole and
  `dirty` set. A symlinked path keeps its link and replaces the link's
  target, the file keeps its permissions, and a read-only file is refused as
  before.
- **json-render props are sanitised before a component renders.**
  `render_spec` strips control and bidi characters from every string in an
  element's props, including nested values and object keys, so a third-party
  component that paints a raw prop cannot emit ESC or OSC sequences. Props
  that are already safe are not copied. Each array and object is capped at
  1,000 entries, and a key that only collides after sanitising does not
  overwrite the entry already stored.
- **`ColourDepth::resolve` lets `TERM=dumb` win over `COLORTERM`.** A
  terminal that exports `COLORTERM=truecolor` globally no longer gets colour
  under `TERM=dumb` or an empty `TERM`. An unset `TERM` with `COLORTERM` still
  resolves to `TrueColor`, as on Windows Terminal.

## [0.6.0] - 2026-10-30

A minor bump: it extends the stable `Theme` and `Role` surface (ADR-195, anvil
DSYS-006).

### Added

- **Brand design system 2.x palette slots** on `Theme`, each with a default
  that falls back to one of the eight required colours, so existing
  implementors keep compiling and rendering as before: `info()`,
  `text_secondary()`, `text_disabled()`, `border_interactive()`, `surface()`,
  `overlay()` and `chart_series(n)`, plus the styles `status_info()`,
  `status_blocked()` and `status_unknown()`.
- **`Role` variants** (`Role` is `#[non_exhaustive]`): `Info`, `Blocked`,
  `Unknown`, `Disabled`, `BorderInteractive`, `Surface`, `Overlay` and `Muted`.
  `Secondary` keeps resolving to muted text; `Muted` is the brand's name for
  the same role.
- **`BadgeStatus::Blocked` and `BadgeStatus::Unknown`** (`BadgeStatus` is
  `#[non_exhaustive]`).
- **`theme::adapt_color` and `theme::adapt_buffer`** (experimental): map
  rendered colour to a `ColourDepth`, using the brand terminal table for
  256- and 16-colour terminals. With no colour, highlighted cells switch to
  reverse video and accent text to bold. This is the first consumer of
  `mode::ColourDepth`.

### Changed

- **Status badges use the bracket grammar** shared with the web surfaces and
  the plain CLI: `[ OK ]`, `[ ERR ]`, `[ WARN ]`, `[ i ]`, `[ .. ]` (running),
  `[ N/A ]` (skipped), `[ BLOCKED ]` and `[ ?? ]`, in place of
  `◆ ✖ ◈ ◇ ● ○`. Statuses now read the same without colour.
- **`EddaCraftTheme` follows brand-and-design 2.x:** edda Growth is
  `#3B9762` (was `#2E8B57`); info and running badges use Fjord `#61A3E6`
  instead of the accent; and the new slots take Ash, Iron, the raised and
  overlay surfaces, and the categorical chart colours.
- **json-render:** `Alert` and `Badge` render unrecognised kinds in the muted
  colour instead of the accent (an explicit `info` alert uses `info()`);
  charts take their colour from `chart_series`; placeholders use `muted()`
  instead of `Color::DarkGray`.

### Fixed

- `pretext` keeps `\n` and `\r\n` as forced row boundaries. A lone `\r` is
  one break as well, and a CR/LF pair split across two `append_styled`
  calls stays a single break. Tabs and other Unicode spaces stay soft.

## [0.5.3] - 2026-09-18

### Added

- **`animation::advance`** (unstable): advance one tween on the shared frame
  clock. The returned activity is folded into `is_animating()`, so custom
  tweens keep the host event loop pumping after `animate-core` 0.5 dropped
  global tick tracking. `ProgressBar` and `ParallelProgress` use it
  internally; the prelude still re-exports only `animate_tick` and
  `is_animating`.

### Changed

- Depend on `animate-core` `=0.7.0` (was `=0.4.1`). The animation shim now
  owns the frame clock so `animate_tick` / `is_animating` stay correct for
  in-crate widgets.
- Default `EddaCraftTheme` text colours now clear the WCAG AA 4.5:1 floor on
  The Void: anvil Ember `#CC5500` → `#D95A00`, Brick Red `#C94A4A` →
  `#CF5E5E`. Highlighted rows (The Void on Ember) rise with the accent.

### Fixed

- `Select` selected-row descriptions no longer paint muted grey on the
  accent (1.18:1). The description keeps the highlight foreground and drops
  weight instead.
- `Toast::measured_height` measures the icon with `unicode-width` instead of
  assuming a 1-cell prefix, so stacked toasts with emoji or CJK icons no
  longer overlap or clip.
- `is_animating()` keeps one extra frame after a tween finishes, so the
  terminal draws the settled value instead of leaving the last interpolated
  frame on screen.

## [0.5.2] - 2026-08-27

### Added

- **`flow` wrapper helpers** (still off by default, experimental, TUIN-015..020):
  spotlight cone (`spotlight` / `Spotlight`), view capture/restore
  (`ViewState`, `rebuild_preserving_view`, `zoom_to_read_after_layout`),
  role-styled `NodeSpec` / `EdgeSpec` with Unicode display-width geometry,
  graph diff with ghost nodes (`themed_from_diff`), `FlowSession` RAII, and
  elision portals (`elide_from_edges`). Layout morph (TUIN-021) is a no-ship
  spike — no public morph API and no new Cargo feature.

### Fixed

- `zoom_to_read_after_layout` consumes rataflow's pending fit-view before
  zooming, so a later same-size frame cannot undo the read zoom.
- `spotlight` honours the caller's `Theme`. Elision ignores unknown
  `always_keep` ids and uses a reserved portal-id namespace.

## [0.5.1] - 2026-08-23

### Added

- **`flow` feature** (off by default, TUIN-014): themed interactive flow-graph
  rendering over `rataflow` `=0.1.0`. Curated helpers for Sugiyama construction
  from edge lists, zoom-to-read, layered container-box boundary views, and a
  mouse-capture RAII guard. The full upstream API remains reachable through
  `flow::raw`. Every public item is graded **experimental**. See
  [ADR-128](https://github.com/eddacraft/anvil-001/blob/main/plans/decisions/128-eddacraft-tui-flow-feature.md).

### Changed

- Depend on `animate-core` `=0.4.1` directly (was `animate` `=0.3.0` with the
  `ratatui` feature). Drops the unused `animate-macros` proc-macro from the
  graph; the public `animation` shim is unchanged.
- README feature table and optional-features list now document the `flow` row.

### Fixed

- `Select` descriptions now share a single column across variable-width labels.
- `StatusBadge` uses the shared `BadgeStatus::severity_style` palette, so Info
  badges match other severity-styled chrome.

## [0.5.0] - 2026-08-01

### Breaking

- The stable `Surface` trait gains the defaulted `text_entry_active` method.
  Existing implementations inherit `false`, but downstream method calls can
  require explicit trait qualification when another in-scope trait exposes the
  same method name. This stable-trait evolution therefore takes the breaking
  0.x release bucket; see
  [ADR-115](https://github.com/eddacraft/anvil-001/blob/main/plans/decisions/115-eddacraft-tui-surface-trait-evolution.md).

### Added

- **Pretext public demos** (collapsed from `joshuaboys/pretext-tui`):
  - `examples/pretext_demos` — streaming, exclusion, and masonry tabs
  - `examples/pretext_agent_dashboard` — agent-style multi-panel showcase
    These ship with the crate subtree so the public `eddacraft/eddacraft-tui`
    mirror carries the interesting demos next to the engine.

### Changed

- Synced the integrated `pretext` layout engine with the final
  [`joshuaboys/pretext-tui`](https://github.com/joshuaboys/pretext-tui)
  snapshot (`pretext-core` @ `da405fbb`, 2026-07-13), then collapsed that
  prototype (repo archived). Includes:
  - `CellRect::contains_row` half-open bounds that remain correct at `u16::MAX`
  - `layout_with_cap` / huge-word width clamping in layout
  - `ExclusionZone::occupied_cols_at_row` no longer takes `container_width`
    (clamping is left to the band/layout stage)
  - leading-whitespace sentinel words from `measure_words`
- Retained the streaming `append_styled` leading-whitespace attach behaviour
  (and regression tests) so cross-chunk `"hello"` + `" world"` keeps a single
  space on the prior word rather than introducing a phantom word.

### Fixed

- Free-text TUI fields can opt into literal printable-key handling through the
  defaulted `Surface::text_entry_active` hook, so `h`/`j`/`k`/`l`/`q` and space
  are inserted instead of being interpreted as navigation or quit commands.
- `TextInput` horizontal scrolling now measures terminal display columns in a
  single O(n) scan, keeping multibyte and wide-character cursors visible in
  narrow fields.

## [0.4.1] - 2026-06-22

### Added

- **`mode` module** (core API, zero new dependencies — stdlib `IsTerminal` +
  `std::env` only): terminal-mode detection probes returning typed enums —
  `TtyKind` (interactive vs not), `AltScreenSupport` (a `$TERM` heuristic), and
  `ColourDepth` (`None`/`Ansi16`/`Ansi256`/`TrueColor`, `Ord`, `#[non_exhaustive]`).
  Each splits a pure `resolve` core (unit-testable) from thin live-environment
  `detect`/`of` wrappers; all three are re-exported from the prelude. Graded
  `unstable`/`experimental` (see Changed).

### Changed

- Public API items now declare a `# Stability` grade (`stable` / `unstable` /
  `experimental`) in their rustdoc (D-TUIN-005, TUIN-006). The downstream
  extension surface — the `Theme` override hook and the `Surface` trait — is
  **stable**; the `test_utils` snapshot harness and the unproven `mode`
  colour/alt-screen probes are **experimental**, and the rest default to
  **unstable** until graded. This is a soft documentation commitment — no
  version bump. A warn-only CI check
  (`scripts/check-stability-markers.mjs`, baselined) flags new public items that
  lack a grade.

## [0.4.0] - 2026-06-11

### Added

- **`lifecycle` feature** (off by default): terminal session lifecycle helpers.
  `TerminalGuard::enter` enables raw mode and the alternate screen and restores
  both on `Drop` — including during unwinding panics via an installed panic hook
  — with `TerminalGuard::leave` for callers that want restoration errors
  surfaced, and `restore_terminal` for manual best-effort cleanup. Both are
  re-exported through the prelude.
- **`runner` feature** (off by default, implies `lifecycle`): a small fallback
  CLI shell for consumers without their own argument parser. Parses the global
  envelope only (`--help`/`-h`, `--version`/`-V`, `--theme`, `--no-tui`,
  `--config`) plus first-level command selection via the zero-dependency
  `lexopt`, handing command-specific arguments to the consumer's
  `TerminalCli::parse_command` verbatim. `launch_cli` drives the fallback path;
  `launch_with` / `launch_with_args` support bring-your-own-parser consumers
  (clap, argh, hand-rolled) that still want the runner's lifecycle/theme
  integration. Ships with `examples/runner_shell.rs`.

### Changed

- README feature table now documents the `lifecycle`, `runner`, and
  `json-render` rows, and the runner module rustdoc covers the
  bring-your-own-parser escape hatch.

> **Note:** these features were briefly visible in repository docs and the
> public mirror under the `0.3.0` version number, but were never part of the
> published `0.3.0` crate on crates.io. `0.4.0` is their first release.

## [0.3.0] - 2026-06-08

### Breaking

- **`json-render` feature API contract expanded from parse/validation to
  rendering.** Consumers that enabled the experimental `json-render` feature in
  0.2.4 should treat the module as a new rendering engine surface: it now
  exports data binding, sanitisation, responsive helpers, component renderers, a
  base registry, and `render_spec`. Code that wrapped or re-exported the
  previous parser-only module should review its public API and feature
  documentation.

### Added

- **JSON render component catalogue and renderer.** The `json-render` feature
  now includes terminal renderers for dashboard-style components including
  alerts, badges, cards, grids, headings, metrics, progress, separators, stacks,
  status badges, tables, text, and line/bar/sparkline charts.
- **Binding and catalogue sync support.** JSON render specs can bind component
  props to external data and validate canonical component names against the
  shared catalogue fixtures.
- **Responsive layout and sanitisation helpers.** The renderer now normalises
  unsafe text and adapts dashboard output to terminal constraints.

### Changed

- Expanded the `json-render` README and fixture coverage so downstream dashboard
  consumers can validate rendered terminal output against the current component
  catalogue.

## [0.2.4] - 2026-06-01

### Added

- **`json-render` feature** (off by default): a `json_render` module that parses
  the `@json-render/core` flat element spec format into typed `RenderSpec` /
  `Element` / `PropValue` structures and validates a spec against a component
  `Catalog` (unknown component types, dangling/cyclic `children` references,
  missing root). `serde`/`serde_json` are optional and only enter the dependency
  graph when the feature is enabled, so the core widget library stays
  serde-free. This is the parser foundation for rendering json-render dashboard
  specs in a terminal (TUIDASH).

### Fixed

- **`TreeNode` now drops iteratively** so dropping a deeply-nested tree cannot
  overflow the stack on teardown. The compiler-derived recursive drop blew the
  stack on a long chain — fatal on Windows' 1 MiB default thread stack (it
  survived Linux's 8 MiB), crashing deep-tree teardown with
  `STATUS_STACK_OVERFLOW`. The render walker was already iterative; teardown is
  now bounded to a single stack frame too.

## [0.2.3] - 2026-05-27

First release published from the canonical source in the Anvil monorepo
(`crates/eddacraft-tui/`). `eddacraft/eddacraft-tui` is now a read-only mirror
of that source; releases publish from the monorepo. **No public API changes** —
the relocation is byte-equivalent at the API surface. External consumers keep
depending on the crates.io release (`eddacraft-tui = "0.2"`); see the mirror
banner for the consumption contract.

### Internal

- **Canonical source relocated** into the Anvil monorepo. The public repository
  becomes a read-only, automation-mirrored copy; contributions and releases flow
  through the monorepo.
- **Mechanical clippy cleanups** to satisfy the stricter workspace `-D warnings`
  gate: `map_or` for `map_unwrap_or`, backticked identifiers in doc comments,
  `let ... else`, inlined format args, and a test-only `repeat_words` helper in
  place of a `format`-collect. No behaviour or public API change; the crate's
  `[lints]` block still treats `clippy::pedantic` as `warn` for downstream
  consumers building from crates.io.

## [0.2.2] - 2026-05-08

Hotfix for a release-build compile error introduced in 0.2.0.

### Fixed

- **`Tree::new` no longer fails to compile in release builds.** The helper
  `widgets::tree::ids_are_unique` was guarded by `#[cfg(debug_assertions)]` but
  called inside `debug_assert!` from `Tree::new`. `debug_assert!` only skips
  _evaluation_ in release builds — name resolution still runs — so any consumer
  building this crate with `debug_assertions = false` (`--release`,
  `--release-napi`, etc.) hit
  `error[E0425]: cannot find function ids_are_unique in this scope`. The
  cfg-gate has been removed; the helper now exists in every profile (it's still
  only called by `debug_assert!`, so it's a no-op at runtime in release builds).

### Internal

- **CI now runs `cargo check --release` per feature row.** Catches the exact
  regression class above: code that compiles cleanly in dev but breaks in
  release because of `debug_assertions`-gated definitions used inside
  `debug_assert!`.

Thanks for the report on issue #29.

## [0.2.1] - 2026-05-08

Brand-alignment patch release. No public Rust API changes; only visual output
and brand-text casing.

### Changed

- **Brand glyphs.** `ShellBranding::Anvil` now renders `[‡]` instead of the
  crossed-hammers `[⚒]`, matching the actual anvil logo (an I-beam silhouette in
  the eddacraft brackets). The spinner anvil preset's frames are now
  `["-", "=", "I", "‡"]` — a four-step build-up that resolves to the brand mark
  — replacing the previous hammer/tools sequence.
- **Brand text casing.** `eddacraft` and `anvil` are spelled lowercase
  throughout user-facing copy: `Cargo.toml` description and repository URL,
  `LICENSE` attribution, `README` brand links, theme doc comments, shell test
  header strings, and the regenerated `shell_chrome` snapshot. Rust identifiers
  (`EddaCraftTheme`, `ShellBranding::EddaCraft`, `SpinnerPreset::EddaCraft`)
  retain their PascalCase form for now — a follow-up rename to `Eddacraft` is
  tracked for a future breaking release.

### Note for downstream consumers

If you snapshot-test the rendered shell chrome under `ShellBranding::Anvil`, or
assert the spinner uses the previous hammer glyphs (`⚒`, `🔨`, `🛠`), your
snapshots/assertions will need updating. No source-code changes are needed; the
public Rust API is unchanged.

## [0.2.0] - 2026-05-07

A widget-suite expansion plus supply-chain and release hygiene. This release
contains breaking changes — see **Breaking** below.

### Added

#### Widgets

- `Modal` — bordered overlay dialog with severity styling shared with `Toast`.
- `Toast` and `ToastStack` — transient notifications with placement anchors and
  unicode-width-aware height calculation.
- `OverlayStack` and `Layer` — layered overlay primitive (modal/toast/popover
  foundation) with shared scrim, configurable `Placement` (Fill, Center,
  CenterPercent), and both frame-based (`render_to_frame`) and buffer-only
  (`Widget::render`) entrypoints.
- `DataTable` and `DataTableState` — selectable, scrollable table with
  `SortIndicator` and `SortDirection`.
- `Tree`, `TreeNode`, and `TreeState` — collapsible tree view with iterative
  visible-node walker and persistence helpers (`from_expanded`, `expanded_ids`).
- `HelpBar` — auto-rendering help bar driven by `KeyHandler` bindings.
- `BigBanner` — feature-gated (`big-text`) ASCII-art title widget backed by
  `tui-big-text`.
- `ImagePane` — feature-gated (`image`) inline image rendering backed by
  `ratatui-image`.
- `PretextWidget` and `PretextState` — text widget on top of the new two-phase
  `pretext` layout engine.
- Wrapper widgets `Hideable`, `Disableable`, and `Padded` for composing any
  widget without re-implementing visibility/dim/inset behaviour.

#### Modules

- `pretext` — two-phase prepare/layout text engine (measure once, lay out
  cheaply). Public types: `PreparedText`, `LayoutResult`, `PositionedWord`,
  `ExclusionZone`.
- `animation` — thin shim over the internal animation runtime so the prelude
  surface stays stable when the underlying engine changes. Public functions:
  `animate_tick`, `is_animating`.

#### Theme

- `Role` palette enum re-exported from the prelude — semantic colour roles
  (Primary, Accent, Surface, etc.) for theme implementors.

#### Spinner

- `SpinnerPreset` enum (`EddaCraft`, `Anvil`) plus `FrameSet` type and
  `eddacraft()` / `anvil()` builders. New `Spinner::with_preset`,
  `Spinner::preset`, `Spinner::eddacraft`, `Spinner::anvil`, and
  `SpinnerState::tick_with`.

#### Shell

- `ShellBranding` enum (`EddaCraft`, `Anvil`, `None`) with `mark()` and
  `footer_wordmark()` helpers.

#### Keyboard

- `Binding` struct re-exported from the prelude — declarative key→action binding
  consumed by `HelpBar`.

#### Status

- `BadgeStatus::severity_style(&theme) -> Style` — shared severity → style
  resolver, used by `Modal` and `Toast`.

#### Cargo

- Optional `image` feature → enables `ImagePane`. Pulls a substantial transitive
  graph (`ratatui-image`, `image`, `rayon`, the `windows` family, `icy_sixel`);
  only enable when needed.
- Optional `big-text` feature → enables `BigBanner`. Pulls `tui-big-text`.
- `test-utils` feature flag → public `test_utils` snapshot helpers.
- `package.metadata.docs.rs` configuration so docs.rs builds with all features
  and renders `doc(cfg(...))` badges for feature-gated items.
- `rust-version = "1.88"` declared; CI verifies via the `MSRV (1.88.0)` job.

#### Tooling

- `deny.toml` — cargo-deny configuration (advisory db, license allowlist, yanked
  = "deny", wildcard ban).
- `.oxfmtrc.json` — oxfmt configuration applied to markdown and YAML.
- `LICENSE` (Apache-2.0), `CONTRIBUTING.md`, `SECURITY.md` (with vulnerability
  reporting policy and dependency trust tiers).
- `docs/animations.md` — animation system guide.
- `docs/council-review-issues.md` — record of council review findings for the
  v0.2.0 cycle.

### Changed

#### Breaking

- **`render_shell` signature changed.** Two new positional parameters:
  `branding: ShellBranding` (after `area`) and `version: &str` (last). Every
  call site must be updated. The footer now renders the branded wordmark and
  version.
- **`#[non_exhaustive]` added to existing public enums.** Downstream code that
  exhaustively matches on these enums must add a wildcard arm:
  - `keyboard::Action`
  - `widgets::status_badge::BadgeStatus`
  - `widgets::spinner::SpinnerPreset` (introduced in this release; documented
    here so downstreams know to expect the same hygiene going forward)
- **`#[non_exhaustive]` added to
  `widgets::parallel_progress::ParallelProgressState`.** Struct-literal
  construction (`ParallelProgressState { … }`) is no longer permitted from
  outside this crate; use `ParallelProgressState::default()` or the new
  builders.
- **`#[non_exhaustive]` added to `widgets::progress_bar::ProgressBarState`.**
  Construct via `ProgressBarState::default()` and mutate the public `current` /
  `total` fields; the smoothed `display_fraction` is read via the new
  `display_fraction()` accessor (the underlying field is now crate-private to
  avoid leaking the internal `AnimatedF64` alias).
- **`#[non_exhaustive]` added to `widgets::spinner::SpinnerState`.** A new
  private `preset` field tracks the preset configured via
  [`SpinnerState::with_preset`] so subsequent `tick()` calls advance against the
  right frame count. Use `SpinnerState::default()` or `with_preset(p)`; direct
  struct-literal construction (`SpinnerState { frame: 0 }`) is no longer
  permitted from outside this crate.

#### Non-breaking

- `widgets::overlay::OverlayStack` exposes a `Widget` trait impl in addition to
  the inherent `render_to_frame` method, so it composes with `Hideable`,
  `Padded`, and ratatui layout helpers.
- Toast height calculation switched to `unicode-width` for correct sizing of
  multi-cell graphemes; bottom-anchor overflow fixed.
- Tree visible-node walker is now iterative (was recursive), avoiding stack
  pressure on deep trees.
- `TreeState` field visibility tightened to crate-private; access via the public
  methods (`cursor()`, `expanded_ids()`, `from_expanded()`, etc.).
- `DataTable` state encapsulated behind constructors and accessors.
- `widgets::wrappers::Disableable` now delegates dimming to the shared
  `dim_buffer` helper for consistent behaviour with `OverlayStack` scrim.
- `parallel_progress` gained an animated overall-progress fraction and
  spinner-frame indication for running checks.
- `progress_bar` integrates the new `animation` shim for smooth fraction
  transitions.
- README and module docs updated to advertise the new widgets and optional
  features. Crate doc rendering uses the `eddacraft` lowercase brand
  consistently.

### Fixed

- **`SpinnerState::with_preset` now stores the preset.** Previously the argument
  was discarded, so `tick()` always wrapped against the default preset's frame
  count — non-default presets like `Anvil` produced wrong frame indices when
  ticked via `tick()` (the workaround was `tick_with`). `tick()` now uses the
  stored preset.
- README usage and feature snippets pin the correct version (`0.2`).
  Acknowledgements now credit `vyfor/animate` for the animation runtime; the
  `rattles` reference (no longer a dependency) was removed.
- `CONTRIBUTING.md` local-check checklist matches CI
  (`cargo publish --dry-run --all-features`); required-status-checks list
  updated to reflect the matrix-style CI.
- `pretext`: preserve leading whitespace as indent (#16 follow-up).
- Spinner: addressed council review feedback on bracket-syntax frames and preset
  interval semantics.
- Shell: brand alignment fixes; address review feedback on rendering order.
- Wrapper dimming: use shared `dim_buffer` so disabled widgets render
  identically to scrimmed overlays.
- CI: workflow-level `permissions: contents: read` block added to satisfy CodeQL
  "Workflow does not contain permissions" advisories on `check`, `msrv`, and
  `audit` jobs.
- CI: MSRV aligned with the actual dependency tree (1.85 → 1.88) and
  `--all-features` dropped from the MSRV job (feature-gated deps need a newer
  toolchain; covered by the `Check (all-features)` row on stable).
- Various clippy warnings: `too_many_arguments`, `len_without_is_empty`, import
  ordering.

### Removed

- `rattles` dependency removed from spinner; replaced by static `FrameSet`
  tables. No public API removal — the existing `Spinner::new` /
  `SpinnerState::tick` surface is preserved.

### Internal

- CI now runs a 3-row feature matrix (`default`, `all-features`,
  `no-default-features`) plus dedicated `MSRV (1.88.0)` and
  `Supply chain (audit + deny)` jobs. `cargo publish --dry-run --all-features`
  runs on the all-features row to validate the release tarball every PR.
- Release workflow uses `cargo pkgid` for robust version extraction.

### Acknowledgements

- `vyfor/animate` powers the new animation runtime — credited in README.
- `pretext-tui` provides the layout engine integrated as the `pretext` module.

[Unreleased]: https://github.com/eddacraft/eddacraft-tui/compare/eddacraft-tui-v0.6.0...HEAD
[0.6.0]: https://github.com/eddacraft/eddacraft-tui/compare/eddacraft-tui-v0.5.3...eddacraft-tui-v0.6.0
[0.5.3]: https://github.com/eddacraft/eddacraft-tui/compare/eddacraft-tui-v0.5.2...eddacraft-tui-v0.5.3
[0.5.2]: https://github.com/eddacraft/eddacraft-tui/compare/eddacraft-tui-v0.5.1...eddacraft-tui-v0.5.2
[0.5.1]: https://github.com/eddacraft/eddacraft-tui/compare/eddacraft-tui-v0.5.0...eddacraft-tui-v0.5.1
[0.5.0]: https://github.com/eddacraft/eddacraft-tui/compare/eddacraft-tui-v0.4.1...eddacraft-tui-v0.5.0
[0.4.1]: https://github.com/eddacraft/eddacraft-tui/compare/eddacraft-tui-v0.4.0...eddacraft-tui-v0.4.1
[0.4.0]: https://github.com/eddacraft/eddacraft-tui/compare/eddacraft-tui-v0.3.0...eddacraft-tui-v0.4.0
[0.3.0]: https://github.com/eddacraft/eddacraft-tui/compare/eddacraft-tui-v0.2.4...eddacraft-tui-v0.3.0
[0.2.1]: https://github.com/eddacraft/eddacraft-tui/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/eddacraft/eddacraft-tui/compare/v0.1.0...v0.2.0
