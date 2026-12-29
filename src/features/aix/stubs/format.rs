//! Stub format: installer identity, ownership stamp, params, and the
//! deterministic renderer that turns params into stub markdown, plus the
//! error and foreign-reason types shared by install, remove, and status.
//!
//! [`parse_stamp`] reads the stamp frontmatter back out; [`Stamp`] decides
//! ownership for every operation that touches an existing stub.

use std::path::PathBuf;

use serde::Serialize;

use crate::core::fs::FsError;

/// Who installs (and therefore owns) a stub: generator name and version.
///
/// Ownership comparison uses the **name** only — a version bump must not
/// turn a tool's own previously installed stubs foreign. The version is
/// recorded for provenance/audit, mirroring the provenance footer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InstallIdentity {
    /// Generator name, e.g. `ddl` or `wai`.
    pub name: String,
    /// Generator version, e.g. `0.5.2`.
    pub version: String,
}

impl InstallIdentity {
    /// Build an identity from name and version strings.
    pub fn new(name: &str, version: &str) -> Self {
        Self {
            name: name.to_owned(),
            version: version.to_owned(),
        }
    }
}

/// The ownership stamp carried in a stub's YAML frontmatter.
///
/// Fields: tool name, skill name, installed version, the content sha256 of
/// the full guide, and the installed-by identity. Serialized as `key: value`
/// lines between `---` markers; parsed back by [`parse_stamp`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Stamp {
    /// Tool whose guide the stub points at, e.g. `wai`.
    pub tool: String,
    /// Tool-prefixed skill name, e.g. `wai-guide`.
    pub skill: String,
    /// Version of the tool whose guide the sha was taken from.
    pub version: String,
    /// Content sha256 (64 lowercase hex digits) of the full guide.
    pub content_sha256: String,
    /// Installed-by identity as `name version`.
    pub installed_by: String,
}

impl Stamp {
    /// Whether this stamp names `installer` as the owner.
    ///
    /// Compares the installer name (and the tool/skill pair, since the
    /// stamp sits inside a file named for the skill); the version is
    /// provenance, not ownership — see [`InstallIdentity`].
    pub(super) fn owned_by(&self, installer: &InstallIdentity, tool: &str) -> bool {
        self.installed_by == installer.name && self.tool == tool
    }
}

/// Extract an ownership stamp from stub markdown.
///
/// Recognizes a leading `---` frontmatter block of `key: value` lines with
/// exactly the stamp keys; anything else (no frontmatter, missing keys,
/// foreign frontmatter) yields `None` — the file then reads as foreign.
pub fn parse_stamp(markdown: &str) -> Option<Stamp> {
    let rest = markdown.strip_prefix("---\n")?;
    let end = rest.find("\n---")?;
    let mut fields = StampFields::default();
    for line in rest[..end].lines() {
        fields.record(line)?;
    }
    fields.finish()
}

/// A stamp under construction: each frontmatter field collected so far.
#[derive(Default)]
struct StampFields {
    /// Tool whose guide the stub points at.
    tool: Option<String>,
    /// Tool-prefixed skill name.
    skill: Option<String>,
    /// Version of the tool whose guide the sha was taken from.
    version: Option<String>,
    /// Content sha256 of the full guide.
    content_sha256: Option<String>,
    /// Installed-by identity as `name version`.
    installed_by: Option<String>,
}

impl StampFields {
    /// Record one `key: value` frontmatter line; an unknown key rejects
    /// the whole stamp.
    fn record(&mut self, line: &str) -> Option<()> {
        let (key, value) = line.split_once(": ")?;
        match key {
            "tool" => self.tool = Some(value.to_owned()),
            "skill" => self.skill = Some(value.to_owned()),
            "version" => self.version = Some(value.to_owned()),
            "content_sha256" => self.content_sha256 = Some(value.to_owned()),
            "installed_by" => self.installed_by = Some(value.to_owned()),
            _ => return None,
        }
        Some(())
    }

    /// The finished stamp; every field must have appeared exactly via its
    /// frontmatter line.
    fn finish(self) -> Option<Stamp> {
        Some(Stamp {
            tool: self.tool?,
            skill: self.skill?,
            version: self.version?,
            content_sha256: self.content_sha256?,
            installed_by: self.installed_by?,
        })
    }
}

/// Everything needed to render and install one stub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StubParams {
    /// Tool whose guide the stub points at, e.g. `wai`.
    pub tool: String,
    /// Tool-prefixed skill name, e.g. `wai-guide`.
    pub skill: String,
    /// The exact command that prints the full guide, e.g. `wai agents-doc`.
    pub guide_command: String,
    /// Version of the tool whose guide the sha was taken from.
    pub version: String,
    /// Content sha256 of the full guide (caller-supplied; see design D3).
    pub content_sha256: String,
    /// Who is installing.
    pub installer: InstallIdentity,
}

/// The stamp for [`StubParams`] with the caller's installer identity.
fn stamp_of(params: &StubParams) -> Stamp {
    Stamp {
        tool: params.tool.clone(),
        skill: params.skill.clone(),
        version: params.version.clone(),
        content_sha256: params.content_sha256.clone(),
        installed_by: params.installer.name.clone(),
    }
}

/// Render a stub: stamp frontmatter, H1, pointer prose.
///
/// Deterministic — same inputs, byte-identical output, no timestamps
/// (design D2). The prose names the exact command that prints the full
/// guide, so an agent reading the stub knows where the content lives.
///
/// ```
/// use genesis::aix::stubs::{render_stub, InstallIdentity, StubParams};
///
/// let params = StubParams {
///     tool: "wai".into(),
///     skill: "wai-guide".into(),
///     guide_command: "wai agents-doc".into(),
///     version: "0.1.0".into(),
///     content_sha256: "a".repeat(64),
///     installer: InstallIdentity::new("ddl", "0.5.2"),
/// };
/// let stub = render_stub(&params);
/// assert!(stub.starts_with("---\n"));
/// assert!(stub.contains("# wai-guide"));
/// assert!(stub.contains("`wai agents-doc`"));
/// ```
pub fn render_stub(params: &StubParams) -> String {
    let stamp = stamp_of(params);
    format!(
        "---\ntool: {}\nskill: {}\nversion: {}\ncontent_sha256: {}\ninstalled_by: {}\n---\n\n\
         # {}\n\n\
         This is a pointer stub, not the guide. Run `{}` to print the full guide \
         this stub points at.\n",
        stamp.tool,
        stamp.skill,
        stamp.version,
        stamp.content_sha256,
        stamp.installed_by,
        params.skill,
        params.guide_command,
    )
}

/// Why a stub operation failed.
#[derive(Debug, thiserror::Error)]
pub enum StubError {
    /// The skill name is not tool-prefixed (collision policy).
    #[error("skill name {skill:?} must be tool-prefixed as {prefix}<topic>")]
    NotPrefixed {
        /// The rejected skill name.
        skill: String,
        /// The required `<tool>-` prefix.
        prefix: String,
    },
    /// A same-named file exists that the caller does not own.
    #[error("foreign file at {} is not owned by {}: {:?}", .path.display(), .installer, .reason)]
    Foreign {
        /// The existing file's path.
        path: PathBuf,
        /// The installer identity that was refused.
        installer: String,
        /// Why the file counts as foreign.
        reason: ForeignReason,
    },
    /// An underlying filesystem operation failed.
    #[error("stubs: {0}")]
    Fs(#[from] FsError),
    /// A direct filesystem operation failed (directory creation, removal).
    #[error("stubs: {0}")]
    Io(#[from] std::io::Error),
}

/// Why an existing file is not owned by the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ForeignReason {
    /// The file carries no recognizable ownership stamp.
    NoStamp,
    /// The file is stamped by another installer.
    OtherInstaller,
}
