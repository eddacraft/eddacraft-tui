//! Pure safe-Rust encoder and capability-reply scanner for OSC 7501
//! (`Program Status`).
//!
//! Zero external dependencies and Rust 1.88 MSRV compatible: all wire framing,
//! token validation, control/BiDi text sanitization, RFC 4648 base64 encoding,
//! and incremental `7501;?` reply parsing live in this module. Terminal I/O,
//! `termios` state, and signal hooks stay with the caller.

use std::fmt;

/// Maximum inbound bytes accepted while scanning one `7501;?` capability reply.
///
/// # Stability
///
/// **unstable** (D-TUIN-005). Newly added for `SHIPUX-010`; may evolve before
/// being graded stable.
pub const MAX_REPLY_BYTES: usize = 1024;

/// Maximum UTF-8 byte length of sanitized `title` or `msg` text before RFC 4648
/// base64 encoding.
///
/// # Stability
///
/// **unstable** (D-TUIN-005). Newly added for `SHIPUX-010`; may evolve before
/// being graded stable.
pub const MAX_TEXT_BYTES: usize = 128;

/// Maximum ASCII byte length of an [`Osc7501Token`] (`app` or `id`).
///
/// # Stability
///
/// **unstable** (D-TUIN-005). Newly added for `SHIPUX-010`; may evolve before
/// being graded stable.
pub const MAX_TOKEN_BYTES: usize = 64;

/// Strict upper bound on an encoded [`Osc7501Frame`] (`< 512` wire bytes).
///
/// # Stability
///
/// **unstable** (D-TUIN-005). Newly added for `SHIPUX-010`; may evolve before
/// being graded stable.
pub const MAX_FRAME_BYTES: usize = 511;

const REPLY_PREFIX: &[u8] = b"\x1b]7501;?";

/// Validation error returned when an [`Osc7501Token`] violates `[A-Za-z0-9._/-]`
/// or `1..=64` ASCII bytes.
///
/// # Stability
///
/// **unstable** (D-TUIN-005). Newly added for `SHIPUX-010`; may evolve before
/// being graded stable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Osc7501TokenError {
    reason: &'static str,
}

impl fmt::Display for Osc7501TokenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.reason)
    }
}

impl std::error::Error for Osc7501TokenError {}

/// Validated ASCII token (`1..=64` bytes in `[A-Za-z0-9._/-]`) for OSC 7501
/// `app=` and `id=` parameters.
///
/// # Stability
///
/// **unstable** (D-TUIN-005). Newly added for `SHIPUX-010`; may evolve before
/// being graded stable.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Osc7501Token(String);

impl Osc7501Token {
    /// Validate `value` as an OSC 7501 token (`1..=64` ASCII `[A-Za-z0-9._/-]`).
    pub fn new(value: &str) -> Result<Self, Osc7501TokenError> {
        if value.is_empty() {
            return Err(Osc7501TokenError {
                reason: "OSC 7501 token must not be empty",
            });
        }
        if value.len() > MAX_TOKEN_BYTES {
            return Err(Osc7501TokenError {
                reason: "OSC 7501 token exceeds 64 ASCII bytes",
            });
        }
        if !value.bytes().all(is_token_byte) {
            return Err(Osc7501TokenError {
                reason: "OSC 7501 token permits only ASCII [A-Za-z0-9._/-]",
            });
        }
        Ok(Self(value.to_owned()))
    }

    /// Borrow the validated ASCII token string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

const fn is_token_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'/' | b'-')
}

/// Optional `kind=` sub-classification for [`Osc7501State::Blocked`].
///
/// # Stability
///
/// **unstable** (D-TUIN-005). Newly added for `SHIPUX-010`; may evolve before
/// being graded stable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Osc7501BlockKind {
    /// Waiting for an explicit permission decision.
    Permission,
    /// Waiting for an interactive operator answer.
    Question,
    /// Waiting for authentication.
    Auth,
}

impl Osc7501BlockKind {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Permission => "permission",
            Self::Question => "question",
            Self::Auth => "auth",
        }
    }
}

/// Program lifecycle state carried by an OSC 7501 frame.
///
/// # Stability
///
/// **unstable** (D-TUIN-005). Newly added for `SHIPUX-010`; may evolve before
/// being graded stable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Osc7501State {
    /// Idle session awaiting input.
    Idle,
    /// Active work, optionally with known `0..=100` integer percentage.
    Working {
        /// Known integer percentage (`0..=100`), or `None` when total is unknown.
        progress: Option<u8>,
    },
    /// Blocked on operator input, optionally with block kind and progress.
    Blocked {
        /// Optional reason the program is blocked.
        kind: Option<Osc7501BlockKind>,
        /// Known integer percentage (`0..=100`), or `None` when total is unknown.
        progress: Option<u8>,
    },
    /// Completed cleanly, optionally with `0..=100` percentage.
    Done {
        /// Known integer percentage (`0..=100`), or `None` when total is unknown.
        progress: Option<u8>,
    },
    /// Ended incomplete, partial, cancelled, or failed.
    Error,
    /// Explicitly clear any active status entry for `(app, id)`.
    Clear,
}

/// Terminal capabilities advertised in response to `\x1b]7501;?\x1b\\`.
///
/// # Stability
///
/// **unstable** (D-TUIN-005). Newly added for `SHIPUX-010`; may evolve before
/// being graded stable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(clippy::struct_excessive_bools, reason = "protocol capability bits")]
pub struct Osc7501Capabilities {
    /// Terminal advertises `idle` in `states=`.
    pub idle: bool,
    /// Terminal advertises `working` in `states=`.
    pub working: bool,
    /// Terminal advertises `blocked` in `states=`.
    pub blocked: bool,
    /// Terminal advertises `done` in `states=`.
    pub done: bool,
    /// Terminal advertises `error` in `states=`.
    pub error: bool,
    /// Terminal advertises `permission` in `kinds=`.
    pub permission: bool,
    /// Terminal advertises `question` in `kinds=`.
    pub question: bool,
    /// Terminal advertises `auth` in `kinds=`.
    pub auth: bool,
}

impl Osc7501Capabilities {
    /// Capability set assumed when an operator explicitly opts into passive
    /// emission without an active `7501;?` reply (`working`, `done`, `error`).
    pub const fn passive_default() -> Self {
        Self {
            idle: false,
            working: true,
            blocked: false,
            done: true,
            error: true,
            permission: false,
            question: false,
            auth: false,
        }
    }

    const fn supports_kind(self, kind: Osc7501BlockKind) -> bool {
        match kind {
            Osc7501BlockKind::Permission => self.permission,
            Osc7501BlockKind::Question => self.question,
            Osc7501BlockKind::Auth => self.auth,
        }
    }
}

/// Outcome of feeding inbound bytes into [`Osc7501ReplyScanner`].
///
/// # Stability
///
/// **unstable** (D-TUIN-005). Newly added for `SHIPUX-010`; may evolve before
/// being graded stable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Osc7501ReplyPoll {
    /// Prefix matches so far; more bytes are needed before the terminator.
    NeedMore,
    /// Complete, valid `7501;?:states=...` reply advertising `working`.
    Matched(Osc7501Capabilities),
    /// Malformed reply, forbidden control/8-bit byte, >1024-byte stream, or
    /// missing `working` state.
    Invalid,
}

/// Incremental bounded parser for `\x1b]7501;?:states=...(\x1b\\|\x07)` replies.
///
/// # Stability
///
/// **unstable** (D-TUIN-005). Newly added for `SHIPUX-010`; may evolve before
/// being graded stable.
#[derive(Debug, Clone, Default)]
pub struct Osc7501ReplyScanner {
    total_bytes: usize,
    prefix_matched: usize,
    body: Vec<u8>,
    pending_esc: bool,
    finished: Option<Osc7501ReplyPoll>,
}

impl Osc7501ReplyScanner {
    /// Create a fresh capability-reply scanner.
    pub const fn new() -> Self {
        Self {
            total_bytes: 0,
            prefix_matched: 0,
            body: Vec::new(),
            pending_esc: false,
            finished: None,
        }
    }

    /// Feed a chunk of inbound terminal bytes.
    pub fn feed(&mut self, chunk: &[u8]) -> Osc7501ReplyPoll {
        if let Some(done) = self.finished {
            if chunk.is_empty() {
                return done;
            }
            self.finished = Some(Osc7501ReplyPoll::Invalid);
            return Osc7501ReplyPoll::Invalid;
        }

        for &byte in chunk {
            if self.finished.is_some() {
                self.finished = Some(Osc7501ReplyPoll::Invalid);
                return Osc7501ReplyPoll::Invalid;
            }

            self.total_bytes = self.total_bytes.saturating_add(1);
            if self.total_bytes > MAX_REPLY_BYTES {
                self.finished = Some(Osc7501ReplyPoll::Invalid);
                return Osc7501ReplyPoll::Invalid;
            }

            if self.prefix_matched < REPLY_PREFIX.len() {
                if byte != REPLY_PREFIX[self.prefix_matched] {
                    self.finished = Some(Osc7501ReplyPoll::Invalid);
                    return Osc7501ReplyPoll::Invalid;
                }
                self.prefix_matched += 1;
                continue;
            }

            if self.pending_esc {
                self.pending_esc = false;
                if byte == b'\\' {
                    let parsed = parse_reply_body(&self.body);
                    self.finished = Some(parsed);
                    if parsed == Osc7501ReplyPoll::Invalid {
                        return Osc7501ReplyPoll::Invalid;
                    }
                } else {
                    self.finished = Some(Osc7501ReplyPoll::Invalid);
                    return Osc7501ReplyPoll::Invalid;
                }
                continue;
            }

            match byte {
                0x07 => {
                    let parsed = parse_reply_body(&self.body);
                    self.finished = Some(parsed);
                    if parsed == Osc7501ReplyPoll::Invalid {
                        return Osc7501ReplyPoll::Invalid;
                    }
                }
                0x1b => {
                    self.pending_esc = true;
                }
                0x20..=0x7e => {
                    self.body.push(byte);
                }
                _ => {
                    self.finished = Some(Osc7501ReplyPoll::Invalid);
                    return Osc7501ReplyPoll::Invalid;
                }
            }
        }

        self.finished.unwrap_or(Osc7501ReplyPoll::NeedMore)
    }
}

fn parse_reply_body(body: &[u8]) -> Osc7501ReplyPoll {
    let Ok(text) = std::str::from_utf8(body) else {
        return Osc7501ReplyPoll::Invalid;
    };
    let Some(rest) = text.strip_prefix(':') else {
        return Osc7501ReplyPoll::Invalid;
    };
    if rest.is_empty() {
        return Osc7501ReplyPoll::Invalid;
    }

    let mut caps = Osc7501Capabilities::default();
    let mut saw_states = false;

    for field in rest.split(':') {
        let Some((key, value)) = field.split_once('=') else {
            return Osc7501ReplyPoll::Invalid;
        };
        if key.is_empty()
            || value.is_empty()
            || !key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        {
            return Osc7501ReplyPoll::Invalid;
        }
        match key {
            "states" => {
                saw_states = true;
                for item in value.split(',') {
                    if !is_capability_item(item) {
                        return Osc7501ReplyPoll::Invalid;
                    }
                    match item {
                        "idle" => caps.idle = true,
                        "working" => caps.working = true,
                        "blocked" => caps.blocked = true,
                        "done" => caps.done = true,
                        "error" => caps.error = true,
                        _ => {}
                    }
                }
            }
            "kinds" => {
                for item in value.split(',') {
                    if !is_capability_item(item) {
                        return Osc7501ReplyPoll::Invalid;
                    }
                    match item {
                        "permission" => caps.permission = true,
                        "question" => caps.question = true,
                        "auth" => caps.auth = true,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    if saw_states && caps.working {
        Osc7501ReplyPoll::Matched(caps)
    } else {
        Osc7501ReplyPoll::Invalid
    }
}

fn is_capability_item(item: &str) -> bool {
    !item.is_empty()
        && item
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Wire-ready OSC 7501 escape sequence (`< 512` bytes, 7-bit `ESC \`
/// terminated).
///
/// # Stability
///
/// **unstable** (D-TUIN-005). Newly added for `SHIPUX-010`; may evolve before
/// being graded stable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Osc7501Frame(String);

impl Osc7501Frame {
    /// Borrow the encoded wire sequence as UTF-8 text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Borrow the encoded wire sequence as raw bytes.
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

/// Return the outbound capability-discovery query (`\x1b]7501;?\x1b\\`).
///
/// # Stability
///
/// **unstable** (D-TUIN-005). Newly added for `SHIPUX-010`; may evolve before
/// being graded stable.
pub fn query_frame() -> Osc7501Frame {
    Osc7501Frame("\x1b]7501;?\x1b\\".to_owned())
}

/// Encode `state=clear` with optional `app=` and `id=` tokens (never bare
/// `clear`).
///
/// # Stability
///
/// **unstable** (D-TUIN-005). Newly added for `SHIPUX-010`; may evolve before
/// being graded stable.
pub fn encode_clear(app: Option<&Osc7501Token>, id: Option<&Osc7501Token>) -> Osc7501Frame {
    let mut out = String::with_capacity(64);
    out.push_str("\x1b]7501;state=clear");
    if let Some(app) = app {
        out.push_str(":app=");
        out.push_str(app.as_str());
    }
    if let Some(id) = id {
        out.push_str(":id=");
        out.push_str(id.as_str());
    }
    out.push_str("\x1b\\");
    Osc7501Frame(out)
}

/// Encode an OSC 7501 status update intersected with `caps`.
///
/// When `state` is [`Osc7501State::Done`] or [`Osc7501State::Error`] and `caps`
/// does not advertise that terminal state, falls back to [`encode_clear`] so an
/// active `working` indicator is never left stuck.
///
/// # Stability
///
/// **unstable** (D-TUIN-005). Newly added for `SHIPUX-010`; may evolve before
/// being graded stable.
pub fn encode_status(
    caps: &Osc7501Capabilities,
    state: Osc7501State,
    app: Option<&Osc7501Token>,
    id: Option<&Osc7501Token>,
    title: Option<&str>,
    msg: Option<&str>,
) -> Option<Osc7501Frame> {
    let (state_name, kind_token, progress) = match state {
        Osc7501State::Clear => return Some(encode_clear(app, id)),
        Osc7501State::Idle => {
            if !caps.idle {
                return None;
            }
            ("idle", None, None)
        }
        Osc7501State::Working { progress } => {
            if !caps.working {
                return None;
            }
            ("working", None, progress)
        }
        Osc7501State::Blocked { kind, progress } => {
            if caps.blocked {
                let kind_str = kind
                    .filter(|k| caps.supports_kind(*k))
                    .map(Osc7501BlockKind::as_str);
                ("blocked", kind_str, progress)
            } else if caps.working {
                ("working", None, progress)
            } else {
                return None;
            }
        }
        Osc7501State::Done { progress } => {
            if !caps.done {
                return Some(encode_clear(app, id));
            }
            ("done", None, progress)
        }
        Osc7501State::Error => {
            if !caps.error {
                return Some(encode_clear(app, id));
            }
            ("error", None, None)
        }
    };

    let mut out = String::with_capacity(256);
    out.push_str("\x1b]7501;state=");
    out.push_str(state_name);
    if let Some(kind_str) = kind_token {
        out.push_str(":kind=");
        out.push_str(kind_str);
    }
    if let Some(pct) = progress {
        let clamped = pct.min(100);
        out.push_str(":progress=");
        push_u8_decimal(&mut out, clamped);
    }
    if let Some(app) = app {
        out.push_str(":app=");
        out.push_str(app.as_str());
    }
    if let Some(id) = id {
        out.push_str(":id=");
        out.push_str(id.as_str());
    }

    let cleaned_title = title.map(sanitize_and_bound_text).unwrap_or_default();
    let cleaned_msg = msg.map(sanitize_and_bound_text).unwrap_or_default();

    // Reserve 2 bytes for trailing `\x1b\\` and ensure total wire length <= 511 (< 512).
    let mut remaining = MAX_FRAME_BYTES.saturating_sub(out.len() + 2);

    if !cleaned_title.is_empty() {
        let fitted = fit_for_base64_field(&cleaned_title, ":title=".len(), remaining);
        if !fitted.is_empty() {
            let encoded = base64_encode(fitted.as_bytes());
            let cost = ":title=".len() + encoded.len();
            if cost <= remaining {
                out.push_str(":title=");
                out.push_str(&encoded);
                remaining -= cost;
            }
        }
    }

    if !cleaned_msg.is_empty() {
        let fitted = fit_for_base64_field(&cleaned_msg, ":msg=".len(), remaining);
        if !fitted.is_empty() {
            let encoded = base64_encode(fitted.as_bytes());
            let cost = ":msg=".len() + encoded.len();
            if cost <= remaining {
                out.push_str(":msg=");
                out.push_str(&encoded);
            }
        }
    }

    out.push_str("\x1b\\");
    debug_assert!(out.len() <= MAX_FRAME_BYTES);
    Some(Osc7501Frame(out))
}

fn push_u8_decimal(out: &mut String, value: u8) {
    if value >= 100 {
        out.push(char::from(b'0' + (value / 100)));
    }
    if value >= 10 {
        out.push(char::from(b'0' + ((value / 10) % 10)));
    }
    out.push(char::from(b'0' + (value % 10)));
}

fn sanitize_and_bound_text(input: &str) -> String {
    let mut cleaned = String::with_capacity(input.len().min(MAX_TEXT_BYTES));
    for ch in input.chars() {
        if is_forbidden_scalar(ch) {
            continue;
        }
        if cleaned.len() + ch.len_utf8() > MAX_TEXT_BYTES {
            break;
        }
        cleaned.push(ch);
    }
    cleaned
}

const fn is_forbidden_scalar(ch: char) -> bool {
    matches!(
        ch,
        '\u{0000}'..='\u{001F}'
            | '\u{007F}'
            | '\u{0080}'..='\u{009F}'
            | '\u{00AD}'
            | '\u{034F}'
            | '\u{0600}'..='\u{0605}'
            | '\u{061C}'
            | '\u{06DD}'
            | '\u{070F}'
            | '\u{0890}'..='\u{0891}'
            | '\u{08E2}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{2029}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{206F}'
            | '\u{FEFF}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{110BD}'
            | '\u{110CD}'
            | '\u{13430}'..='\u{1343F}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

fn fit_for_base64_field(text: &str, prefix_len: usize, budget: usize) -> &str {
    if budget <= prefix_len {
        return "";
    }
    let b64_budget = budget - prefix_len;
    let max_groups = b64_budget / 4;
    if max_groups == 0 {
        return "";
    }
    let max_raw = (max_groups * 3).min(MAX_TEXT_BYTES);
    truncate_utf8_boundary(text, max_raw)
}

fn truncate_utf8_boundary(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

const fn b64_char(sextet: u8) -> char {
    let ascii = match sextet & 0x3f {
        v @ 0..=25 => b'A' + v,
        v @ 26..=51 => b'a' + (v - 26),
        v @ 52..=61 => b'0' + (v - 52),
        62 => b'+',
        _ => b'/',
    };
    ascii as char
}

fn base64_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    let (chunks, remainder) = bytes.as_chunks::<3>();
    for &[b0, b1, b2] in chunks {
        out.push(b64_char(b0 >> 2));
        out.push(b64_char(((b0 & 0x03) << 4) | (b1 >> 4)));
        out.push(b64_char(((b1 & 0x0f) << 2) | (b2 >> 6)));
        out.push(b64_char(b2 & 0x3f));
    }
    match remainder {
        [] => {}
        &[b0] => {
            out.push(b64_char(b0 >> 2));
            out.push(b64_char((b0 & 0x03) << 4));
            out.push('=');
            out.push('=');
        }
        &[b0, b1] => {
            out.push(b64_char(b0 >> 2));
            out.push(b64_char(((b0 & 0x03) << 4) | (b1 >> 4)));
            out.push(b64_char((b1 & 0x0f) << 2));
            out.push('=');
        }
        _ => unreachable!(),
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode_b64(encoded: &str) -> Vec<u8> {
        fn val(byte: u8) -> u8 {
            match byte {
                b'A'..=b'Z' => byte - b'A',
                b'a'..=b'z' => byte - b'a' + 26,
                b'0'..=b'9' => byte - b'0' + 52,
                b'+' => 62,
                b'/' => 63,
                _ => panic!("invalid base64 alphabet byte: {byte:#x}"),
            }
        }
        assert_eq!(encoded.len() % 4, 0, "RFC 4648 base64 must be padded");
        let bytes = encoded.as_bytes();
        let mut out = Vec::new();
        for group in bytes.as_chunks::<4>().0 {
            let pad = group.iter().rev().take_while(|&&b| b == b'=').count();
            assert!(pad <= 2, "invalid padding in {encoded}");
            let a = val(group[0]);
            let b = val(group[1]);
            let c = if group[2] == b'=' { 0 } else { val(group[2]) };
            let d = if group[3] == b'=' { 0 } else { val(group[3]) };
            let triple =
                (u32::from(a) << 18) | (u32::from(b) << 12) | (u32::from(c) << 6) | u32::from(d);
            out.push(((triple >> 16) & 0xff) as u8);
            if pad < 2 {
                out.push(((triple >> 8) & 0xff) as u8);
            }
            if pad == 0 {
                out.push((triple & 0xff) as u8);
            }
        }
        out
    }

    // Target obligation: SHIP-OSC-PROGRESS-SHARED-CODEC-SAFETY@2
    #[test]
    fn query_and_clear_frames_follow_pinned_wire_grammar() {
        assert_eq!(query_frame().as_bytes(), b"\x1b]7501;?\x1b\\");

        let app = Osc7501Token::new("anvil").expect("app token");
        let id = Osc7501Token::new("ship-report").expect("id token");
        assert_eq!(
            encode_clear(Some(&app), Some(&id)).as_str(),
            "\x1b]7501;state=clear:app=anvil:id=ship-report\x1b\\"
        );
        assert_eq!(
            encode_clear(None, None).as_str(),
            "\x1b]7501;state=clear\x1b\\"
        );
    }

    // Target obligation: SHIP-OSC-PROGRESS-SHARED-CODEC-SAFETY@2
    #[test]
    fn token_validation_enforces_ascii_charset_and_length_bounds() {
        let ok = Osc7501Token::new("Anvil_0.15/ship-report").expect("allowed ASCII set");
        assert_eq!(ok.as_str(), "Anvil_0.15/ship-report");
        assert!(Osc7501Token::new(&"a".repeat(64)).is_ok());

        for bad in [
            "",
            &"a".repeat(65),
            "anvil:inject",
            "anvil;inject",
            "anvil=inject",
            "anvil\\esc",
            "anvil report",
            "anvil\x1b",
            "anvil\n",
            "anvíl",
        ] {
            assert!(
                Osc7501Token::new(bad).is_err(),
                "token {bad:?} must be rejected"
            );
        }
    }

    // Target obligation: SHIP-OSC-PROGRESS-SHARED-CODEC-SAFETY@2
    #[test]
    fn reply_scanner_handles_split_st_bel_and_rejects_malformed_or_flood_inputs() {
        // Rex full reply with 7-bit ESC \ split right across chunk boundary.
        let mut scanner = Osc7501ReplyScanner::new();
        assert_eq!(
            scanner.feed(b"\x1b]7501;?:states=idle,working,done,blocked,error"),
            Osc7501ReplyPoll::NeedMore
        );
        assert_eq!(
            scanner.feed(b":kinds=permission,question,auth\x1b"),
            Osc7501ReplyPoll::NeedMore
        );
        assert_eq!(
            scanner.feed(b"\\"),
            Osc7501ReplyPoll::Matched(Osc7501Capabilities {
                idle: true,
                working: true,
                blocked: true,
                done: true,
                error: true,
                permission: true,
                question: true,
                auth: true,
            })
        );

        // Herdr BEL-terminated subset reply with unknown future state ignored.
        let mut bel_scanner = Osc7501ReplyScanner::new();
        assert_eq!(
            bel_scanner.feed(b"\x1b]7501;?:states=working,done,error,paused\x07"),
            Osc7501ReplyPoll::Matched(Osc7501Capabilities {
                idle: false,
                working: true,
                blocked: false,
                done: true,
                error: true,
                permission: false,
                question: false,
                auth: false,
            })
        );

        // Missing `working` must fail negotiation.
        let mut no_working = Osc7501ReplyScanner::new();
        assert_eq!(
            no_working.feed(b"\x1b]7501;?:states=idle,done,error\x1b\\"),
            Osc7501ReplyPoll::Invalid
        );

        // Embedded ESC not followed by `\`, raw 8-bit 0x9c ST, C0/DEL, wrong prefix,
        // trailing bytes after ST, and >1024-byte flood must all return Invalid.
        for bad in [
            &b"\x03"[..],
            &b"\x1b[0n"[..],
            &b"\x1b]7501;?:states=working\x1bX\x1b\\"[..],
            &b"\x1b]7501;?:states=working\x9c"[..],
            &b"\x1b]7501;?:states=working\n\x1b\\"[..],
            &b"\x1b]7501;?:states=working\x7f\x1b\\"[..],
            &b"\x1b]7501;?\x1b\\"[..],
            &b"\x1b]7501;?:states=working,,done\x1b\\"[..],
            &b"\x1b]7501;?:states=working\x1b\\extra"[..],
        ] {
            let mut s = Osc7501ReplyScanner::new();
            assert_eq!(s.feed(bad), Osc7501ReplyPoll::Invalid, "input {bad:?}");
        }

        let mut flood = Osc7501ReplyScanner::new();
        assert_eq!(
            flood.feed(b"\x1b]7501;?:states=working"),
            Osc7501ReplyPoll::NeedMore
        );
        let pad = vec![b','; MAX_REPLY_BYTES];
        assert_eq!(flood.feed(&pad), Osc7501ReplyPoll::Invalid);
    }

    // Target obligation: SHIP-OSC-PROGRESS-SHARED-CODEC-SAFETY@2
    #[test]
    fn encode_status_intersects_capabilities_sanitizes_unicode_and_bounds_frame_size() {
        let app = Osc7501Token::new("anvil").expect("app");
        let id = Osc7501Token::new("ship-report").expect("id");
        let full = Osc7501Capabilities {
            idle: true,
            working: true,
            blocked: true,
            done: true,
            error: true,
            permission: true,
            question: true,
            auth: true,
        };

        // Unknown total omits progress=; known total clamps to 100.
        let unknown = encode_status(
            &full,
            Osc7501State::Working { progress: None },
            Some(&app),
            Some(&id),
            Some("anvil ship report"),
            Some("repositories"),
        )
        .expect("working frame");
        assert!(!unknown.as_str().contains(":progress="));
        assert!(
            unknown
                .as_str()
                .starts_with("\x1b]7501;state=working:app=anvil:id=ship-report:")
        );
        assert!(unknown.as_str().ends_with("\x1b\\"));

        let clamped = encode_status(
            &full,
            Osc7501State::Working {
                progress: Some(140),
            },
            Some(&app),
            Some(&id),
            Some("anvil ship report"),
            Some("repositories 2/2"),
        )
        .expect("clamped frame");
        assert!(clamped.as_str().contains(":progress=100:"));

        // Sanitization strips C0, DEL, C1, U+2028/2029, BMP & SMP Cf format controls,
        // and truncates on a multi-byte UTF-8 boundary <= 128 bytes.
        let hostile_msg = format!(
            "ok\x00\x1b\x7f\u{0085}\u{2028}\u{2029}\u{202e}\u{2066}\u{200b}\u{feff}\u{110bd}\u{110cd}\u{13430}\u{1bca0}\u{1d173}\u{e0041}-{}",
            "語".repeat(60)
        );
        let sanitized_frame = encode_status(
            &full,
            Osc7501State::Error,
            Some(&app),
            Some(&id),
            Some("anvil\u{202e}\u{110bd}\u{13430} ship\x07\u{1bca0}\u{1d173} report"),
            Some(&hostile_msg),
        )
        .expect("sanitized error frame");
        assert!(sanitized_frame.as_bytes().len() < 512);
        let body = sanitized_frame
            .as_str()
            .strip_prefix("\x1b]7501;")
            .and_then(|s| s.strip_suffix("\x1b\\"))
            .expect("OSC 7501 envelope");
        let mut decoded_title = None;
        let mut decoded_msg = None;
        for part in body.split(':') {
            if let Some(v) = part.strip_prefix("title=") {
                decoded_title = Some(String::from_utf8(decode_b64(v)).expect("utf8 title"));
            } else if let Some(v) = part.strip_prefix("msg=") {
                decoded_msg = Some(String::from_utf8(decode_b64(v)).expect("utf8 msg"));
            }
        }
        assert_eq!(decoded_title.as_deref(), Some("anvil ship report"));
        let msg_text = decoded_msg.expect("msg present");
        assert!(msg_text.len() <= MAX_TEXT_BYTES);
        assert!(msg_text.starts_with("ok-語"));
        assert!(!msg_text.chars().any(|c| c.is_control() || c == '\u{202e}'));
    }

    // Target obligation: SHIP-OSC-PROGRESS-SHARED-CODEC-SAFETY@2
    #[test]
    fn encode_status_falls_back_to_clear_and_bounds_maximal_frame_size() {
        let app = Osc7501Token::new("anvil").expect("app");
        let id = Osc7501Token::new("ship-report").expect("id");
        let full = Osc7501Capabilities {
            idle: true,
            working: true,
            blocked: true,
            done: true,
            error: true,
            permission: true,
            question: true,
            auth: true,
        };

        // Capability fallback: when terminal lacks `done` or `error`, fall back to `state=clear`.
        let working_only = Osc7501Capabilities {
            working: true,
            ..Osc7501Capabilities::default()
        };
        assert_eq!(
            encode_status(
                &working_only,
                Osc7501State::Done {
                    progress: Some(100)
                },
                Some(&app),
                Some(&id),
                Some("anvil ship report"),
                Some("complete"),
            )
            .expect("fallback clear")
            .as_str(),
            "\x1b]7501;state=clear:app=anvil:id=ship-report\x1b\\"
        );
        assert_eq!(
            encode_status(
                &working_only,
                Osc7501State::Error,
                Some(&app),
                Some(&id),
                Some("anvil ship report"),
                Some("partial"),
            )
            .expect("fallback clear")
            .as_str(),
            "\x1b]7501;state=clear:app=anvil:id=ship-report\x1b\\"
        );

        // Worst-case 64-byte app + 64-byte id + long title + long msg still < 512 bytes.
        let max_app = Osc7501Token::new(&"a".repeat(64)).expect("64-byte app");
        let max_id = Osc7501Token::new(&"i".repeat(64)).expect("64-byte id");
        let maximal = encode_status(
            &full,
            Osc7501State::Blocked {
                kind: Some(Osc7501BlockKind::Permission),
                progress: Some(100),
            },
            Some(&max_app),
            Some(&max_id),
            Some(&"語".repeat(90)),
            Some(&"漢".repeat(90)),
        )
        .expect("maximal frame");
        assert!(
            maximal.as_bytes().len() < 512,
            "frame length {} must stay < 512",
            maximal.as_bytes().len()
        );
    }

    // Target obligation: SHIP-OSC-PROGRESS-SHARED-CODEC-SAFETY@2
    #[test]
    fn crate_surface_keeps_stability_markers_and_zero_new_dependencies() {
        let src = include_str!("osc7501.rs");
        let lines: Vec<&str> = src.lines().collect();
        let mut depth: i32 = 0;
        for (idx, line) in lines.iter().enumerate() {
            let trimmed = line.trim_start();
            let is_top_pub_item = depth == 0
                && [
                    "pub fn ",
                    "pub const fn ",
                    "pub struct ",
                    "pub enum ",
                    "pub trait ",
                    "pub const ",
                    "pub type ",
                ]
                .iter()
                .any(|prefix| trimmed.starts_with(prefix));
            if is_top_pub_item {
                let mut has_marker = false;
                let mut back = idx;
                while back > 0 {
                    back -= 1;
                    let prev = lines[back].trim();
                    if prev.starts_with("///") {
                        if prev.contains("# Stability") {
                            has_marker = true;
                            break;
                        }
                    } else if prev.starts_with("#[") || prev.is_empty() {
                    } else {
                        break;
                    }
                }
                assert!(
                    has_marker,
                    "public item at osc7501.rs:{} lacks outer `/// # Stability` section: {trimmed}",
                    idx + 1
                );
            }
            let code = line.split("//").next().unwrap_or("");
            let opens = i32::try_from(code.matches('{').count()).unwrap_or(0);
            let closes = i32::try_from(code.matches('}').count()).unwrap_or(0);
            depth += opens - closes;
        }

        let manifest = include_str!("../Cargo.toml");
        assert!(
            !manifest.contains("\nbase64")
                && !manifest.contains("\nrustix")
                && !manifest.contains("\nnix"),
            "eddacraft-tui must keep zero new dependencies for osc7501"
        );
    }
}
