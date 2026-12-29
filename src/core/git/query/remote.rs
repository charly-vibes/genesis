//! Remote URL queries and `remote_key` canonicalization — pure string
//! reduction over `git remote get-url` results.

use std::path::Path;

use super::{EnvPolicy, GitError, run};

/// The URL of a named remote (conventionally `origin`), or `None` when
/// the remote does not exist (`git remote get-url` exits 2).
///
/// The root is explicit, so hook-injected context (`GIT_DIR` and friends)
/// is stripped: the query must describe the repository at `root`, never
/// whatever repository the ambient environment points at (observed when
/// the suite runs inside a git pre-commit hook).
pub fn remote_url(root: &Path, name: &str) -> Result<Option<String>, GitError> {
    remote_url_with_policy(root, name, EnvPolicy::StripHookContext)
}

/// [`remote_url`](super::remote_url) with an explicit environment policy
/// (policy-aware variant; see [`super::run`] for what the policy controls).
pub fn remote_url_with_policy(
    root: &Path,
    name: &str,
    policy: EnvPolicy,
) -> Result<Option<String>, GitError> {
    match run(root, policy, &["remote", "get-url", name]) {
        Ok(out) => {
            let url = String::from_utf8_lossy(&out.stdout).trim().to_string();
            Ok((!url.is_empty()).then_some(url))
        }
        // exit 2: "No such remote" — an absent remote is an answer,
        // not a failure.
        Err(GitError::Git { code: 2, .. }) => Ok(None),
        Err(other) => Err(other),
    }
}

/// Reduce a git remote URL to `host/path`, dropping credentials, protocol,
/// and query. Pure function — no git spawn.
///
/// Examples:
/// - `https://pat@github.com/owner/repo.git` → `github.com/owner/repo`
/// - `git@github.com:owner/repo.git` → `github.com/owner/repo`
/// - `https://github.com/owner/repo` → `github.com/owner/repo`
///
/// Relocated from `feedback::redactor` (which re-exports it under its
/// former name) so remote-URL canonicalization has one home.
pub fn remote_key(url: &str) -> String {
    let without_auth = strip_protocol_and_auth(url);
    let without_query = strip_query_string(without_auth);
    let normalized = normalize_scp_syntax(without_query);
    strip_git_suffix(&normalized)
}

/// Extract the host from a git remote URL, or `None` when no host is
/// present (local paths, empty input). Pure function — no git spawn.
///
/// Examples:
/// - `https://ghe.corp.example/owner/repo.git` → `ghe.corp.example`
/// - `git@ghe.corp:owner/repo.git` → `ghe.corp`
/// - `ssh://git@ghe.corp:2222/owner/repo.git` → `ghe.corp`
/// - `git@cv:owner/repo.git` → `cv` (ssh alias kept verbatim)
pub fn remote_host(url: &str) -> Option<String> {
    // A '/'-separated first segment is only a host when the URL had a
    // scheme (`https://host/...`); otherwise `owner/repo` or a local path
    // would misreport `owner` as a host.
    let has_scheme = url.contains("://");
    let stripped = strip_query_string(strip_protocol_and_auth(url));
    let sep = stripped.find(['/', ':']);
    let end = sep.unwrap_or(stripped.len());
    let host = &stripped[..end];
    let host_like = !host.is_empty()
        && match sep {
            Some(pos) => stripped.as_bytes()[pos] == b':' || has_scheme,
            None => false,
        };
    host_like.then(|| host.to_string())
}

/// Strip protocol prefix (https://, http://, ssh://, git://, ftp://) and
/// user:pass@ credentials (including PAT tokens).
fn strip_protocol_and_auth(url: &str) -> &str {
    let without_proto = match url.find("://") {
        Some(pos) => &url[pos + 3..],
        None => url,
    };
    match without_proto.rfind('@') {
        Some(at_pos) => &without_proto[at_pos + 1..],
        None => without_proto,
    }
}

/// Strip a trailing query string.
fn strip_query_string(s: &str) -> &str {
    match s.find('?') {
        Some(q_pos) => &s[..q_pos],
        None => s,
    }
}

/// Rewrite `git@github.com:owner/repo` scp-style syntax to `owner/repo`.
fn normalize_scp_syntax(s: &str) -> String {
    if s.contains(':') && !s.contains("://") {
        s.replace(':', "/")
    } else {
        s.to_string()
    }
}

/// Strip a trailing `.git` suffix.
fn strip_git_suffix(s: &str) -> String {
    match s.strip_suffix(".git") {
        Some(stripped) => stripped.to_string(),
        None => s.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::remote_host;

    #[test]
    fn host_from_scp_style() {
        assert_eq!(
            remote_host("git@ghe.corp:owner/repo.git"),
            Some("ghe.corp".to_string())
        );
    }

    #[test]
    fn host_from_https() {
        assert_eq!(
            remote_host("https://ghe.corp.example/owner/repo.git"),
            Some("ghe.corp.example".to_string())
        );
    }

    #[test]
    fn host_from_ssh_alias() {
        assert_eq!(
            remote_host("git@cv:charly-vibes/genesis.git"),
            Some("cv".to_string())
        );
    }

    #[test]
    fn host_from_plain_github() {
        assert_eq!(
            remote_host("https://github.com/owner/repo"),
            Some("github.com".to_string())
        );
        assert_eq!(
            remote_host("git@github.com:owner/repo.git"),
            Some("github.com".to_string())
        );
    }

    #[test]
    fn host_missing_when_unparseable() {
        assert_eq!(remote_host(""), None);
        assert_eq!(remote_host("owner/repo"), None);
        assert_eq!(remote_host("/local/path"), None);
    }

    #[test]
    fn host_from_ssh_url_with_port() {
        assert_eq!(
            remote_host("ssh://git@ghe.corp:2222/owner/repo.git"),
            Some("ghe.corp".to_string())
        );
    }
}
