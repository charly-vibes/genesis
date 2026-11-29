# Change: Artifact contracts — tools declare what they consume and produce

## Why

Every tool in the suite reads and writes files in the same repo, and
nothing declares which. The consequences are already visible in the
fleet:

- Two tools can write the same artifact and the collision is discovered
  when it breaks, never when it is designed.
- A repo can be configured with a consumer and no producer (a hook that
  expects a file nothing generates), and `doctor` cannot say so.
- `ddl`'s integration checks are built from discovered names
  (`.genesis/tools.toml`), so they can answer "is tool X installed" but
  never "is artifact Y produced by anyone".

`genesis` already owns the vocabulary for the parts of this that every
tool shares: `discovery::Manifest` is the registry of registered tools,
`config::ConfigFile` is the trait for declared data, `status` and
`doctor` are traits tools implement to become uniform. What is missing
is the one declaration that ties tools to *files*: an artifact
contract.

## What Changes

- **A new trait, `ArtifactContract`, with defaults that cost nothing.**
  `consumes()`, `produces()`, and `derived_from()` return static
  declarations (paths or symbolic names) and default to empty slices. A
  tool that declares nothing adopts the trait in one line; absence is
  explicit and reportable rather than invisible.
- **The discovery manifest can carry contracts.** A tool registered in
  `.genesis/tools.toml` MAY declare its contract there; the manifest
  parses and exposes it through the same `ConfigFile` path every other
  declaration uses.
- **The suite linter grows two checks.** A registered tool with no
  contract is `no-contract` (advisory). A manifest where two tools
  produce the same artifact is `duplicate-producer` (a finding, not a
  warning).
- **`doctor` can report reachability.** Given the manifest, `doctor`
  reports consumers with no producer — a `dangling-consumer` check that
  needs no filesystem probing to decide.

## Out of scope

- Enforcing anything at runtime. This change is declaration, parsing,
  and two lint checks; enforcement belongs to the orchestrator that has
  the fleet in front of it.
- Inferring contracts from tool behavior. The whole point is that the
  declaration is written down.
- File contents, versions, or hashes — this is about *who touches
  which artifact*, not about what is in it.
