//! Version stamp and staleness (2b.1): older declared versions are
//! stale, matching versions are silent, and absence is not a pass.

use genesis::artifact_contract::check_all;
use genesis::suite_linter::Severity;

use super::views_from;

/// A contract written by an older tool version is reported stale, with
/// both versions named.
#[test]
fn older_declared_version_is_stale() {
    let views = views_from(
        r#"
[tools.wai]
description = "wai"
version = "0.6.1"
contract = { version = "0.4.0", produces = [{ path = "AGENTS.md" }] }
"#,
    );
    let findings = check_all(&views);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].severity, Severity::Warning);
    assert!(findings[0].message.contains("stale-contract"));
    assert!(findings[0].message.contains("0.4.0") && findings[0].message.contains("0.6.1"));
}

/// Matching recorded and installed versions are silent.
#[test]
fn matching_version_is_silent() {
    let views = views_from(
        r#"
[tools.wai]
description = "wai"
version = "0.6.1"
contract = { version = "0.6.1", produces = [{ path = "AGENTS.md" }] }
"#,
    );
    assert!(check_all(&views).is_empty());
}

/// No recorded version on either side is still stale: absence is not a
/// pass, and the message says `unrecorded`.
#[test]
fn unrecorded_version_is_not_a_pass() {
    let views = views_from(
        r#"
[tools.wai]
description = "wai"
contract = { produces = [{ path = "AGENTS.md" }] }
"#,
    );
    let findings = check_all(&views);
    assert_eq!(findings.len(), 1);
    assert!(findings[0].message.contains("stale-contract"));
    assert!(findings[0].message.contains("unrecorded"));
}
