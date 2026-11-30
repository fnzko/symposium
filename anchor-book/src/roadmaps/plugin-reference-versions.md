# Plugin reference versions

**Roadmap identifier:** `plugin-reference-versions`

## Goal

A `[[plugins]]` reference's version requirement decides whether the reference applies and which release it loads, as the [design document](../design-documents/plugin-reference-versions.md) proposes.

## Milestone 1. Plugin references honor their version requirement {#plugin-reference-versions-1}

**Outcome:** Sync loads a referenced package only in a release that its reference's version requirement accepts, keeping the release the workspace resolved.

**Status:** Complete

**Identifier:** `plugin-reference-versions-1`

**Dependencies:** Review of [`D-plugin-reference-version`](../authority.md#D-plugin-reference-version).

**Design basis:** [Version requirements on plugin references](../design/plugins.md#A-plugin-chain-version), [plugin references](../design/plugins.md#A-plugin-chains), and [`D-plugin-reference-version`](../authority.md#D-plugin-reference-version).

**Tasks**

- [x] Carry each reference's version requirement into plugin activation instead of dropping it.
- [x] Skip a reference whose workspace release falls outside its requirement, without counting the package as reached.
- [x] Load the newest release that satisfies the requirement for a package outside the workspace.
- [x] Add tests for each criterion of `A-plugin-chain-version` and link them.
- [x] Update the plugin definition reference and the contributor design notes that say the requirement is not enforced.

### Completion criteria

#### Requirement enforced {#plugin-reference-versions-1-enforced}

Sync installs a referenced package's skill only from a release that satisfies the reference's requirement, both for a workspace dependency and for a package outside the workspace.

- **Anchor coverage:** [A-plugin-chain-version](../design/plugins.md#A-plugin-chain-version) · `workspace-match`; [A-plugin-chain-version](../design/plugins.md#A-plugin-chain-version) · `workspace-mismatch`; [A-plugin-chain-version](../design/plugins.md#A-plugin-chain-version) · `outside-workspace` — Full.
- **Evidence:** Passed. `tests/plugin_reference_versions.rs` links one test to each criterion. Its fixture, `chained-version0`, has a workspace path dependency on `widget` 1.4.0 and a fake cargo cache holding `widget` 2.0.0 and `gadget` 1.0.0 and 2.0.0. Each test runs `init` and `sync` through the CLI and reads the installed `SKILL.md`. With `widget>=1`, sync installs the workspace's 1.4.0 copy, not the newer cached 2.0.0 that the requirement also accepts. With `widget>=2`, it installs neither copy, and once the requirement is dropped it installs 1.4.0. With `gadget<2`, it installs 1.0.0. Each rejected alternative, introduced by hand into the implementation, failed the test meant to catch it: dropping the requirement (`workspace-mismatch` and `outside-workspace` fail), loading the newest satisfying release for a workspace dependency (`workspace-match` fails), and fetching a satisfying release when the workspace's release fails (`workspace-mismatch` fails). Counting a skipped reference as reached fails the unlinked `a_reference_that_does_not_apply_leaves_the_package_to_another_reference`, which lists a mismatching and a plain reference to `widget` in both orders. Limitations: sync resolves packages at `UpdateLevel::Check`, so for a package outside the workspace it asks cargo, which consults crates.io in real use. The test makes the cached releases cargo's only source through a directory-source replacement in the fake `CARGO_HOME`. No linked test covers the cache-only resolution that hook dispatch uses. Only direct dependencies count as workspace dependencies, as the [Cargo chapter](../design/cargo.md#A-cargo-workspace) defines them.

#### Existing references unchanged {#plugin-reference-versions-1-unchanged}

References without a requirement, cycles, and diamonds behave as before.

- **Anchor coverage:** [A-plugin-chains](../design/plugins.md#A-plugin-chains) · `cycle`; [A-plugin-chains](../design/plugins.md#A-plugin-chains) · `diamond` — Full.
- **Evidence:** Passed. `sync_crate_metadata_cycle_detection` (`cycle`) and `sync_crate_metadata_diamond_dedup` (`diamond`) pass, so `A-plugin-chains` stays satisfied. The existing chained-reference tests, none of which names a requirement, pass in the full workspace run, among them `sync_installs_skill_via_chained_plugin`, `hook_fires_from_chained_crate` and `a_revoked_chained_crate_is_not_loaded`. Limitations: none beyond those of the linked tests.

### Evidence {#plugin-reference-versions-1-evidence}

Code revision `592d7cc5`, on branch `claude/anchorbook-chain-version-2d0426`. This record was added in the following commit. Local run on macOS on 2026-11-30:

- `anchorbook verify --config anchorbook.toml --method test`: 55 of 55 anchors and 98 of 98 criteria satisfied, and with this milestone marked Complete, its 5 completion claims satisfied. Before the change it reported 54 of 55 anchors and 95 of 98 criteria, the gap being the three unlinked criteria of `A-plugin-chain-version`.
- `cargo test --workspace`: 2,271 tests passed, none failed.
- `cargo clippy --workspace --all-targets` and `cargo fmt -- --check`: passed.

CI has not run. The alternatives above were checked with hand-made changes, not a mutation testing tool.

### Completion record

Complete on branch `claude/anchorbook-chain-version-2d0426`, not yet pushed or merged into main. `A-plugin-chain-version` and `D-plugin-reference-version` remain draft: this assignment agreed them without a recorded review. Whether a transitive dependency should load the release the workspace resolved is listed under [open design questions](../review.md#open-design-questions).
