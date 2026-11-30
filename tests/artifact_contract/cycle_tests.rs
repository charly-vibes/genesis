//! derived_from cycles (2.4): cycles are reported with their members,
//! acyclic chains are silent, and symbols are never coerced to paths.

use genesis::artifact_contract::check_all;

use super::views_from;

/// A two-tool derivation cycle is reported naming both members.
#[test]
fn derivation_cycle_is_reported_with_members() {
    let views = views_from(
        r#"
[tools.a]
description = "a"
contract = { produces = [{ path = "A.md" }], derived_from = [{ path = "B.md" }] }

[tools.b]
description = "b"
contract = { produces = [{ path = "B.md" }], derived_from = [{ path = "A.md" }] }
"#,
    );
    let findings = check_all(&views);
    let cycle = findings
        .iter()
        .find(|f| f.message.contains("derivation-cycle"))
        .expect("cycle must be reported");
    assert!(cycle.message.contains("A.md") && cycle.message.contains("B.md"));
}

/// An acyclic derivation chain is not an error.
#[test]
fn acyclic_chain_is_not_an_error() {
    let views = views_from(
        r#"
[tools.a]
description = "a"
version = "0.6.1"
contract = { version = "0.6.1", produces = [{ path = "A.md" }], derived_from = [{ path = "B.md" }] }

[tools.b]
description = "b"
version = "0.6.1"
contract = { version = "0.6.1", produces = [{ path = "B.md" }], derived_from = [{ path = "C.md" }] }
"#,
    );
    assert!(check_all(&views).is_empty());
}

/// Tool a produces the *path* AGENTS.md; tool b derives from the
/// *symbol* AGENTS.md. Equivalence is not decided here, so no edge and
/// no cycle — even though the texts match.
#[test]
fn symbol_is_not_coerced_to_path() {
    let views = views_from(
        r#"
[tools.a]
description = "a"
version = "0.6.1"
contract = { version = "0.6.1", produces = [{ path = "AGENTS.md" }] }

[tools.b]
description = "b"
version = "0.6.1"
contract = { version = "0.6.1", produces = [{ symbol = "export-md" }], derived_from = [{ symbol = "AGENTS.md" }, { path = "export-md" }] }
"#,
    );
    assert!(check_all(&views).is_empty());
}
