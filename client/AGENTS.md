# Working in the client

The client is Vellum's native client on desktop and phones. See
[the client](../docs/vellum-3d.md) for the frame contract, rendering and hosts.
See [the client architecture](../docs/vellum-3d-architecture.md) for the client
core's crate boundaries, arrangement, layout profiles and checks.

## Client core

- Toolkit crates provide geometry, text, frames, widgets, layout, motion,
  effects, hit testing and probes. Give them plain values and opaque IDs.
- Game crates adapt the protocol to the toolkit. They own table placement,
  script playback, the HUD and game probes.
- App crates supply the other screens and assemble the client. The host supplies
  time, input and assets. The renderer consumes the finished frame.
- `crates/vellum_desktop/` is the installed desktop host. It loads and swaps the
  `vellum_client` library.
- `crates/vellum_update/` verifies and stages releases, and
  `crates/vellum_telemetry/` queues and sends diagnostics.
- `crates/vellum_client/tests/folders/` holds frozen installations checked
  against the current client and session.

`just client map` lists the inventories. Give it a kind such as `crates`,
`features` or `containers` for names and source paths.
`just client map containers --full` shows where each profile's prompt tray is
laid out and which fitting policy it uses. `just client map data` lists the
shared timing file, and `just client new effect --help` shows how to register an
effect.

Read the guide in the crate you change. At the same level a crate may depend on
earlier crates in `levels.json`. Dependencies between levels point down. The
client core reads time and assets through its inputs. Given the same inputs it
draws the same frames, and an animation-only frame allocates nothing.

## Building and testing

The engine and the client are one Cargo workspace, whose manifest and lock file
are the repository's `Cargo.toml` and `Cargo.lock`. Run Cargo for the client
from inside `client/`. `client/.cargo/config.toml` puts the client's binaries in
`client/target` and its compiled units in the shared build directory `target/`
at the repository root, where the engine's builds put theirs, so the client's
build reuses every engine crate the engine's builds compiled. The client's
commands select only the client's packages (`workspace.CLIENT_SCOPE` in
`tools/src/vellum_tools/workspace.py`). Use `just client cargo check -p <crate>`
to type-check, and `just client cargo-test -p <crate>` to build and run a
crate's tests. Tests, the recorder and the gate share a build in Cargo's test
profile. Use these commands to reuse it. Avoid `just client cargo build` and
`cargo run`, which compile a separate profile.

Put integration tests in `tests/all/main.rs` with one module per file. Use
`app_client_tests` for tests of the assembled client and `vellum_inspect_tests`
for inspector tests. A crate whose library the test profile optimizes keeps its
integration tests in a `<crate>_tests` package compiled at opt-level 0, such as
`game_probe_tests`. Tests that launch the inspector binaries live in
`vellum_inspect/tests/process/`, where Cargo builds those binaries for them.
Tests that install a global allocator have their own binaries. Programs that
spread work over threads use `vellum_inspect::runner::threads` for the core
count Ignite granted.

`ignite test <check>` runs the `client-*` families in
`ignite/checks/client.toml`. Use the smallest check that observes the change.
`just client test` checks the corpus and standalone scenes in the desktop and
phone window matrices. Use a test name prefix for one scene or `--phone-only`
for only the phone windows. `just client record` builds the corpus pack from the
fixtures in `data/client/fixtures.json` and card spec moments.
`just client corpus --sweep` checks card spec moments for signatures the corpus
lacks. `ignite test client-completion --all` finishes the first decision of each
kind of card spec moment through the UI (`vellum --autoplay --scenario`).

## Language and test locales

The Gameplay settings' Language row selects a `Locale`; without a saved choice,
the host's supported system language supplies the default. The inspector's
`--locale en-US|doubled|japanese` selects English or a pseudo-locale for a
scene, and interface tests accept `/doubled` and `/japanese` suffixes. They are
not translations; see
[localization](../docs/vellum-3d-architecture.md#localization).

## Seeing the result

`just client` lists the commands. `just client <command> --help` gives their
options. Use `list` and `info` to find a recording and its moments, `tree` and
`diff` to inspect what the player sees, and `check` to check one scene on every
tick. `tree` prints locators you can pass to `explain` or use in `--do` actions.
The [client skill](../.agents/skills/client/SKILL.md) shows how to read their
output.

For a change in how something looks, open the picture from
`just client png --scale 2` or a film. Record its path and what you saw. Use
`just smoke` for windowless desktop startup, `just bundle` to package a desktop
release. Use `just client live` or `vl console` with debug or release desktop
apps. `just crash-check` crashes the release app and checks its Sentry event; it
needs `sentry-cli` and `sentry_*` secrets, and is run by hand.

For phone host changes, `just ios-smoke` and `just android-smoke` replay a
recording headlessly and save a screenshot and frame log under
`$VELLUM_CACHE/b3d/phone`. Use the documented touch and lifecycle options for
host input and suspend or resume, and
`just ios-smoke --game legacy-jeskai-control` or `--game forgetful-fish` to play
a whole seeded game of that deck against the AI. The Android smoke's cards show
Vellum's frame without scans, because the emulator cannot reach Scryfall, and it
fails when the text still lacks glyphs after the recording ends. Install on a
paired iPhone or iPad with `just ios-device --user-asked` only when the user
asks. When both are paired, `--iphone` or `--ipad` picks the target; without
either, the first paired device that `devicectl` lists gets it.
`just mobile-bugs` pulls the bug reports the phone smokes saved into the
desktop's bugs folder, and `--device` also pulls from a paired iPhone.

## More than two players

The table has one `Region` per seat (`game_table/src/table/region.rs`, at most
six). A desktop grid (`anchored::Grid`, `profiles/grid.rs`) splits it into two
rows. The phone pager (`Layout::pager`) shows the viewer and one opponent chosen
from a badge strip. The `commander-pod-*` fixtures and `pager-*` stories cover
them.

## Multiplayer

A game can have several human players, each in their own app. The host's app
runs the only engine; guests' apps show the views for their seats and send
commands (`docs/engine-architecture.md` §19.2).

- `engine/crates/vellum_link/` is the transport-independent link: frames,
  `Connection` (threads, heartbeats), `Invite` (the `vellum://` code) and
  `MemoryLink` for tests. `engine/crates/vellum_link_iroh/` is the iroh
  transport, compiled only there and in the client crates that ship it.
- `engine/crates/vellum_protocol/src/multiplayer.rs` holds the messages
  (`Message`, `RoomView`, `SeatCommand`, `SeatReply`).
- `crates/vellum_client/src/multiplayer/host.rs` and `host/room.rs` are the
  host's room and guest links, `guest.rs` is `Remote`, the guest's session, and
  `mod.rs` routes commands between them and `Live`.
- `crates/app_screens/src/screens/start/multiplayer.rs` is the Multiplayer page.
- `just mp-pair` plays one whole game between a windowless host app and guest
  app over iroh on loopback and prints the winner (`--seed N`, `--commander`,
  `--dandan`). It runs the game of `tests/all/pair.rs`.
- Tests: `tests/all/multiplayer.rs`, `multiplayer_host.rs`,
  `multiplayer_guest.rs` and `rejoin.rs` in `vellum_client` run with the other
  client tests, and include the iroh tests on loopback with relays off. The
  `iroh` family (`ignite/checks/rest.toml`) builds and tests `vellum_link_iroh`
  alone. Tests never touch the internet; the one test that dials n0's relays is
  ignored.

## Sizes on a phone

Everything a finger presses on a phone is at least 40 by 40 points on its own
(`checks.target_points` in `data/client/profiles/phone.json`). Collapse a group
that cannot all keep that size, such as a crowded row of permanents, into one
target that opens a browser of them all; never shrink them or count the ones
left out. Lands rows may draw lands smaller: pressing one reads it, and a prompt
that marks a land shows a button opening the row's viewer, where it is pressed
(`game_hud/src/prompts/bar/lands.rs`). A card's press area adds up to 3 points
(`kit_scene::hit::PRESS_MARGIN`), so a 36-point card is pressed over 40.

## Frame budgets

`just client gate` checks native work against per-board budgets. `--counts`
checks Callgrind instruction counts and `--gpu` checks shading and draw work.
Every budget has a reason in [`budgets.json`](../data/client/budgets.json). An
animation-only frame has a zero-allocation limit. Each machine's instruction
limits, startup included, are its profile in `frame-calibration.json`; a cloud
container shares Cygnus's Linux profile and counts the same. `just client trend`
shows the saved measurements of gated boards from verified tips. The trend flags
a rise over 5% between measurements or over 10% within seven days.

## Where a change goes

Start with `just client new` for the available scaffolds and
`just client new <kind> --help` for the recipe. Keep a story beside the crate or
feature it exercises. The `guides` source check limits this guide to 150 lines
and each crate guide to 60. Use a card scenario for something the engine must
play, and a story for a client state you can supply directly.

The workspace and native hosts are under `client/`. The data and its
[guide](../data/client/AGENTS.md) are under `data/client/`. The CLI is in
`tools/src/vellum_tools/client/`. The Ignite adapter is
`tools/src/vellum_tools/ignite/client.py`.
