# Working in `modules/`

Follow the root [contribution guide](../AGENTS.md) and the
[module skill](../.agents/skills/module/SKILL.md). The
[module API guide](../docs/modules.md) describes what ships, what remains
provisional and how Ignite selects checks.

## Writing a module

- Keep an isolated change in one module directory, with generated registry files
  and required `Cargo.lock` changes as needed. Use
  [the local commands](../docs/modules.md#local-commands) to scaffold, sync and
  check a module. Keep agent instructions and skills at the project level.
- Use `vellum_module` for rules and `vellum_module_client` for client
  contributions. Use the testing crates only in tests. Keep `needs` empty and
  refer to other modes by stable ID. Propose a separate
  [API change](../docs/modules.md#changing-the-api) when the available
  operations are insufficient.
- Rules code is deterministic. Read no clock, file, socket or global state. Use
  ordered collections and randomness supplied by the kernel. Keep the generated
  build scripts and follow the lints in `modules/clippy.toml`.
- Review each external rules dependency, including transitive packages and
  opaque code such as macros or foreign code. Record its exact version, Cargo
  source and resolved features in `data/module-rules-dependencies.toml`.
  Third-party crates need an Apache 2.0-compatible license and a comment in
  `Cargo.toml` explaining their purpose. Core dependency changes land
  separately.
- Use the restricted setup operations and keep choices safe for the deciding
  seat. Fill table badges and labels from the viewer's projection. The core owns
  table layout. Follow the core's UI and wording rules and use generated Fluent
  constructors for player-facing text.
- Preserve frozen save samples at their original paths with their original
  bytes. Cover saved-type changes with a new sample and a focused in-memory
  decoder test. Keep Dandân in `Small` and verify layout selection when its
  format or deck changes.

## Reviewing and landing

Read outside code before building or running it on a project machine. Review its
scope, generated outputs, dependencies and observable behavior. Follow the
[contribution workflow](../docs/modules.md#contributing-a-module) for GitHub
checks, approval and adoption.

Run `just module check <id>` for local validation, Clippy and tests. Use focused
cases for setup, save decoding, a single AI decision or a table contribution as
applicable. Ignite adds the landing boundary and changed-file checks. A mixed
change takes the core gate. Name the affected modules and the reason in an
`Adapts-Modules` trailer such as
`Adapts-Modules: dandan, commander: update calls to the setup API`.

Dandân and Commander are core modules named in `data/modules.json` and share the
core's quality bar. Tests of affected outside modules unchanged by a core
landing run in tip verification. Reproduce a failing check with
`ignite test module-outside:<id>`. If a regression remains open for 14 days and
the module can be switched off, Ignite queues a core edit. Confirm the failure
and use `just module switch-off <id>` on that ticket. Keep the module and its
saves in place. When the repair passes, use `just module restore <id>`.
Verification continues while the module is hidden.
