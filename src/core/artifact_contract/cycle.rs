//! `derivation-cycle` detection over declared `derived_from` edges.
//!
//! Edges run from each produced artifact to what that tool declares it
//! is derived from; detection is over names only, with no resolution, so
//! a symbol that would resolve to a path elsewhere is never coerced. An
//! acyclic chain is not an error; a cycle is reported with its members.

use super::{ContractDef, ContractView, DERIVATION_CYCLE};
use crate::core::suite_linter::{LintResult, Severity};
use std::collections::{BTreeMap, BTreeSet};

type Edges = BTreeMap<String, Vec<String>>;
type Display = BTreeMap<String, String>;

/// `derivation-cycle` — `derived_from` edges must form a directed
/// acyclic graph over the declared names.
pub(super) fn derivation_cycle_findings(views: &[ContractView]) -> Vec<LintResult> {
    let (edges, display) = cycle_graph(views);
    CycleScan::new(&edges, &display).run()
}

/// Edge map and display names, keyed by artifact identity.
fn cycle_graph(views: &[ContractView]) -> (Edges, Display) {
    let mut edges = Edges::new();
    let mut display = Display::new();
    for contract in views.iter().filter_map(|v| v.contract.as_ref()) {
        record_names(contract, &mut edges, &mut display);
    }
    (edges, display)
}

/// Record one contract's display names and its produced → derived edges.
fn record_names(contract: &ContractDef, edges: &mut Edges, display: &mut Display) {
    for artifact in contract.produces.iter().chain(contract.derived_from.iter()) {
        display
            .entry(artifact.key())
            .or_insert_with(|| artifact.to_string());
    }
    for produced in &contract.produces {
        for derived in &contract.derived_from {
            edges.entry(produced.key()).or_default().push(derived.key());
        }
    }
}

/// Colors for the iterative DFS: unvisited, on the current path, done.
const WHITE: u8 = 0;
const GRAY: u8 = 1;
const BLACK: u8 = 2;

/// Iterative DFS with color marking, reconstructing each cycle from the
/// stack of nodes on the current path.
struct CycleScan<'a> {
    edges: &'a Edges,
    display: &'a Display,
    color: BTreeMap<String, u8>,
    stack: Vec<String>,
    todo: Vec<(String, usize)>,
    seen: BTreeSet<String>,
    findings: Vec<LintResult>,
}

impl<'a> CycleScan<'a> {
    fn new(edges: &'a Edges, display: &'a Display) -> Self {
        Self {
            edges,
            display,
            color: BTreeMap::new(),
            stack: Vec::new(),
            todo: Vec::new(),
            seen: BTreeSet::new(),
            findings: Vec::new(),
        }
    }

    /// Walk every declared name, reporting each cycle once.
    fn run(mut self) -> Vec<LintResult> {
        let roots: Vec<String> = self.display.keys().cloned().collect();
        for root in roots {
            self.dfs(root);
        }
        self.findings
    }

    /// One DFS from `root`, unless it is already visited.
    fn dfs(&mut self, root: String) {
        if self.color.get(&root).copied().unwrap_or(WHITE) != WHITE {
            return;
        }
        self.stack.clear();
        self.todo = vec![(root, 0)];
        while let Some((node, idx)) = self.todo.pop() {
            if idx == 0 {
                self.enter(node);
            } else {
                self.leave(node);
            }
        }
    }

    /// First visit of `node`: report a back-edge into the current path,
    /// or recurse into its children.
    fn enter(&mut self, node: String) {
        if self.color.get(&node).copied().unwrap_or(WHITE) != WHITE {
            if self.color.get(&node).copied() == Some(GRAY) {
                self.report(&node);
            }
            return;
        }
        self.color.insert(node.clone(), GRAY);
        self.stack.push(node.clone());
        let children = self.edges.get(&node).map(Vec::as_slice).unwrap_or(&[]);
        self.todo.push((node, 1));
        self.todo
            .extend(children.iter().rev().map(|child| (child.clone(), 0)));
    }

    /// Finished with a node's children: drop it from the path.
    fn leave(&mut self, node: String) {
        self.stack.pop();
        self.color.insert(node, BLACK);
    }

    /// Emit one finding for a newly seen cycle, naming its members in
    /// edge order and closing the loop; the cycle starts at `node`'s
    /// first occurrence on the stack.
    fn report(&mut self, node: &str) {
        let members = cycle_members(node, &self.stack, self.display);
        let canonical = members.join("->");
        if self.seen.insert(canonical) {
            let mut chain = members.clone();
            if let Some(first) = members.first() {
                chain.push(first.clone());
            }
            self.findings.push(LintResult::new(
                format!(
                    "{DERIVATION_CYCLE}: derived_from edges form a cycle: {}",
                    chain.join(" -> ")
                ),
                Severity::Error,
            ));
        }
    }
}

/// The cycle's members from `node`'s first occurrence on the stack,
/// mapped to their display names.
fn cycle_members(node: &str, stack: &[String], display: &Display) -> Vec<String> {
    let start = stack.iter().position(|n| n == node).unwrap_or(0);
    stack[start..]
        .iter()
        .map(|n| display.get(n).cloned().unwrap_or_else(|| n.clone()))
        .collect()
}
