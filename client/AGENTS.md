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
- `crates/vellum_desktop/` is the desktop host, which loads and swaps the
  `vellum_client` library. `crates/vellum_update/` verifies and stages releases,
  and `crates/vellum_telemetry/` sends diagnostics. The public installers are
  frozen: read `crates/vellum_setup/AGENTS.md` before you change or publish one.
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

The engine and client share the root Cargo workspace and build directory. Run
Cargo for the client from `client/`. Use `just client cargo check -p <crate>` to
type-check and `just client cargo-test -p <crate>` to run tests. The tests,
recorder and gate share Cargo's test profile. `just client cargo build` and
`cargo run` compile a separate profile.

Put integration tests in `tests/all/main.rs` with one module per file. Use
`app_client_tests` for tests of the assembled client and `vellum_inspect_tests`
for inspector tests. A crate whose library the test profile optimizes keeps its
integration tests in a `<crate>_tests` package compiled at opt-level 0, such as
`game_probe_tests`. Tests that launch the inspector binaries live in
`vellum_inspect/tests/process/`, where Cargo builds those binaries for them.
Tests that install a global allocator have their own binaries. Programs that
spread work over threads use `vellum_inspect::runner::threads` for the core
count Ignite granted.

`ignite test <check>` runs the `client-*` families; pick the smallest check.
`just client test` checks the corpus and standalone scenes in desktop and phone
windows (a name prefix picks one scene, `--phone-only` the phones). After
changing a rule in `client/crates/game_probe/src/agent/`, run
`ignite run -- just client rule-sample`. `just client record` builds the corpus
pack from `data/client/fixtures.json` and card spec moments, and
`just client corpus --sweep` finds signatures it lacks. `corpus.txt` omits
unread cards (the nightly sweep samples one in eight).
`ignite test client-completion --all` plays each moment. Run `client-clippy`
once, after your last edit.

For routine client edits, leave `client-phone-clippy` to the landing gate on
macOS or tip verification after a Linux landing. For a phone-specific lint or
compile failure you need to investigate, use `ignite test` on macOS with the
affected target, `client-phone-clippy:aarch64-apple-ios` or
`client-phone-clippy:aarch64-linux-android`. Each check compiles the client
library and its dependencies for that target.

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

Use `just ios-smoke` or `just android-smoke` for a headless replay with a
screenshot and frame log under `$VELLUM_CACHE/b3d/phone`. Their touch and
lifecycle options exercise host input and suspend or resume. iOS also plays a
seeded game against the AI with `--game legacy-jeskai-control` or
`--game forgetful-fish`. Android smoke has no Scryfall scans and fails if the
replay ends with missing glyphs. Install with `just ios-device --user-asked`
only when the user asks. Use `--iphone` or `--ipad` to select a paired device.
`just mobile-bugs` pulls smoke reports into the desktop bugs folder. Pass
`--device` to also pull reports from a paired iPhone.

## More than two players

The table has one `Region` per seat (`game_table/src/table/region.rs`, at most
six). A desktop grid (`anchored::Grid`, `profiles/grid.rs`) splits it into two
rows. The phone pager (`Layout::pager`) shows the viewer and one opponent chosen
from a badge strip. The `commander-pod-*` fixtures and `pager-*` stories cover
them.

## Multiplayer

The host's app runs the only engine; guests' apps show their seat's views and
send commands (`docs/engine-architecture.md` §19.2).

- Link: `engine/crates/vellum_link/` (frames, `Connection`, `Invite`,
  `MemoryLink`), `vellum_link_iroh/` (iroh), messages in
  `vellum_protocol/src/multiplayer.rs`.
- App: `crates/vellum_client/src/multiplayer/` (`host.rs` and `host/room.rs`;
  `guest.rs`, `Remote`), page in `app_screens/src/screens/start/multiplayer.rs`.
- `just mp-pair` plays a host and guest game over iroh on loopback (`--seed N`,
  `--commander`, `--dandan`).
- Tests, all offline: `multiplayer*.rs`, `rejoin.rs` and `recovery.rs` in
  `vellum_client/tests/all/`, and the `iroh` family. Test a change to how apps
  connect through the local relay `TestRelay` (`vellum_test_relay`), with no
  direct path: a direct path or `MemoryLink` hides relay faults (`ffi/relay_*`).

## Sizes on a phone

Everything a finger presses on a phone is at least 40 by 40 points on its own
(`checks.target_points` in `data/client/profiles/phone.json`). Collapse a group
that cannot all keep that size, such as a crowded row of permanents, into one
target that opens a browser of them all; never shrink them or count the ones
left out. The lands row may draw smaller cards. Tap a visible land to read it or
use it in an open prompt. Tap a pile in the row to open the row's viewer and
reach its covered cards. A card's press area adds up to 3 points
(`kit_scene::hit::PRESS_MARGIN`), so a 36-point card is pressed over 40.

## Graphics and frame budgets

[`lighting.json`](../data/client/lighting.json)'s `enhanced.mobile` profile uses
2× MSAA, 1024-pixel shadow maps, quarter-resolution bloom with five taps and 85%
3D scale. Flat UI renders at native resolution. Mobile `Automatic` probes this
profile at startup and drops to `Baseline` on serious or critical heat.

The `frames.jsonl` summary and PostHog's `frames_summary` and `game_finished`
events report p50, p95 and p99 for `client_ms` (client CPU work), `waited_ms`
(drawable wait), `encoded_ms` (encoding, submission and presentation on the CPU)
and `gpu_ms` (the sum of measured GPU pass durations). With GPU timestamp
samples, `gpu_passes_ms` maps each sampled pass to its p50 and p95.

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
feature it exercises. Use a card scenario for something the engine must play,
and a story for a client state you can supply directly.

The workspace and native hosts are under `client/`, the data and its
[guide](../data/client/AGENTS.md) under `data/client/`, the CLI in
`tools/src/vellum_tools/client/` and the Ignite adapter in
`tools/src/vellum_tools/ignite/client.py`.
