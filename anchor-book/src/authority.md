# Design basis

These draft requirements name the responsibilities behind the anchors. The source paths are relative to Symposium revision `ab351035`.

> **`R-ecosystems`** (draft): **Let ecosystems describe their packages**
> Statement: A manager supplies workspace and package facts in its own naming system. Symposium owns manager selection, validation and activation.
> Source: PM interface RFD and `symposium-sdk/src/pm/mod.rs`.

> **`R-plugins`** (draft): **Distribute capabilities together**
> Statement: A publisher can distribute several agent capabilities as one plugin and refer to another published package. Users control dependency enablement.
> Source: Registry-centric plugin distribution RFD and `src/discovery.rs`.

> **`R-conditions`** (draft): **Let authors state applicability**
> Statement: Plugin authors can gate contributions on workspace facts and extend the conditions available during sync.
> Source: `src/predicate.rs` and the predicate caching RFD.

> **`R-events`** (draft): **Dispatch plugin hooks through Symposium**
> Statement: One agent event can reach several plugins. The host must receive the decisions and context that result within its event budget.
> Source: `md/design/hook-flow.md` and `src/hook.rs`.

> **`R-adapters`** (draft): **Integrate each agent on its own terms**
> Statement: Each agent receives extensions through the formats, scopes and capabilities its adapter implements.
> Source: `md/design/agents.md` and `src/agents/`.

> **`R-storage`** (draft): **Keep user choices and installation records across invocations**
> Statement: Symposium must recover the user’s configured choices and remember which entries it wrote into other applications.
> Source: `md/design/configuration-loading.md` and `md/design/state.md`.

> **`R-installation`** (draft): **Install and withdraw owned content**
> Statement: Plugins can bring executable tools and skills. Synchronizing or withdrawing them must respect the ownership of files and user choices.
> Source: `src/installation.rs`, `src/sync.rs` and `md/design/sync-agent-flow.md`.

## Design decisions

> **`D-plugin-reference-version`** (draft): **A plugin reference's version requirement gates the reference. The workspace's release wins**
> Choice: A `[[plugins]]` reference with a version requirement applies only when the release Symposium loads satisfies it. For a workspace dependency that release is the one the workspace resolved; for any other package it is the newest release that satisfies the requirement.
> Requirements: `R-plugins`
> Rationale: Skills should describe the release the project builds against, and an author who writes a requirement should be able to rely on it.
> Alternatives:
> - Fetching a satisfying release whatever the workspace resolves gives the agent skills for code the project does not use.
> - Loading the workspace release with a warning keeps today's behavior, so the requirement still changes nothing the agent sees.
> Reconsider when: Plugin authors need a reference that pairs with a release other than the one the workspace resolves.

Design document: [Plugin references honor their version requirement](design-documents/plugin-reference-versions.md).

## Contributor decisions

> **`D-design-documents`** (accepted): **Changing an anchor or a decision requires a design document**
> Choice: A PR that adds, revises, or removes an anchor or a decision includes a new design document explaining why. Treat other changes as bug fixes.
> Requirements: none
> Rationale: A reader can trace a change to the reason for it and the alternatives considered.
> Alternatives:
> - Recording the rationale only in the PR makes the reader reconstruct the decision from the review conversation.
> Reconsider when: Contributors find a change to a design rule that the anchor-or-decision boundary fails to capture.

Design document: [When a change needs a design document](design-documents/process.md).
