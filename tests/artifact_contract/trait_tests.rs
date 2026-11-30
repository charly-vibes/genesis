//! Trait (1.1): default emptiness, trait-object use, verbatim
//! declarations, and path/symbol type distinctness.

use genesis::artifact_contract::{ArtifactContract, DeclaredArtifact, check_contract};
use genesis::suite_linter::Severity;
use std::boxed::Box;

use super::{Empty, Full};

/// Defaults cost nothing and are empty; the trait object works without
/// generics, and the empty declaration is reported as `no-contract`.
#[test]
fn empty_contract_is_valid_and_reported() {
    assert!(Empty.consumes().is_empty());
    assert!(Empty.produces().is_empty());
    assert!(Empty.derived_from().is_empty());

    let contract: Box<dyn ArtifactContract> = Box::new(Empty);
    let findings = check_contract("empty-tool", contract.as_ref());
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].severity, Severity::Advisory);
    assert!(findings[0].message.contains("no-contract"));
    assert!(findings[0].message.contains("empty-tool"));
}

/// An overridden declaration is reported verbatim, all three lists.
#[test]
fn overridden_contract_is_reported_verbatim() {
    let contract: Box<dyn ArtifactContract> = Box::new(Full);
    assert!(check_contract("full", contract.as_ref()).is_empty());
    assert_eq!(
        contract.produces(),
        [
            DeclaredArtifact::Path("AGENTS.md".into()),
            DeclaredArtifact::Symbol("export-md".into())
        ]
    );
    assert_eq!(
        contract.consumes(),
        [DeclaredArtifact::Symbol("agents-md".into())]
    );
    assert_eq!(
        contract.derived_from(),
        [DeclaredArtifact::Path("notes/todo.md".into())]
    );
}

/// Mixed comparison is refused at the type level: a Path and a Symbol
/// carrying the same text are distinct values, never coerced.
#[test]
fn path_and_symbol_are_never_equal() {
    assert_ne!(
        DeclaredArtifact::Path("AGENTS.md".into()),
        DeclaredArtifact::Symbol("AGENTS.md".into())
    );
    assert_eq!(
        DeclaredArtifact::Path("AGENTS.md".into()),
        DeclaredArtifact::Path("AGENTS.md".into())
    );
    assert!(matches!(
        DeclaredArtifact::Path("x".into()),
        DeclaredArtifact::Path(_)
    ));
}
