# Vellum modules

A module is trusted Rust code compiled into Vellum. Dandân and Commander ship as
modules. Constructed is built in. The app offers modes from the core-owned
`data/modules.json`, which also names the core modules. A manifest cannot give
its module core status or a menu entry.

Use the [module skill](../.agents/skills/module/SKILL.md) for the authoring
workflow and the [module contributor rules](../modules/AGENTS.md) when editing
or reviewing a module.

## Local commands

Run these from the repository root with Rust, `uv` and `just`. Outside
contributors use a checkout of their fork. Project contributors work in the tree
printed by `ignite start <ticket>`.

- `just module new <id>` creates a scaffold with `rules/` and `client/`. Pass
  `--crate rules` or `--crate client` for one crate. Add your name to `authors`
  in `modules/<id>/module.toml`. Leave `kind` empty until the rules crate
  exports a mode. An unregistered scaffold is valid and invisible to players.
- `just module sync` regenerates the registries after registration changes.
  `just module sync --check` verifies the generated files without writing them.
  Let Cargo update `Cargo.lock` after adding a crate or changing dependencies.
- `just module check <id>` validates the named module and its save fixtures,
  runs Clippy and runs the tests for its crates. Save checks compare with `HEAD`
  by default. Use `--base <commit>` to include committed changes. Run
  `sync --check` separately to verify the generated registries.

For example, use `just module check dandan` after editing Dandân's rules crate.

## The API crates

- `vellum_module` exposes the static `Mode` descriptor, deck data and read-only
  card facts, and explicitly re-exports the card vocabulary and kernel format
  and setup types. It is independent of `vellum_rules` and the client.
- `vellum_module_client` exposes `ClientRegistration` and the view and message
  types for two table places. A seat badge can show commander damage. An object
  label can show the commander tax. Providers read the viewer's projection using
  its seat or object identity. The client owns table layout.
- The test-only crates `vellum_module_testing` and
  `vellum_module_client_testing` supply deterministic positions, viewer
  projections and English message formatting for in-memory tests.

### Registration and activation

Each module owns one directory. Use a stable lowercase ID shared by its
directory, manifest, descriptors, saves and messages. `constructed` and
`registry` are reserved. Keep `needs` empty and use stable IDs to refer to other
modes. Cross-module imports are forbidden.

A rules registration exports `MODES` with type `&[vellum_module::Mode]`, one
entry for each mode the module offers. The first mode's id is the module's id.
Each further id is the module's id, a hyphen and a suffix, such as
`commander-teams`, and `module.toml` lists those in `modes`, in the order of
`MODES`. The registry does not build when the two differ. A mode names itself
with `title`, its module's generated Fluent constructor, and each deck has its
own `title`. A client registration exports `REGISTRATION` with type
`vellum_module_client::ClientRegistration`. Its `modes` lists the mode ids it
serves, and is empty for the module's own id alone. The words it registers are
one set for the module, and the start menu needs them to show the mode titles.
The generator validates the manifest and rejects unsupported registrations and
collisions in normalized names and paths. The registries are sorted by ID and
honor declared target conditions. Keep the scaffold's generated Fluent build
scripts.

The installed app links the registries through `vellum_app` for desktop and
phone. It lists every installed mode in the start menu and resolves the
requested mode by ID. In `data/modules.json`, `main_menu` lists modes in menu
order, while `core` and `switched_off` list modules and cover all their modes.
The session and table get only the selected contributions. Core libraries,
tools, tests and benchmarks are independent of real mode crates and the
registries. Game state and search use the resulting position and format.

### Mode setup

Dandân uses shared zones and a free redraw and stays in the `Small` layout.
Commander owns its deck catalog, seat assignments and deck validation. Shared
zones and command-zone mechanics live in the engine. See
[Dandân's rules crate](../modules/dandan/rules/src/lib.rs) and
[Commander's client crate](../modules/commander/client/src/lib.rs) for shipped
registrations. Dandân's client crate registers only its words.

In `Mode::prepare`, use the restricted `Setup` handle in either layout.
`Setup::place` moves the first matching card from the top of a library.
`Setup::enter` performs entry through the rules so abilities can trigger. Use
`Setup::shuffle_library` for a shuffle and branch on the checked answer from
`Setup::choose`. The author owns the setup sequence. Test repeatability with the
same seed and answers. Setup ends before ordinary play and the replay records
the operations and answers.

The optional `Mode::policy` picks an index from `SetupQuestion::candidates` for
computer seats. Keep prompts and candidates safe for the choosing seat to see.
The first candidate is used when the policy is absent or the answer is invalid.
An empty candidate list fails setup.

### Text and saves

Put player-facing text in `words/en-US/`. The generated constructors return
typed module messages with a module ID, local key and arguments. Optional
translations live alongside English and fall back to it. Bundles load when their
messages are needed.

Historical replay readers preserve decklists and seats and recognize legacy mode
spellings such as `sharedDeck`. Keep small JSON samples in `saves/` with the
versions and saved-type sources declared in `saves/schema.toml`. Use
`just module freeze <id> <sample>` to preserve a sample of at most 256 KiB. Keep
earlier samples at their original paths with their original bytes. Changes to
saved types need a new sample and a focused decoder test. An incompatible change
also needs a new version and a migration.

## Building and landing a module

An isolated landing changes one module directory and can include generated
registry changes and the required lockfile changes. Introducing a new module
requires a core registration change. Ignite selects the isolated landing's
commit checks, changed-file formatting and source rules, `module:boundary`, and
the affected module roles' Clippy and tests. Use focused tests for deck
validation, save decoding, individual AI choices and table contributions where
applicable. Check any story references without replaying full games. These tests
use small inputs. A module edit does not need a full game, replay sweep, app
build or performance run.

The boundary verifies ownership, generated registry outputs, frozen saves and
dependency isolation. A body-only edit reuses the locked dependency facts. For
dependency inputs such as manifests, features or the lockfile, the boundary
compares the before and after resolved core units and graph, including host and
target units. An isolated new third-party dependency can land when it preserves
the core units. A cold tree may still need to build missing dependencies of the
selected crate.

A change that also edits core files takes the normal core gate because it can
change the API or build inputs shared by several modules. Clippy covers every
affected module with matching features. The gate runs tests for affected core
modules and for modules the change edits. An affected outside module that the
change leaves untouched runs its tests at the tip as `module-outside:<id>`. List
edited modules and the reason in an `Adapts-Modules` trailer. The trailer
explains the shared change and the core gate still applies.

`source:module-idle` checks the locked dependency paths to modules and
registries, declarations that keep setup and catalog data out of live games and
frames, and the `Small` layout assertions.

## Contributing a module

Project contributors commit in their Ignite tree and run `ignite land`. Outside
contributors run the local checks and open a pull request. The read-only GitHub
job runs `just module check --pull-request --base <base commit>`. It selects the
module from the diff and verifies generated outputs before compiling it.

Review the exact commit on GitHub before building outside code on a project
machine. After approval, run
`just module adopt <pull request number> <reviewed commit ID>` in a clean Ignite
ticket checkout. Adoption requires a single commit on a base already in the
checkout and preserves attribution. After landing, update the local staging ref
and run `just module adoption-link <reviewed commit ID> <landed commit ID>` to
get the link for the pull request.

### Changing the API

Propose a separate core change before the module that needs it. Describe the
missing operation, why the existing API cannot express it, and how the boundary
keeps its cost out of other games. When changing an existing API, adapt its
consumers in the same core change. Prefer explicit re-exports of existing
operations and restricted handles where an invariant needs one.

## Provisional surfaces

A separate rules facade, in-game hooks, add-ons and custom cards are
provisional. Custom screens, a canvas, additional table places, background
modules, a progress service, networking between modules and downloaded assets
are also provisional.
