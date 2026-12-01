# Plugin references honor their version requirement

## Summary

Should a `[[plugins]]` reference that names a version requirement, such as `source.cargo = "widget>=2"`, restrict which release of `widget` it loads? This document proposes that it does. The reference applies only when the release Symposium loads satisfies the requirement, and for a workspace dependency that release is the one the workspace resolved. [Plugin reference versions, milestone 1](../roadmaps/plugin-reference-versions.md#plugin-reference-versions-1) implements the rule.

## Motivation

A registry plugin gives advice for `widget` 2 and references the crate's own plugin with `source.cargo = "widget>=2"`. A project still on `widget` 1.4 enables the registry plugin. Symposium accepts the requirement when it reads the manifest and then drops it, so the agent receives the skills `widget` 1.4 ships next to advice written for 2. The [plugin definition reference](https://symposium.dev/reference/plugin-definition.html) lists the requirement as part of the `source.cargo` syntax, so an author has every reason to believe it holds.

A package the workspace does not depend on ignores the requirement too. Symposium loads the newest release it can find, even one the requirement excludes.

## Design

This document adds the decision [`D-plugin-reference-version`](../authority.md#D-plugin-reference-version) and the anchor [A plugin reference with a version requirement applies only when the release Symposium loads satisfies it](../design/plugins.md#A-plugin-chain-version).

The requirement becomes one more condition on the reference, next to its `depends-on`. When the workspace depends on the package, Symposium keeps loading the release the workspace resolved, so the skills describe the code the agent is editing. If that release falls outside the requirement, the reference does not apply. When the workspace does not depend on the package, Symposium loads the newest release that satisfies the requirement.

A reference that does not apply loads nothing through that path. Another reference to the same package, or a `use` entry naming it, is evaluated on its own. [Each reached package still expands once](../design/plugins.md#A-plugin-chains).

## FAQ

**Why not fetch a release that satisfies the requirement even when the workspace resolves another one?** The agent would read skills for a release the project does not build against. Loading nothing through that reference is the honest answer, and the referencing plugin's own skills still apply.

**Why not load the workspace release anyway and log a warning?** The requirement would still change nothing the agent sees, so an author could not rely on it. Nobody reads the log during a session.

**What if two references name different requirements for one package outside the workspace?** The package still expands once, in the release of whichever applicable reference Symposium reaches first, and the other reference loads no second copy. The order Symposium reaches references in is not part of the rule, so a plugin should not depend on which one wins. No real plugin needs two releases of one package today.
