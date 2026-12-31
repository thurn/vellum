---
name: module
description: Create a Vellum module or contribute to an existing extension, including a game mode, card pack, or client feature.
---

# Vellum modules

Read the [module rules](../../../modules/AGENTS.md) and the
[module API](../../../docs/modules.md#the-api-crates).

1. Choose your checkout. Outside contributors work in a local checkout of
   their fork and use Rust, `uv`, and `just`. Internal contributors run
   `ignite start <ticket>` and work in the tree it prints. See the
   [Ignite workflow](../ignite/SKILL.md).
2. Start from the repository root in that checkout.
   - **New module.** Choose an unused, stable lowercase ID and run
     `just module new <id>`. Add `--crate rules` or `--crate client` for a
     single crate. Add your name to `authors` in `modules/<id>/module.toml`
     and leave `kind` empty until the rules crate exports `MODES`. List each mode
     after the first in `modes` there, as
     [registration](../../../docs/modules.md#registration-and-activation) says.
   - **Existing module.** Read `modules/<id>/module.toml` and edit the
     existing crate for the change. Use `rules/` for game rules and cards
     and `client/` for presentation and client contributions.
3. After changing registrations, run `just module sync` to regenerate the
   registries. Use `just module sync --check` to verify them. Let Cargo update
   `Cargo.lock` when you add a crate or change dependencies.
4. Review the whole diff. Keep it to one `modules/<id>/` directory, any
   registry changes produced by sync, and any required `Cargo.lock` changes.
   Keep agent instructions and skills at the project level. If the current API
   and its escape hatches cannot support the feature, propose a separate
   [core API change](../../../docs/modules.md#changing-the-api) to land first.
5. Run `just module check <id>` for the boundary, lints, and tests. Outside
   contributors submit a GitHub pull request. Internal contributors commit in
   their Ignite tree and run `ignite land`.
