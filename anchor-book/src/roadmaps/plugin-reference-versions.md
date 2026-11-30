# Plugin reference versions

**Roadmap identifier:** `plugin-reference-versions`

## Goal

A `[[plugins]]` reference's version requirement decides whether the reference applies and which release it loads, as the [design document](../design-documents/plugin-reference-versions.md) proposes.

## Milestone 1. Plugin references honor their version requirement {#plugin-reference-versions-1}

**Outcome:** Sync loads a referenced package only in a release that its reference's version requirement accepts, keeping the release the workspace resolved.

**Status:** Proposed

**Identifier:** `plugin-reference-versions-1`

**Dependencies:** Review of [`D-plugin-reference-version`](../authority.md#D-plugin-reference-version).

**Design basis:** [Version requirements on plugin references](../design/plugins.md#A-plugin-chain-version), [plugin references](../design/plugins.md#A-plugin-chains), and [`D-plugin-reference-version`](../authority.md#D-plugin-reference-version).

**Tasks**

- [ ] Carry each reference's version requirement into plugin activation instead of dropping it.
- [ ] Skip a reference whose workspace release falls outside its requirement, without counting the package as reached.
- [ ] Load the newest release that satisfies the requirement for a package outside the workspace.
- [ ] Add tests for each criterion of `A-plugin-chain-version` and link them.
- [ ] Update the plugin definition reference and the contributor design notes that say the requirement is not enforced.

### Completion criteria

#### Requirement enforced {#plugin-reference-versions-1-enforced}

Sync installs a referenced package's skill only from a release that satisfies the reference's requirement, both for a workspace dependency and for a package outside the workspace.

- **Anchor coverage:** [A-plugin-chain-version](../design/plugins.md#A-plugin-chain-version) · `workspace-match`; [A-plugin-chain-version](../design/plugins.md#A-plugin-chain-version) · `workspace-mismatch`; [A-plugin-chain-version](../design/plugins.md#A-plugin-chain-version) · `outside-workspace` — Full.
- **Evidence:** Pending.

#### Existing references unchanged {#plugin-reference-versions-1-unchanged}

References without a requirement, cycles, and diamonds behave as before.

- **Anchor coverage:** [A-plugin-chains](../design/plugins.md#A-plugin-chains) · `cycle`; [A-plugin-chains](../design/plugins.md#A-plugin-chains) · `diamond` — Full.
- **Evidence:** Pending.

### Completion record

Pending.
