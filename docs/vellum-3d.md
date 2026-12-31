# Vellum 3D

Vellum 3D is Vellum's native Rust client on macOS, Windows, iOS and Android. It
draws the game with a GPU and uses Vellum's session and rules engine.

[Vellum 3D architecture](vellum-3d-architecture.md) describes the client core's
crate boundaries, scene tree, layout profiles, arrangement, features and checks.
This document describes what the client draws, the frame it hands to the
renderer and how the hosts run it. Start with the
[workspace guide](../client/AGENTS.md) for build and test commands.

The requirements, in priority order:

1. Smooth animation and low memory use on the target floor, including crowded
   boards and play against a searching AI.
2. Terminal tools for agents to drive, inspect and check the client.
3. Deterministic measurements of the work each frame takes.
4. Fast, deterministic interface checks of layout and motion.
5. Native iOS and Android apps.
6. Layout and text APIs that work across window sizes.
7. Spatial motion, shadows and lighting within the frame budget.

See [supported hardware](#supported-hardware) for the desktop floor.
[Performance gates](#performance-gates) use work counts as proxies for device
performance.

## Decisions

- **C1. The session supplies script timing.** Every host plays the timing in the
  script.
- **C2. The performance floor is 2015-class hardware.**
- **C3. Screens use a retained tree of named elements with flexbox and grid.**
  A10 extends the tree to the table and adds relations between its nodes.
  [The scene](vellum-3d-architecture.md#the-scene-one-tree) describes the shared
  contract.
- **C4. The table is a 3D scene with a fixed camera orientation per profile.**
  Prompts, menus and text can be drawn flat over the scene.
- **C5. Interface checks read frame records.** The app and picture tools use the
  same renderer.
- **C6. A card face is composed into one texture per size.** Board-size faces
  serve the table, and a bounded cache holds the full-size faces being read.
- **C7. The desktop uses `winit`.** Swift and Kotlin hosts own phone input,
  display pacing and platform services.
- **C8. Baseline and Enhanced differ in shading.** The tier can step down during
  play without changing layout or motion.
- **C9. Search can use every core.** The frame thread has higher scheduling
  priority where the platform permits it.
- **C10. The gate holds the worst single frame and the total.** A5 amends the
  gate to use per-board budgets and record a trend.
  [Checks](vellum-3d-architecture.md#checks) describes both.
- **C12. Vellum owns its presentation code over `wgpu`, `taffy` and `parley`.**
  This keeps the work of an animation frame under Vellum's control.
- **C13. GPU gates count work.** When actual device performance disagrees with a
  proxy, the device result governs.
- **C14. Run the interface checks before landing.** A6 amends which cases run
  there. The landing suite uses distinct recordings and authored scenes.
  [Checks](vellum-3d-architecture.md#checks) describes corpus selection.
- **C15. Prefer settings that sustain smooth animation.** On macOS the app's
  fullscreen mode is a composed window over the display.
- **C16. Agents can measure frame delivery with scripted input, controlled load
  and frame logs.**
- **C17. Vellum 3D has its own landing checks, and shares one Cargo workspace
  with the engine.** Both sides' builds write their compiled units to one build
  directory, so the client never compiles an engine crate the engine's builds
  already compiled.
- **C18. Prefer a steady frame cadence.** Ask for the highest supported refresh
  rate, then reduce shading or presentation rate when needed.

## Menus

A fresh launch opens Home, the main menu card. Home lists **Continue** (only
when an unfinished game is saved), **Single Player**, **Multiplayer**,
**Settings** and **About**. On a desktop host, **Quit Game** sits apart from the
card in the upper-right corner. A launch that resumes a game (after a crash, a
lost graphics device, or on a phone) waits for the game's board and goes
straight to play, and the saved menu route does not apply.

- **Single Player** lists Draft and the formats. A format opens its setup:
  decks, the AI's effort, and under Advanced the seed and Fair deal. Draft has
  no game yet and says so. Starting a game while one is in progress asks first,
  and **Return to Game** is the focused, safe answer to **Concede & Start**.
- **Multiplayer** holds Rejoin and Resume (when a hosted game can return), Host
  Game, Join with an invite code, and the player's name. Host Game picks the
  format, the seats and the host's deck, then opens the room that the host and
  each guest see.
- **Settings** is one scrolling card: Gameplay, Graphics, Accessibility, Audio,
  Language & Privacy and Input.
- **About** shows the version, credits and licenses. Its wrench button opens
  Developer Tools, which opens the Gallery of stories and, when the app has
  recordings, Testing (scenarios, replay and playground examples).

Back returns to the page that opened the current one, with focus on the control
that opened it and the scroll position it had. The routes are the `Page` values
in `app_screens/src/screens/start/menu.rs`; `data/client/screens.json` names the
screens a page can open.

During play the gear on a desktop and the Menu button on a phone open the
[game menu](amethyst/README.md#the-game): Return to Game, Settings, Log and
Report bug (on a compact window), and Concede, which asks once. Settings is the
same card as the main menu's. Cmd+B or Ctrl+B opens the bug report from either.

The [Amethyst reference](amethyst/README.md) covers the card, lighting and
input. Inspect Home with `just client tree screen/start --at end`. Use
`just client png screen/settings --at end --tier enhanced --scale 2` to see
Settings on the same card.

## The frame

`Client::handle` consumes input, `Client::prepare` prepares work for the frame,
and `Client::frame` fills a reusable `kit_frame::Frame` at the time the host
supplies. The frame has two main outputs.

- **Resolved elements** give each named thing its stable ID, parent, role, state
  and projected geometry in logical points. The tree printout, locators, hit
  testing and interface checks use these records.
- **Draw records** give the renderer transforms, materials, textures and
  per-instance parameters in paint order. Each `Draw` is an 80-byte record laid
  out as the renderer's instance buffer expects. Clip rectangles and paints that
  need more space live in separate frame tables. The renderer batches adjacent
  records with compatible state without changing their order.

The client core owns what is visible and where it goes. The renderer owns how to
shade it. The frame also carries sound cues, text line boxes, work counters and
draw load. The counters report preparation work as well as the work of drawing
each tick.

**Opaque first, nearest first.** The table and opaque cards can write depth
before distant fragments are shaded. Translucent records follow in ordered
bands. A card's marks are depth-tested with the table so a closer card can hide
them. The flat layer is drawn over the table using its own clipping and paint
order. A shake effect offsets the rendered table without changing hit geometry
or moving the flat layer.

### Drawing only when something changes

`Client::wake` reports that work is due now, at a future deadline, or on the
next input. Hosts use this to avoid rendering a static table. An input, session
update or asset completion can wake the host. Hosts drain the client's requests
after preparing and drawing the frame.

`Client::display_wake` also accounts for the visible menu’s lighting and
particles. Their motion can request a frame while the script is at rest. A
hidden or inactive menu stops requesting ambient frames. Reduce Motion keeps the
focus and selection marks visible without continuous animation.

### FPS monitor

Settings can turn on a panel at the top left. It updates about twice a second.
The large number counts frames submitted in the last sample. The one-minute low
shows the rate implied by the longest gap between submissions, so a single
stutter remains visible after FPS recovers. The readout sits beside the desktop
log button and reserves a single row above the table in compact windows. With
the monitor enabled, the host also draws when the scene is still. Turning it off
restores on-demand drawing.

The target is the rate Vellum requests. On macOS, the link reading is the
cadence Core Animation reports, which can change independently of the request.
The current FPS is colored relative to the lower of those rates when both are
available. The link reading describes callback timing. FPS describes frame
submissions.

## Determinism

The same initial state, timed input stream and assets produce the same frame
records. The client core reads no clock, file, thread or system font. The host
supplies time, input and asset results. Runtime tuning is loaded outside the
core and passed in as data.
[Data and reload](vellum-3d-architecture.md#data-and-reload) describes that
boundary.

The core samples tracks at the requested time. A frame that only animates reuses
its storage. The preparation path can do work such as compiling beats, placing
objects, shaping text or laying out a changed feature. Fixed ordering and seeded
particle motion make the output reproducible. Playback tests own the clock and
can stop between any two inputs.

A frame is also a function of its time and the inputs alone, however often the
host drew before it: a host that skips frames sees what one that draws every
display refresh sees, provided it draws again at the same time while
`Client::settling` says so. The client says so when drawing changed something an
earlier part of the frame read: a script ended or began, or an arrow, mark or
revealed card opened or ended (the step row, the prompt and the revealed cards'
pill read the table before it is drawn), or the hover, the inspector or a pile
count changed with what the frame drew under the pointer. The replay driver
(`Page::render`) draws again so. A script compiled over frames compiles its
steps by the time on its clock, never by the number of frames drawn. The
interface check pass relies on all this: it draws only at its check times, once
each, and `drawing_rate_differences_*` in `vellum_inspect_tests` holds the
property on a few recordings.

The play-through before that pass, which finds the check times, reads no frame.
While a segment, streak, effect, notice or fade is under way it skips to the
first tick at which the table may rest (`Client::busy_until`), but never past
the end of the script or its next change to what the table and HUD show, because
the first frame that finds one can start a motion: a badge fades in, or a prompt
marks its cards. A script step that changes something new for the HUD to animate
adds its time to `Show::busy_until`.

A view that arrives during a script queues behind it. If the window changes
during playback, the client recomputes the resting layout and preserves
continuity into the new poses.

### Motion the pointer drives

A hand card can lift toward the pointer, but the hit test still uses its place
in the fan so it does not lose the hover that raised it. A held card follows the
pointer, with a lean driven by the gesture. A release resolves the gesture
through the same client routing as other inputs. The touch hosts track one
active finger at a time.

## Hosts

- **Installed desktop.** `vellum_desktop` owns the `winit` window, input, frame
  scheduling and platform requests such as clipboard access. It loads
  `vellum_client` as a dynamic library. The library owns the session, renderer,
  settings, audio and updater. It reads the card store and audio from the loaded
  version's folder. On macOS the host passes its `CAMetalLayer` to each library
  so the same layer can survive a swap.

- **Developer desktop.** `just client app` uses the statically linked `vellum`
  binary, which uses `vellum_host`'s winit host when windowed. Both desktop
  hosts use a display link on macOS and a composed window for fullscreen.
  Display changes update the rendering surface and the client's logical size and
  scale.

- **Network clients.** Every client that reaches the network is registered by
  name, with its connect, read and total time limits, in `vellum_net::CLIENTS`:
  `images`, `updates`, `telemetry` and `multiplayer`. The `multiplayer` client
  is the iroh link between a host's app and a guest's (`vellum_link_iroh`),
  which dials through one of n0's relays until the two apps can reach each other
  directly, and the connection is encrypted and authenticated with both apps'
  keys. Its limits cover the dial and the handshake, and once a link is up the
  game's own heartbeats (`vellum_link::PING_INTERVAL`) detect a lost peer.
  `registered_services_report_connection_failure` drives each client against a
  closed loopback port. The Multiplayer page is on the start screen; the code
  map and test families are in
  [the client guide](../client/AGENTS.md#multiplayer).

- **Controllers (desktop only).** On macOS, Windows and Linux, each desktop host
  reads controllers on a dedicated thread via `gilrs`. The host translates d-pad
  presses and left-stick deflections into direction events using the dead zone,
  hysteresis and repeat timing from `data/client/input.json`. It turns
  right-stick deflections into scroll events, and forwards raw button events
  (`PadEvent`) to the client, which maps them through the player's bindings.
  Disconnecting a controller or losing window focus releases any held inputs
  while leaving a picked-up object picked up so play can continue with keyboard
  or mouse.

- **Linux.** The desktop host runs on x86_64 under X11 and Wayland. Its
  clipboard uses `arboard` with Wayland data-control support, so copy and paste
  work on a Wayland session without XWayland. It reads the reduce-motion
  preference from GNOME's `org.gnome.desktop.interface enable-animations` by
  running `gsettings` on a thread, at start and whenever the window gains focus,
  and tells the library with `UserEvent::ReduceMotion`; a missing or failing
  `gsettings` leaves the setting unchanged. The Debian package installs a system
  menu entry for `/usr/bin/vellum`. On a desktop start the library also writes a
  per-user entry for the running host in
  `$XDG_DATA_HOME/applications/com.playvellum.desktop` and a 256-pixel icon
  (`client/crates/vellum_client/src/launcher.rs`) when they are missing or the
  host's path changed.

- **iOS.** The Swift host owns its Metal view, `CADisplayLink`, touches and
  native platform requests.

- **Android.** The Kotlin host owns the `SurfaceView`, `Choreographer`, touches
  and activity lifecycle. It stops frame callbacks on pause and reconnects the
  surface when Android recreates it.

- **Windowless.** Text inspection can drive the client without a GPU. Offscreen
  capture uses the renderer and the asset path used by the app.

`just dev` runs the developer app. `just bundle` packages the installed app, and
`just smoke` checks desktop startup without opening a window.

The phone projects live in `ios/` and `android/` under
`client/crates/vellum_client/`. Both use the app identifier `com.playvellum`.
The Android project includes the Gradle wrapper. Use `just ios` and
`just android` to launch in a simulator or emulator. `just client ios-build` and
`just client android-build` build packages without launching them. For Android
builds on Windows, set `JAVA_HOME` to JDK 21 and install the Android
command-line tools under `%LOCALAPPDATA%\Android\sdk\cmdline-tools\latest` or
the equivalent under `ANDROID_HOME` before running `just mobile-setup`.

The installed desktop host and phone hosts use the C interface in
[`vellum_client.h`](../client/crates/vellum_client/include/vellum_client.h). It
carries surfaces, logical size and safe insets, time, input and lifecycle
events. Hosts poll for platform requests. On phones these include text input,
haptics, opening links and sharing files. A phone uses a native text field over
the focused element so the platform can supply the keyboard and text editing.

Frame pacing compares presentation gaps with the rate the host asked for
(`client/crates/vellum_host/src/rate.rs`). A late frame counts toward a step
down only when drawing explains it: the frame before it spent more than half the
interval between the start of its tick and the return of its present call,
including the wait for a drawable. A late tick after a short frame never steps
down, because a lower rate does not help it. Nor does a wait for a drawable when
the frame's own work had room and the GPU's last sampled main pass fit the whole
interval: the window server was holding presentation to a lower cadence, which
macOS does for a second or so at a time on a 120 Hz display, and a step down
would only keep the app at 60 Hz for 600 frames after the hold ended. The GPU
gets the whole interval, not half, because it draws one frame while the CPU
prepares the next. Both desktop hosts, the winit host and the native surface
host that the installed app uses, sample the main pass where the device has
timestamp queries. A host with no GPU samples counts every long wait as
explained, so it drops the tier whenever the window server holds it to 60 Hz.
When 60 of the last 240 animation frames were explained misses, the rate steps
down to the next divisor of the display rate. Automatic graphics mode first
switches to Baseline instead, but only when 60 of those misses waited on the GPU
while the frame's own work had room: the tier changes what the GPU draws, so a
burst of slow encoding, such as a screen uploading many card images at once,
steps the rate down for a while and keeps Enhanced. The rate steps back up after
a run of 600 frames in which at most 30 were late or had too much work for the
higher rate. A step down within 600 frames of a step up doubles the run the next
step up needs. The thresholds are in `data/client/frame-rate.json`. The frame
log records the selected rate and tier alongside the presentation gaps.

**Low memory.** The client drops the full-size face cache and the renderer
releases its full-size texture array. Board-size faces can still be drawn, and
the array is recreated when a full-size face is uploaded again.

## Updates

### Host interface

The installed desktop host calls `vellum_interface_version` before resolving the
rest of the library's functions. It returns the major in the upper 16 bits and
the minor in the lower 16 bits. The host requires a matching major and accepts
higher or lower minors. Each minor can add functions, constants and
`VellumConfig` fields, and the host checks whether those symbols are present
before using them. Changing fixed structure layouts or existing function
signatures, or removing functions, requires a new major. `VellumConfig` grows
only at its end. Its `size` tells the library how much it can read, and absent
trailing fields read as zero. Minor 7 adds physical key codes (`VELLUM_KEY_*` as
USB HID usages), pinch and rotate phases, the mouse's back and forward buttons,
dropped files, and the set-cursor, attention and window title requests. Minor 9
adds `vellum_check_resume`, which the host calls in the child process it starts
for `--check-resume`. A library relies on a host to carry out a request kind or
call an optional function added in minor 7 only when `host_interface` is at
least `2 << 16 | 7`; below that it does not. Since minor 6 the host gives its
own interface version and commit in `host_interface` and `host_commit`, so a
library can tell which functions and requests the host it runs in supports; a
library reads 0 and NULL from an older host. The host also gives
`launch_wait_ms`, the time from the kernel creating the process to its `main`
(on macOS this includes Gatekeeper's checks on a first launch), and `host_ms`,
the time from `main` to starting the library, for the first client of a launch
only. The library writes both with the first frame in its log and in
`app_started`.

A library update never changes the installed host, and a host replaced by the
library (see [Replacing the host](#replacing-the-host)) takes effect only at the
next launch, so major 2 is meant to last as long as those hosts are installed.
If a later major is ever needed, its builds are published to a channel file of
their own (see [Signed manifests](#signed-manifests)), so that a major-2 host
keeps receiving major-2 builds. Only the C interface crosses between host and
library. Each side owns its Rust values, allocations and statics. The library
catches panics at the boundary and marks the client as failed.

### Versions on disk

The per-user data folder holds `update/` except on new Linux launcher installs,
where it lives beside the executable. Each `versions/<sha>/` directory holds a
library, its assets, `manifest.json` and `manifest.sig`. The updater assembles
it from files in `store/<sha256>` and can resume partial downloads in
`staging/<sha256>.part`. The host and library share `vellum_update` for the disk
format, verification, and first-launch bootstrap downloads.

`current.json` records `current`, `previous`, the `pending` trial, the `bad`
list, the release `serial` and the update `channel`. It also records the latest
`accepted` manifest so the updater can resume its download and refuse older
releases even after a fallback. Writers take a shared writer lock, replace the
file atomically and preserve fields they do not recognize. The macOS disk image
carries the host. The Windows installer and the Linux launcher carry neither the
host nor the game, and download both (`vellum_update::setup`). When no usable
local version or bundled seed exists, the desktop host fetches the latest signed
game release from the channel via `vellum_update::bootstrap` with a progress
window before loading the library. If a packaged seed is present (such as in
older installs or test builds), the host can still fall back to it. When the
`accepted` version is newer, complete on disk and not bad, but an earlier run
never swapped to it (the player was in a game or quit first), the launch runs it
on trial as `pending` in place of `current`, exactly as a swap would. If it
cannot be loaded it is marked bad and the launch runs `current`.

### The Windows installer window

`VellumSetup.exe` (`client/crates/vellum_setup/`) opens one window and does
everything behind it: it downloads the host into the user's `Programs\Vellum`
folder, downloads the game, starts the installed host and closes once the game's
own window is on screen. Running it again installs the newest release over the
old one, which also repairs damaged files and clears the record of versions that
crashed. It asks the player to quit Vellum first if it is open. `/silent`
installs without a window and does not start the game. The window is centered on
the main display, has no title bar and can be dragged from anywhere. A failure
is shown in it with Retry, which resumes the files that had partly arrived. The
installed host opens the same window when it finds no usable game version.

The window is drawn in software, because no graphics driver has been tried yet.
The crate's tests draw it on every system, and
`VELLUM_SETUP_FRAMES=<folder> cargo test -p vellum_setup` run from `client/`
also saves its moments as PNG files. With `VELLUM_NO_DIALOG` set, the installer
opens no window and waits for the host it starts.

The public installer is meant never to change, because download checks trust a
file they have seen for longer. `client/crates/vellum_setup/AGENTS.md` lists
what published installers rely on and when one may be replaced.

### Linux package and user installation

The x86-64 `.deb` installs the root-owned launcher (`vellum_linux_launcher`) at
`/usr/bin/vellum`, the menu entry at `/usr/share/applications/vellum.desktop`,
the icon at `/usr/share/icons/hicolor/256x256/apps/vellum.png` and the license
notices at `/usr/share/doc/vellum/copyright`. The release build writes the
notices from the license files of the fonts and crates in the launcher, and
stops if a crate has none. Install a newer `.deb` to update those system files.

On first launch, the launcher offers `~/Games/Vellum`. The player can type a
path or choose a folder with Browse (Zenity or KDialog), including a writable
folder on another drive. The launcher verifies the signed public release and
installs `vellum_desktop`, `host-version.json` and `update/` in that folder. It
saves the chosen absolute path as `install_dir` in
`$XDG_CONFIG_HOME/com.playvellum/launcher.json`, with
`~/.config/com.playvellum/launcher.json` as the fallback.

The installer sets `local_updates` in `host-version.json`. The host and library
then find game versions, assets and subsequent downloads under `update/` beside
the executable, even when the player launches it directly. Player data stays in
the per-user data directory. Older installs and unpacked archives without this
flag still use the per-user update folder. Running `vellum --reinstall` offers
the saved location and installs the game there or in a new location.

### Uninstalling from About

Desktop hosts from interface 2.19 accept an uninstall request after the player
confirms it in About. Cancel returns to About. The host closes the game and
checks for another running profile before removing files. On macOS this uses the
same uninstaller as the application menu and deletes local player data. Windows
uses the uninstaller registered with Windows Apps, which also refuses while
Vellum is running and also deletes the downloaded game versions in `update/`.
Windows and Linux keep player data.

On Linux the host removes the running installation and its updates. If the
launcher points to this installation, Vellum asks for administrator approval
through `pkexec` to remove the system package before deleting local files. A
standalone installation removes its own desktop entry. The host leaves unrelated
files in the chosen directory alone.

### Signed manifests

The library polls at startup and every 5 minutes when built with an update
origin and verification keys. It fetches the manifest of its interface major and
its detached `.sig` over HTTPS: `/channel/<channel>/<platform>.json` for major 2
and `/channel/<channel>/<platform>-interface<major>.json` for any later major.
When the running version lists a different file at the same path and the store
holds it, the updater first fetches a patch from that file (the base),
`/files/<sha256>.from-<base sha256>`: a zstd frame that uses the base as a raw
content prefix, as `zstd --patch-from` makes. Otherwise, or when the patch is
missing or does not decode to the manifest's size and SHA-256, it fetches the
file's zstd-compressed copy from `/files/<sha256>.zst` and decodes it, and last
it fetches the file itself from `/files/<sha256>`. The publisher uploads a copy
only when it is at least 5% smaller, so audio has none, and it marks each file's
manifest entry with `"zst": true` or `"zst": false`. The updater asks for the
copy unless the entry says `false`, so a manifest from before the mark behaves
as it did. The updater and the first-launch bootstrapper download up to four
files at once (`PARALLEL`), because a version's download time goes to round
trips. The publisher makes patches for files of at least 64 KiB against the
three newest previous releases. It keeps their manifests at
`/manifests/<platform>/<serial>.json` and uploads a patch only when it is
smaller than the copy. Between two Windows builds five commits apart, the game
library's patch was 3.9 MB, its copy 25.4 MB and the file 89 MB. Decoding a
patch holds the base and the new file in memory, about 300 MB for half a second
for the library. The manifest does not list patches. The default channel is
`public`, and `current.json` can select `canary`. The manifest gives the build
commit, release serial, platform, interface and save format, revoked commits,
and each file's relative path, size, SHA-256, group and, optionally, whether it
has a compressed copy. The updater verifies the Ed25519 minisign signature
against the compiled key whose id the signature names, and checks the file sizes
and hashes. Two keys are compiled in (`RELEASE_PUBLIC_KEYS`): the one
`just publish` signs with, and a backup whose secret is kept offline, never on a
build machine. If the first key is lost or leaks, releases are signed with the
backup, and installed hosts still accept them. A key is never removed from the
list while an installed build trusts only that key. Base files must be ready
before a swap. Optional language assets can arrive later. A rollback uses a
higher release serial naming an older commit. Before loading any downloaded
library, the host independently verifies the signature, platform, interface
major, directory commit, base files and path containment.

### Swapping and recovery

The library requests `SWAP` for a ready version on Home, Single Player, a
format's setup, Multiplayer, Host Game, About or Developer Tools (the routes
that `PAGES` in `client/menu/handoff.rs` can restore). The client waits for a
frame with no game in progress, pending quit, deal, sheet, open menu or
dropdown, active edit, held press or scrolling. The menu's ambient light and
particles never make it busy. While a download is on its way the card shows
"Updating", and after the swap it shows "Updated to v<serial>" for ten seconds.
The handoff carries the page, the Advanced disclosure, the game setup and the
focused control with its scroll position. Editor contents, table names and
invite codes stay out of it. A resumed game takes precedence over the saved menu
route.

During an engine game against the AI, the library also swaps at the beginning of
a turn, once the new version has shown that it resumes the game exactly as it
was played. At the first frame of each new turn at which the player is deciding,
it copies the game's save to `update/check/save.json` and starts the host as
`--check-resume <copy> <data folder> <version folder>`. The host validates and
loads that version's library, as for any version it runs, and calls
`vellum_check_resume`, which replays the copy with no rebuild from a turn's
beginning and writes nothing. When the check passes, the library asks for the
swap at a frame of the same turn at which the player is deciding and the save is
still byte for byte the copy. The new library then resumes the game from its
save, as after a launch. A version whose save format differs from the running
one's is never swapped to in a game, so that the version the host falls back to
can still resume it. A version whose check fails, or takes more than a minute,
waits for the start screen or the next launch. The library starts the check only
in a host of interface 2.13 or later. Because a prepared replacement resumes the
newest save as soon as it starts, the host does not prepare one for a swap asked
for while Start is not ready: it closes the running client first and loads the
new library on the display thread, as it does for libraries older than 2.12.

From interface 2.12, a worker records the trial as `pending`, verifies and loads
the download, and draws to a private texture to warm the renderer. The running
client keeps drawing and accepting input. Once Start is safe again, the display
thread releases the old presentation surface, attaches the replacement to the
same native window and passes it the latest handoff. It switches wake
generations and asks for a presentation immediately. A worker closes the retired
client. If preparation fails, the old client keeps the window. Older libraries
still start on the display thread.

The handoff names a function in the old library that the replacement calls to
stop the old music just before its own music starts. This works whether the old
client has finished closing or is still running. If no call comes, the music
fades out ten seconds after close. The trial's ten seconds start at the first
frame call that put a frame on screen, which the host learns by comparing
`vellum_client_frames_shown` before and after each frame call, and it times the
frame by reading its clock after the call. Calls that drew nothing or whose
present was skipped neither start nor end the trial, but a failed status after
any call ends it. With a library older than interface 2.5, which lacks that
function, every frame call counts as drawn. After ten seconds of drawing without
failure, it makes the trial version `current`, records the old version as
`previous` if eligible, and clears `pending`. The host keeps every library it
has used mapped until the process exits. `RELOAD` after GPU loss restarts the
running library so the game can resume from its saved replay.

The handoff is a UTF-8 JSON object from `vellum_client_handoff`. The host passes
the bytes unchanged to `vellum_client_activate` or, for a serial start, in
`VellumConfig`. It carries screen and Start form state, keyboard focus, graphics
tier, and the music track and position. Readers ignore unknown fields and use
defaults for absent fields.

If a trial fails to load, start or draw, the host adds the target to `bad`,
clears `pending` and tries the prior running version, then the recorded
`previous` version, then the seed. The next launch treats a leftover `pending`
as a failed trial. The launch guard separately records early unclean exits in
`launches.json`. After three consecutive unclean exits in the first minute of
launch, it tries `previous` if usable, and after six it uses the seed. A clean
quit or surviving the first minute resets this count. Locally bad or revoked
commits are skipped, with the installed seed available as the last resort. Older
libraries leave saves from newer formats on disk.

### Replacing the host

A manifest can offer a desktop host for existing installations. Its optional
`host` field gives the offered host's serial, commit and interface, and its
files of group `host` are the host's files under `host/`. The running host's
serial is the one its `seed/manifest.json` or `host-version.json` names, or the
one `update/host.json` records when the library installed this executable
earlier (a Windows or Linux replacement changes only the executable). After each
poll, the library downloads the host files into the store when the offered
serial is higher, the interface major is its own, the folder holding the host is
writable and, on macOS, the app is not translocated. At the same idle moments
that allow a swap, it installs them, to take effect at the next launch. On Linux
it renames a flushed `vellum_desktop.new` over the host in the user-writable
installation directory. On Windows it renames the running `Vellum.exe` to
`Vellum.exe.old` and puts the new one in its place. On macOS it assembles
`Vellum.app.new` beside the bundle, checks it with
`codesign --verify --deep --strict` and swaps the two by renaming, keeping
`Vellum.app.old`. The next start deletes the `.old` copy. A failed install
leaves the old host in place, sends one `host_replace_failed` telemetry event
per run, and is tried again after the next poll. The library never asks the
player to restart.

An installed host must be able to start and load the library before the updater
can replace that host. These formats are frozen, and
`the_host_frozen_formats_are_pinned`
(`client/crates/vellum_update/src/manifest.rs`) fails if one changes: manifest
format 1 (a host refuses any other), `current.json` format 1 (a host that reads
a higher one runs the seed forever), the 1 MiB manifest size limit, and the
layout of the `update/` folder. Changing one needs a new installer for every
player.

The Windows installer and the Linux launcher read a manifest of their own,
`channel/<channel>/<platform>-setup.json`. The publisher makes it a copy of the
newest interface major's manifest whenever that offers a host, so one published
installer installs every later major. An installer takes the host and the game
from that one manifest, checks that both have the same major, and puts the host
in place last.

### Loading a downloaded library

A test kit ran on a macOS user account that had never run the app, with the
network off (name resolution failed). Two hosts, both signed with the Developer
ID Application identity and the hardened runtime, were tried: `host-strict` with
no entitlements and `host-dlv` with
`com.apple.security.cs.disable-library-validation`. Each called `dlopen` on
three libraries: one signed with the host's Team ID and notarized, one signed
with the host's Team ID but not notarized, and one signed ad hoc. Each library
was loaded from a file the host had just written itself (`plain`) and from a
copy of that file with a quarantine attribute added (`quarantined`).

| Library                     | Mode          | `host-strict`                                                            | `host-dlv`                                 |
| --------------------------- | ------------- | ------------------------------------------------------------------------ | ------------------------------------------ |
| Same Team ID, notarized     | `plain`       | loaded                                                                   | loaded                                     |
| Same Team ID, notarized     | `quarantined` | loaded                                                                   | loaded                                     |
| Same Team ID, not notarized | `plain`       | loaded                                                                   | loaded                                     |
| Same Team ID, not notarized | `quarantined` | `library load disallowed by system policy`                               | `library load disallowed by system policy` |
| Ad hoc signed               | `plain`       | `mapping process and mapped file (non-platform) have different Team IDs` | loaded                                     |
| Ad hoc signed               | `quarantined` | `library load disallowed by system policy`                               | `library load disallowed by system policy` |

Each error text is the reason `dlopen` gave inside its "code signature ... not
valid for use in process" message.

A downloaded library must be signed with the same Team ID as the host and
submitted for notarization as a zip. The host does not need the
`com.apple.security.cs.disable-library-validation` entitlement, and the packer
does not add it: `host-strict` loaded the notarized library both ways, and the
entitlement only made an ad hoc library load, which the updater never ships.
Quarantine matters only for a library that is not notarized, so the updater must
reject a library whose notarization is missing rather than rely on the host
having written the file itself.

## The table

### Space and camera

The table is the plane `z = 0`. Its coordinates are in millimetres, with `x` to
the viewer's right, `y` away from the viewer and `z` above the table. A card's
geometry is sized like a physical card. Cards have real heights: the stack of
cards in a pile rises by one card thickness per card, and cards in flight rise
in front of what they pass.

A profile supplies the camera fit and the part of the table that must stay in
view. The orientation is fixed for the profile. The desktop camera is fitted to
Arena recordings. [Layout profiles](vellum-3d-architecture.md#layout-profiles)
describes how the profile supplies the table regions and camera.

### Objects and placement

[Arrangement](vellum-3d-architecture.md#arrangement) describes the containers
and shared solver. These are the visible conventions the arrangement serves.

- The battlefield has rows for creatures, lands and other permanents. A tapped
  card turns in the table plane. Plain identical permanents can share a pile,
  with the lowest slot on top so choosing one removes the card the player sees.
  A permanent with attachments, counters or other visible differences stays
  separate when stacking would hide information.
- An Aura or Equipment peeks from the right of the permanent it is attached to.
  Cards held in exile and the other cards of a merged permanent peek from the
  left. A phased-out permanent stays in place and is faded.
- An Equipment or Aura sits beside its host as the engine's attachment says, and
  moves with it. A Saga shows its chapters down the card's left edge with the
  current one highlighted, and while a chapter ability of it is on the stack, a
  scroll with its art and its chapters stands where the table is free
  (`table/scroll.rs`), and a Class shows a disc for each level, bright once
  reached. A Vehicle shows its crew requirement, and a condition such as
  "Delirium" shows its progress as a count ("2/4"). Counters show their names,
  and a card with a keyword counter shows that counter.
- A card a player may cast from their graveyard or from exile, now or on a later
  turn, is shown at the end of the hand with a mark, and returns to its pile
  when the permission ends. A card in exile that Adventure or warp lets its
  owner cast carries a badge that names the way.
- An attacking creature wears an attack mark, which changes colour once it is
  blocked (the attacker's `blocked` fact in the combat record of the view).
- A hand fans or arranges its cards in compact rows. Hidden cards show their
  backs. Reading a card lifts or shows its face without removing it from its
  zone in the session.
- A library, graveyard or exile pile shows its top and the thickness of the
  cards beneath it. Pressing a pile that offers inspection opens its viewer.
- The stack arranges spells and drawn ability faces together, and from four
  items shows a count of them. A selection tray holds cards a prompt offers from
  another zone, grouped when the prompt names groups. Cards the opponent is
  looking at from their library lie face down beside it.
- A permanent that is both a land and a creature, always (Dryad Arbor) or for a
  turn (an animated Mutavault), is placed in the creatures' row for as long as
  it is a creature, and moves back to the lands' row, piled with its identical
  lands, when it stops. The row comes from the permanent's current types, so the
  move needs no event of its own.
- A stunned permanent shows a lock at its corner, and a planeswalker that is
  also a creature shows its loyalty on a grey counter disc.
- A table toggle ("View Battlefield") lets a player who is choosing from a
  chooser of cards look at the battlefield behind it. A companion is shown as a
  line by the hand with the button that pays for it.
- The revealed-card pile retains faces from a reveal for later inspection. A
  revealed face in that pile has its own element ID.
- Marks sit on or near their subjects. Prompt marks show which cards can be
  picked, which are selected and what a spell or ability targets. The mark is
  derived from the view or script that owns it.

### The phone pager

A phone has room for two players' boards. In a game of more than two players,
the phone and landscape profiles show the viewer's board on the bottom half and
one opponent's board, the focused opponent's, on the top half. A strip of
badges, one per opponent in turn order, replaces the opponent's life total. Each
badge shows that opponent's life, hand size and the commander damage they have
dealt the viewer. The focused opponent's badge is highlighted, and the active
player's has a gold ring. The profile's `badges` entry sizes the strip, and
`seats` says how many players it lays out.

Tapping a badge, or a horizontal swipe across the top half, focuses another
opponent. The swipe snaps by whole opponents, one for each third of the window's
width, and does not coast. Focus also moves by itself, to an opponent who begins
their turn, declares attackers, or puts a spell or ability that targets the
viewer or the viewer's objects on the stack. It moves to an opponent when the
viewer is asked to choose among permanents that are all theirs, and to the
defending player when the viewer chooses that player's blocks. Otherwise it does
not move by itself while the viewer answers a prompt other than priority, and a
focus chosen by hand holds until the next turn begins
(`game_table::table::Focus`).

The opponents' hands are not drawn, since each badge gives the hand's size, and
neither are the piles of an opponent who is not focused. An arrow to an object
of an opponent who is not focused ends at their badge, and each badge is that
player's target in a target prompt.

### Prompts for the new rules

The prompts the Legacy keystones added reuse the shapes of the existing ones,
chosen by a prompt's `Purpose` and never by a card.

- **The opening hand.** Before the first turn, each player in turn order sees
  their hand over the dimmed table and picks the cards whose abilities may be
  taken from an opening hand (`Purpose::OpeningHand`).
- **A chooser over two or three zones.** A search or an exile cost that names
  several zones (a graveyard, a hand and a library) lays out every card it can
  find in one tray, with a tab for each zone (`ButtonId::ShowZone`), headed
  "Exile" with "Done". A cost counted by card types shows the count it still
  needs ("Card types 3/4") and refuses a card that adds no type until it is met.
- **The cost toggle.** A cost with Phyrexian symbols is drawn symbol by symbol
  as "Select Cost". A click flips one symbol between its color's mana and 2
  life, and a symbol the player's life cannot pay is disabled
  (`ShapeBody::Number`'s `symbols`, `Purpose::PhyrexianCost`).
- **A way to cast that does not matter.** When paying could not change the
  result (no {X} in the cost, nothing that reads the mana spent), the way that
  pays is not offered and one click casts the card free; the protocol says so.
- **An ability with no source object.** A triggered ability of an emblem, a
  designation or a dungeon room has no object on the table. Its stack item
  carries its rules text (`StackItem::Ability::text`) and the card of its
  definition, so the stack and the inspector draw the card that says it.

### Verbs

A verb is one kind of script step, such as `fly`, `vanish` or `point`.
`game_play` compiles each step into tracks or other timed work. A single step
can move several objects. Arrows are drawn from their subjects' current
positions, so they follow moving cards. When movement ends, an object rests at
the pose the arrangement gives it. A notice can outlive the beat that started
it.

### Timing a script

A `PlayerView` carries the script that transforms the previous view into that
view. A script contains ordered beats. Each beat can run several steps together,
subject to their delays, waits and dependencies. The session uses
`data/ui-conventions.json` to supply each step's timing and effect cues. Both
clients lay out the beat from the same timing data. They can play faster to
catch up. As Arena does, a long run of abilities resolving one after another
speeds up: after the second resolution, each one plays the steps that follow a
quarter faster again, up to twice the timed pace, until a spell is cast or a new
step of the turn begins (`vellum_protocol::script::Chain`, the `vanish` verb's
`chain` in the data). When reduced motion is enabled, looping and ambient
effects hold still, and an effect's one-shot layers (bursts and particles) are
not drawn while its other layers keep their timing and its sounds still play.
Travel runs at the catch-up speed. The System setting follows the operating
system's preference through a host input.

Prompt state lives in the session. The client sends commands and uses the
returned view and marks. It can make local motion for gestures or prompt
presentation without inferring what happened in the game.
[Engine architecture](engine-architecture.md) describes the protocol.

## The flat layer

### Elements

An element has a role, a name when a player needs to identify it, and style and
behavior values. Interactive elements have stable locators. The layer retains
element identity across updates and lays out flexbox and grid with `taffy`. An
element can show card art or attach a view of a scene object.
[Features](vellum-3d-architecture.md#features) describes how a view supplies
elements and how actions route back to it.

### Widgets

The reusable widgets in `kit_ui` give buttons, lists, menus and tooltips their
roles and interaction behavior. A tooltip is anchored to the item it describes.
See [Toolkit capabilities](vellum-3d-architecture.md#toolkit-capabilities) for
the shared style and input vocabulary.

### Player marks

Each player's life orb carries the marks of what the player has besides life and
mana: a badge for each counter kind they hold (energy), a protection frame while
they are protected, and the count of dungeons they have completed in the orb's
inspection. All come from the player's `PlayerView` in the protocol
(`named_counters`, `completed_dungeons`), so the client keys on kinds and never
on a card. Each is a slot in the layout profile and keeps the phone's 40-point
press target.

Three more marks are plates at the table's left edge in their holder's half
(`game_hud/src/hud/badges.rs`), drawn from `PlayerView::designations`, `emblems`
and `dungeon`:

- A designation with rules of its own, the monarch or the initiative, has one
  badge. When it changes hands the badge glides to the new holder's half as the
  ability that moves it resolves, as Arena moves the monarch's. The initiative's
  badge carries a banner and stands after the monarch's when one player holds
  both.
- An emblem has a plate after the designations, one for each emblem name, with a
  count when the player has more than one of that name. Its tip shows the card
  at full size, which prints the emblem's text.
- A dungeon in its holder's command zone has a plate after the emblems, with the
  number of the room the venture marker is on in the gold plate a Saga's current
  chapter wears; its tip names the room. The plate fades out when the dungeon is
  completed.

Arena's recordings show only the monarch's badge. The emblem, the initiative and
the dungeon are built from the same pieces and listed under "Not seen in Arena"
in [UI Conventions](ui-conventions.md).

A prompt that asks for a mana colour shows a wheel of choices (`prompt.wheel`),
one round control for each colour the source can make, placed by the profile.
Mana paid from a pool streaks from the pool to the spell.

### Floats

The layer can lay out an overlay once and change its opacity or offset as time
advances. This lets a life change, mana payment or temporary notice move without
rebuilding text on every tick. The feature that presents it owns its lifetime,
and any anchor to the table uses the scene's relation contract.

### Sizes

The host supplies scale and safe-area insets. Layout uses logical points. Text
and icons can be rasterized at physical pixel size.

In the compact portrait game screen, each player's life total sits by their side
of the table. On the phone the Menu button opens the game menu, which holds
Settings, the log and the bug report. The phase indicator sits in the middle
band. The primary action sits in the dock by the viewer's hand, with other
actions above or beside it. The prompt text has its own slot. The dock can move
clear of an expanded hand, and the active prompt can use free space in the
middle band. The life total stays at a fixed point above the hand. The back rows
and floating controls keep that space clear. Outside play the same
[5∶7 card](amethyst/README.md#one-card-at-every-size) fits the safe area in
portrait and landscape, and its body scrolls independently of its header.

### Text

`kit_text` shapes and breaks text with `parley`, the bundled fonts and
registered script fonts. Rules text uses styled runs and inline boxes for mana
symbols, which wrap with surrounding words. Shaped results can be reused across
frames. Text that is part of a card face is composed into that face's texture.

`vellum_assets` rasterizes glyphs for an atlas at the requested pixel scale.
While a worker prepares another scale, an available glyph can be sampled at the
new size. Its rasterization does not change the layout. The fallback chain tries
the chosen family, the symbols font and registered script fonts in order. A
character missing from the chain uses the missing-character glyph.

## Rendering

`vellum_render` consumes the frame and owns the `wgpu` pipelines, device and
surfaces. Both visual tiers use the same projected positions, sizes and timing.
Tier-specific records add shading work at those positions.

The menu and the battlefield share a clockwork table. A `Draw::tabletop` record
places the glass at the table plane. Both tiers draw the enamel and gears below
it, then the glass. The side panels make space for visible permanents at their
resting positions, even when the pointer carries one. Cards in hand and spells
on the stack reserve no space. Baseline draws the panels at rest. Enhanced uses
the ambient clock to ease the panels into place and turn the inner wheels. On a
table whose players share one library, the tabletop record also names where that
library's top card is seen and how high the shared graveyard reaches. The
clockwork reconfigures into a dedicated shared-deck layout: the shared side
opens into a tall vertical stadium bay enclosing the library, graveyard and
exile piles over a meshed vertical gear column with three stationary platters
(brass for the library, steel-trimmed for the graveyard and bronze-trimmed for
exile), the upper-left cutout is omitted, and the opposite side switches to a
symmetric twin-satellite balance escapement with a brass pointer along the
centre seam.

### The Baseline tier

Baseline uses materials that can run within the downlevel device limits. Depth
writes let hidden pixels of opaque table geometry and cards be rejected before
shading. A card face is a sample from a prepared texture. Every card's outline
is softened by a strip one pixel wide that fades to nothing, so a tilted card
has no stair-stepped edge. An opaque card draws the strip as a second record
among the blended ones, and a blended card draws it with its own record. Both
tiers draw the strip, since the Enhanced tier draws the flat layer with one
sample. A lifted card can cast a soft contact shadow, drawn as a quad on the
table or just above cards beneath it. The shadow spreads and fades with height.
Baseline keeps these shadows and the effect sprites in the main draw list.

### Effects

An effect is timed shading, such as a halo, flash, dissolve, strike or life
pulse. The script timing names the effect and its subject. The client can keep
an effect playing after the script ends. A later run of the same effect on the
same subject replaces it. Both tiers play the cue, and Enhanced can add
particles or bloom. The [effect definitions](vellum-3d-architecture.md#effects)
describe the data used to draw each cue.

Effects added for particular mechanics are named after the step they play on:
`energy`, `warp`, `escape`, `cycle`, `amass`, `crew`, `shuffle`, `mill`,
`storm-pulse` and the shield pair. `data/client/motion-recordings.json` names
the replay that shows each new effect, verb or mark.

A dissolving card is blended, and its shader computes the breaking edge. `shake`
offsets the table's rendered picture, as described in [The frame](#the-frame).

### The Enhanced tier

Enhanced adds a depth shadow map, lighting and sheen on the tabletop and cards,
multisampling, bloom, and seeded particles for effects that specify them. It
uses the same light direction as the contact shadows so changing tier keeps
shadows on the same side. A frame can omit bloom work when it has nothing to
bloom. Baseline draws arrows as atlas ribbons. Enhanced follows the same paths
with procedural ribbons and spearheads. The tier checks compare resolved
geometry, including the arrow paths, and draw records shared by both tiers.

### Choosing a tier

On Windows and Linux the first frame is drawn in Baseline, and a worker thread
then builds the Enhanced pipelines, because a driver with an empty shader cache
can take tens of seconds over them. Closing the window skips the pipelines not
yet started. Once they are ready, the tier is chosen as below. A renderer on
OpenGL builds them before its first frame instead.

Automatic graphics mode starts with a short offscreen Enhanced probe on a
crowded board at the window's size. The median measured draw has to fit within
the headroom set by the startup tuning. The median decides, not the slowest
draw, because each draw is timed on the wall clock: on a loaded machine one slow
draw in 30 reflects the load, not the GPU, and a wrong choice of Enhanced
corrects itself when the rate rule drops the tier. The warmup draw is excluded
because it creates resources and first uses the pipelines. The probe stops early
once enough draws have missed the bar to decide Baseline, or once its one-second
measurement budget is spent, so a slow GPU or software renderer does not stall
startup. The result is logged with the median and the slowest draw. Repeated
animation frames that are late because they wait on the GPU step down to
Baseline for the rest of the run. On iOS and Android the probe uses the mobile
Enhanced profile and measures five draws instead of 30 to limit startup time.
Both use the same threshold of 60% of the refresh interval (`share` in
`data/client/tier-probe.json`): the probe draws a 255-permanent stress board
synchronously, so GPUs that finish well within a frame budget start in Enhanced
and fall back through the rate rule if real play ever runs late. When the OS
reports serious or critical heat, Automatic drops Enhanced to Baseline without
lowering the frame rate. Choosing Baseline or Enhanced explicitly fixes the tier
when the renderer supports it. Settings disables Enhanced when the renderer
cannot draw it, and the FPS monitor reports Baseline.

### Supported hardware

Vellum supports macOS 13 or later on any Apple Silicon Mac, and 64-bit Windows
10 or 11 with a DirectX 12 graphics card (including integrated graphics), 4
processor cores and 8 GB of memory. Intel Macs are not supported. Linux x86_64
with X11 or Wayland is a desktop target (the release build links against glibc
2.31, so Ubuntu 20.04 or later runs it). The phone apps keep building but are
not part of the supported hardware floor.

The AI's default effort is calibrated so that a long decision takes about 4
seconds on the machine. Startup and memory budgets are counts in
`data/client/budgets.json`; there is no lab check on weak hardware, so field
analytics is the instrument.

## Card faces

A prepared face is one composited texture. Using one sample for a face keeps the
art, frame, title and rules text from becoming separate blend passes on every
animation frame. `game_table` describes the card and ability faces the session
needs. The host supplies those recipes to the asset service.

### Sizes and memory

Every prepared board face is 256 × 360 texels. A face prepared for reading is
672 × 936. The renderer keeps separate arrays for the two sizes and limits how
many full-size faces stay resident. The card back is available alongside the
faces. Under memory pressure a card can still draw with its board-size texture.

The renderer and asset service agree on the supported texture format. The
preference is ASTC, ETC2, then BC7, with uncompressed RGBA as the fallback. The
selected format affects the texture cache key.

### Preparation

`vellum_assets` loads a scan from the shared art cache or composes a face with
Vellum's card frame, then compresses the result for upload. The fallback face
makes the card readable while its scan is unavailable. Workers handle decoding,
composition, compression and glyph rasterization. The frame thread receives
upload data and ready notifications. A full-size face is requested when the
player reads the card.

The texture encoders used by `ctt` include C++ code. The Android app bundles the
NDK's shared C++ runtime beside the Rust library. The Windows build needs the
MSVC tools for the same encoders. On Linux or macOS, `just windows-setup`
installs a cross-compiler and `just bundle --target windows` builds and packages
the Windows app without sudo: `cargo-xwin` downloads Microsoft's C runtime and
Windows SDK once, and `clang-cl` and `lld-link` compile and link with them.
Setup uses the system's `clang`, `lld` and `llvm` packages when present, and
otherwise downloads a pinned LLVM release into `$VELLUM_CACHE`. The result is
`vellum.exe` and `audio/` in a folder and a `.zip` under
`client/target/x86_64-pc-windows-msvc/`. The `client-windows-build` check
cross-builds the debug app, so a compile or link error that only Windows code
has is found on Linux. On Linux, setup also prepares Wine Staging and a prefix
at `$VELLUM_CACHE/wine/prefix`. `ignite test client-windows-test:` runs the
Windows host, client and telemetry test binaries under Wine, including a test of
the AF_UNIX sockets used by the live socket and the minidump monitor.

## Threads

The host's frame thread owns the client and renderer. It drains queued inputs,
prepares and presents frames, then routes requests. A live game runs on the
session thread. A click can enqueue a session command, and the reply wakes the
host when it is ready.

Search threads can use every core at default priority, with the frame thread at
a higher priority where supported. Asset, audio and frame-log work use separate
threads so their I/O and decoding stay off the presentation path.
`vellum_host::threads` maps the scheduling classes to the platform's APIs.

The installed host owns window and input calls on the main thread. Workers can
call the wake callback, which schedules main-thread work. During a swap,
`vellum_client_close` disables callbacks, stops and joins the library's workers
and updater, and releases the old client and rendering resources. The host
ignores wake events tagged with an earlier generation. `vellum_threads_running`
counts the library's registered threads.

A test that must repeat a run exactly uses `vellum_client::sync::SyncSession` in
place of the session thread. It handles every session command as the app does,
but plays the game and runs each agent's search serially on the calling thread,
so a game is a function of its seed and the client's commands.

No core is reserved. On a two-core floor device, reserving one would leave only
one core for search even while the table is idle.

## The agent interface

- All commands start with `just client`. Commands are words such as `tree` and
  `check`. `list`, `info`, `map` and command help expose the valid names and
  inputs.
- Reproduction commands can be pasted back into a shell. Frame, seat and window
  information travel with a fault. Output is bounded by default and gives a way
  to inspect the rest.
- Inspection, capture and replay share one notation for times, moments, locators
  and actions. Keep concurrent runs' output separate.
- Tests and previews own their clocks. They can act at the current frame or
  advance to a named moment without waiting for wall time.

The [client skill](../.agents/skills/client/SKILL.md) has command recipes.
[The architecture's agent interface](vellum-3d-architecture.md#the-agent-interface)
describes the generated map, explanations, scaffolds and stories.

### Edit-to-output time

The inspector links the protocol and client core. The recorder is the separate
program that links the game engine and prepares the recordings pack. The tools
reuse the shared test-profile build. The Python launcher can run the linked
binary in Cargo's `deps` directory, so a no-op build does not make macOS check a
newly copied executable.

The workspace uses unpacked line-table debug information for local dev builds.
In the 2026-11-15 comparison that informed the setting, it lowered the median
for an edit followed by a tree printout from 11.9 s to 8.5 s on the development
Mac. Those figures describe that build, before the current crate division.

### Times, moments, locators and actions

Use durations such as `850ms`, or moments from `info` such as `end` and
`prompt:2`. A locator can be copied from a tree line, for example
`button "Auto Pay"`, with a parent or ID to distinguish duplicates. A drive
action such as `press button "Auto Pay"` uses the same locator. Use
`touch down`, `touch move`, `touch up`, and `touch cancel` with a locator or
point to drive a single finger. Failed locators report what the frame contained.

### What is printed

Tree lines report role, name, ID, place when present, projected bounds and
state. A moving card can report its verb and progress. `--within` narrows the
output to a place or element, and `--full` expands abbreviated groups.

### The test driver

The replay driver in `app_client` accepts recorded protocol views and runs input
through the normal client path. It supplies the recording's replies unless the
test drives the choice. A test advances the clock explicitly before inspecting
or asserting on a new frame. It can exercise a real client interaction without a
renderer or a running session.

### Driving the running app

Debug app runs can take a drive script. Its time is relative to the run, and its
actions enter through the host's input path. Use `vl console status` for one
reply or `vl console` for an interactive prompt. Add `--pid N` before the
command to select a desktop process. `just client live tree`, `png`, `do` and
`quit` use the same connection and take `--app N` to select a process. See
[Debug console](#debug-console) for commands that inspect or recover a game.

Use the frame log to examine pacing and render work at the moment of interest. A
windowless replay is suitable for inspecting the client. Actual presentation
timing requires a host with a display or mobile surface.

The frame log's summary counts the frames drawn while a pointer button is held
(`dragging`), and on the macOS display link the frames that finished after the
display time their tick was for (`missed_target`). Those frames are shown a
refresh late without counting as late. The `drag-hand` drive script is the
benchmark for dragging cards in hand (see
[Benchmarking](benchmarking.md#the-drag-benchmark)). On macOS the desktop host
turns off `AppKit`'s merging of queued mouse moves and writes, on each pointer
input line, when the system stamped the event (`os_ms`). `just client frames`
uses it to say whether a stall in a drag came from the system or the app.

## Debug console

Press the backtick or tilde key to open the console. On iOS and Android, hold
three fingers still for 1.5 seconds or use a hardware keyboard. The table clock
pauses while the console is open. Tab completes commands and arguments, and
repeated Tab cycles through the choices. On phones, tap a completion above the
native keyboard. Right Arrow at the end of the line accepts ghost text. Use
`help` or `help <command>` for syntax. Quote multiword names with double quotes.

The same console serves three recovery tiers.

1. **Live client.** The console service runs separately from the frame and game
   threads. Inspection can read the latest published snapshot even if the game
   thread is stuck. A command that needs a reply from the game or frame thread
   can time out.
2. **Failed client library.** If a call into the library panics, the desktop
   host can reload the library into recovery mode and show the console on the
   first frame.
3. **Recovery launch.** A desktop launch after a detected crash loop enters
   recovery mode. When a frame call hangs for 20 seconds, the watchdog records
   the call and exits. The desktop crash monitor relaunches into recovery mode.
   On a phone, reopen the app to enter recovery mode.

Recovery mode opens the console with a reason and a suggested command, with
automatic game resume suspended. Use `saves` to identify a game, `resume` to
load it, or `exit-recovery` to clear the marker and return to the menu. The live
app also offers a Console button after five seconds with a decision and no
clickable answer, after 60 seconds waiting for an AI update, or when a panic
repeats at the same decision. These notices suggest `decision`, `abandon` and
`rewind decision 1 --reroll`, respectively. Suggestions appear as ghost text and
run only when submitted.

The `vellum_console` registry supplies grammar and help for the overlay, socket
and offline replay tool. Every build has the player tier. The `tools` tier adds
`fixture` and `playground` to load a test scene or a card's playground.

- **Diagnostics.** `status` reports the screen, session and last failure.
  `decision` lists candidate indexes. `history`, `log`, `threads` and `version`
  show recent commands, the journal, thread status and the build.
- **Game inspection.** `board`, `zone`, `stack`, `pending`, `effects`,
  `triggers`, `events`, `replay`, `find`, `check` and `diff` use snapshots in
  the app. Output can include hidden cards. Check the snapshot's decision and
  age before acting on it. Save inspection can fall back to the last reachable
  checkpoint after a replay panic. `object` explains characteristics and their
  layers. `why` explains what blocks a cast, activation or land play.
- **Decisions and rewind.** Use `choose`, `pass`, `delegate`, `concede` or
  `undo` to act on play. `checkpoints` lists rewind points. `rewind decision N`
  goes back N human answers. `rewind turn N` returns to the start of turn N. Add
  `--reroll` for fresh AI seeds or `--reshuffle` for fresh chance outcomes. The
  app keeps the pre-rewind save as `<name>.before-<n>.json`.
- **State edits.** `move`, `exile`, `destroy` and `bounce` move objects
  directly. `remove` and `skip-trigger` remove stack entries. `life`,
  `counters`, `tap`, `untap` and `control` set state. `spawn` creates a card and
  `end-turn` advances to cleanup. Edits bypass replacement effects. Add
  `--with-rules` to run state-based actions and resume normal play with
  triggers. See
  [replay entries](engine-architecture.md#14-determinism-randomness-and-hashing).
- **Session and process.** `abandon` stops or detaches a stuck game thread so
  `resume` can load the save. `safe-mode on` selects Baseline rendering, mutes
  audio and reduces motion until `safe-mode off`. `background list` names the
  registered gameplay backgrounds, the one shown and the one drawn for the game.
  `background <name>` shows that background for the rest of the client session
  and refuses a name that is not registered. `background auto` shows the drawn
  one again without drawing another. Each game draws its background once when it
  starts, from a hash of its replay file's name, so resuming it shows the same
  one and a tier change, resize or lost device changes nothing. A game without a
  replay file, such as a recording or a guest's view, shows the first registered
  background. The `just client` picture and tree commands take
  `--background <name>` to show another. `settings reset` and `cache clear`
  reset preferences and clear caches, respectively. On desktop,
  `version use previous|seed` selects a build for the next launch and
  `save export` copies the current save to a path. `report` saves a bug report
  with the console transcript. On desktop, `reload` reloads the library in the
  same process. Use `restart` to launch a new process after the old one exits,
  for example when `abandon` reports a game thread that could not stop. Both
  commands open the recovery console on Start and leave the saved game
  suspended. Hosts that cannot perform the requested action report that the
  command is unavailable.
- **Client.** `ui reset` clears input and rebuilds the table. `tree`, `png` and
  `do` inspect the interface, capture a frame or run a drive-script action.

Debug and release desktop builds expose an endpoint restricted to the current
user. On Unix it is `$TMPDIR/vellum-console-<pid>.sock` with mode `0600`, with
`/tmp` as the fallback directory. Windows uses the local named pipe
`\\.\pipe\vellum-console-<pid>.sock`. The interactive terminal shares the app's
line editor and profile history. Phones expose the on-screen console only.

Run `just smoke --console-recovery` to check both commands through the desktop
socket with an unfinished game and no window. The check compares process IDs and
verifies the recovery banner and game status after each command.

`vl console --save <file> <command>` opens a replay with no running app. It
supports `status`, `help`, `object`, `why`, decisions, rewinds and state edits.
A successful change is replayed to its end before the tool publishes an edited
copy beside the input. Use the path it prints for the next command. See the
[fix-game skill](../.agents/skills/fix-game/SKILL.md) for recovery procedures.

## Interface checks

`just client map checks` lists the rules the runner applies to frames.
[Checks](vellum-3d-architecture.md#checks) describes their coverage. Use a
recording or story that exercises a defect so the generic checks can catch it
again. Reachability is checked in projected space because a card can be visible
yet give the player no uncovered area in which to press it. Motion checks relate
a changing pose to the step that owns it and to the pose where it should come to
rest. Across a replay with a fixed viewport, both life orbs keep their anchors.
A priority's buttons only end it: none beside Pass answers with an option, since
such an action belongs to the card or life total that it happens on. On a phone,
the viewer's lands stay clear of the life orb at rest. What a prompt asks stays
off the front card of the stack, whose text the player answers from, unless the
prompt shades the table. Where its words reach a permanent, a panel or a band is
drawn behind them. A prompt's subtitle is set in smaller type than its title. A
shade a prompt lays over the screen is drawn under the prompt's own buttons. A
card that a prompt holds up is also unreachable when it lies under another card
although the tray has room to show them all.

The `navigable` rule holds the same for the keyboard. Starting where focus
starts with nothing focused, a search over movement, group keys, and list
navigation must reach every interactive focus target
(`kit_scene::targets::focus_targets`), and a press at each target's press point,
where Confirm presses it, must reach that target. The list of targets depends on
the open sheet or menu, which the frame does not record, so the replay driver
runs this rule with the scope the flat layer gives. A standalone toolkit story
runs it over the whole screen. The check uses the same exclusions as the target
list, such as cards covered 90 percent or more. A card that no key reaches is a
fault only while nothing moves, as for `reachable`: the keys follow the cards'
places.

### What the checks run over

The runner plays recordings and standalone stories across the window matrix. A
check can declare its applicable inputs. A stress scene, for example, can supply
the crowded state a recorded game cannot reliably reach.

The autoplayer (`vellum_client::autoplay`) plays a live game instead. It drives
the real client against a session that answers on the calling thread, and on
each tick it presses, drags or types something chosen from a seed among what the
frame lists as pressable (`kit_probe::agent::pressable`). It runs the frame
checks on every frame and the motion checks on each finished script. A run stops
at the first fault, panic, refused command or engine stall, or at a soft lock:
120 ticks in a row on which the player must decide and nothing on screen
answers, or no one is deciding and so no view will come. A decision that stays
open through 60 actions of the random or navigation policy is handed to the
completer, which finishes it through the UI. The run fails with
`soft lock: decision <id> (<shape>/<purpose>) is still open after the completer's <n> actions`
if it is still open after 40 completer actions, or the completer has nothing
left to press. The count restarts when the decision's id changes, and the
hand-over waits while the game menu, Settings or the log covers the prompt. It
prints the seed, the tick, the deck or scenario, the seat, the window and the
command that repeats it,
`vellum --autoplay <seed> --deck <key> --seat <0|1> --window <width>x<height>`.
It also writes the views the run reached as a recordings pack in
`$VELLUM_CACHE/autoplay`, and prints the `just client info` command that opens
it with `VELLUM_CLIENT_PACK`. The same seed always takes the same actions to the
same position.

The completer (`vellum_client::autoplay::Completer`) finishes one decision of
the player's through the UI alone, with the simplest legal answer, to show that
a player can finish the prompt at all. It chooses its presses by the prompt's
shape: the primary button where the prompt's defaults answer it, eligible cards
or players until a pick has its minimum, the first answer of a yes-or-no
question, a mode or a catalog, and cards moved between a split's piles. With
`reorder`, it first drags an order's first item onto its last. It never presses
Concede, Settings, Undo, Cancel or the log, and never presses one thing twice,
except the primary button once on each state of the prompt.
`Autoplay::completing` hands a run's decision to it. The run then ends once the
decision has closed, and fails when the completer runs out of presses, or when
the decision is still open after 40 of its actions. The failure lists what the
frame offered to press. The tests in `vellum_client`'s `tests/all/complete.rs`
finish a decision of each shape that the pinned autoplay decks reach.

A run can also start at a card spec moment rather than dealing a deck:
`vellum --autoplay <seed> --scenario <card>/<scenario> --seat <0|1> --window <width>x<height>`,
where the scenario is a moment's name as `just client spec <card>` lists it. The
game starts as the spec page starts it live (`vellum_cli::specs::prepare`): the
moment's own actions are played first, and views made while its board is still
being set up are never sent. The run takes no random actions. It hands the
player's first decision there to the completer, and passes once that decision
has closed and the next view has arrived, with every frame check and verdict
applied as in a deck's run.

The `client-completion` family runs one such scenario for each kind of first
decision the card spec moments present. `vellum --completion-list` prints each
moment's first viewer decision, read from the recordings pack, as JSON lines.
The family groups them by shape, purpose, seat and candidate count rounded up to
3, 7, 15 or more, and runs the moment whose name sorts first in each group as
`completion/<shape>/<purpose>/<seat>/<bucket>`. An `order` group and a
`split/arrange` group also get a `/reorder` check, run with `--reorder`, which
drags the first item onto the last before Done. An "in any order" prompt on the
library, such as Doomsday's "Order Cards", is a `split` prompt with the
`arrange` purpose and one row of cards, so `completion/split/arrange/0/7` and
its `/reorder` check cover it. The completer drags only in an `Order` prompt or
such a row, so a two-pile `arrange` split's `/reorder` check finishes as its
plain check does. A group whose check finds an unfixed defect is named in
`PENDING` in `tools/src/vellum_tools/ignite/autoplay.py` until the fix lands.

## Test speed

Replaying views with a stub atlas and a controlled clock keeps the renderer,
asset work and rules engine out of the interface test loop. The
[corpus and tip sweep](vellum-3d-architecture.md#checks) decide which scenes run
before and after landing.

### Recordings

The recorder builds a shared pack of named views, scripts and replies.
`data/vellum3d/fixtures.json` defines the named fixtures. Card specs supply
moments that need a real session. Authored stories supply states directly,
including the stress boards. See
[Scenes](vellum-3d-architecture.md#scenes-recordings-and-stories) for how to
choose between them.

The pack is named by a hash of every file a recording can read, so an edit to
the engine, a card or the fixtures needs a new pack. A build copies from an
earlier pack each recording whose sources differ only in card files that the
recording does not read, so a card edit plays again only the recordings that
name that card or play a deck holding it (`reuse` in `vellum_inspect::pack`).

## Performance gates

Per-board budgets and the verified-tip trend are described in the
[architecture checks](vellum-3d-architecture.md#checks). The gate covers
ordinary play and stress boards. A board with a prompt can include the
preparation cost of a newly laid-out screen. Crowded rows, hands and the stack
exercise work that an ordinary recording may never reach.

### What is counted

- **Native work.** The replay reports work such as elements visited, segments
  evaluated, records written, layout nodes, text runs, placed objects and
  compiled steps. It also reports draw load and allocations. A counting
  allocator requires zero allocations inside `Client::frame` and accounts for
  allocations in `handle` separately.
- **Instructions.** Callgrind collects instructions in the Linux
  `vellum3d-bench` guest under Lima on macOS and WSL on Windows. Each
  measurement covers `frame` and the `handle` calls since the previous frame.
  The separate guest keeps graphics-driver setup and measurement apart from the
  engine's count gate.
- **GPU work.** The software Vulkan renderer counts fragment shader invocations
  over the passes of a frame. The count excludes fragments rejected before
  shading. The shader-cost check independently limits expressions and texture
  samples by material. Draw calls, uploads and blended area expose work that
  fragment counts alone cannot explain. The crowded board and simultaneous verb
  replays hold separate screen-area budgets for contact shadows, other blended
  scene draws, and blended overlay draws. The total blended area is still
  reported for comparison across revisions.

### Finding the worst frame

The native pass replays each board and ranks frames by the work counters. The
GPU check renders the highest-ranked frames in both tiers. The Callgrind run
collects a separate dump for each frame in one replay, then reports the largest
count and the total. It also checks that the instruction peak is among the
native candidates. A failure to rank that peak means the cheap counters need to
account for the missing work. `just client gate --json` reports measured work
alongside any budget failures.

### Startup

The `client-startup-counts` check (`tools/src/vellum_tools/client/startup.py`)
counts the instructions the app's main thread executes from process start to its
first shown frame, under Callgrind in the same guest and calibration as the
frame counts. It builds the app with `tools` and runs
`vellum --window none --tier baseline --images nowhere --exit-at-first-frame` on
the start screen, with empty home, cache and scan folders, so there are no
settings, calibration, journal, recordings or downloads. A native run first
fills Mesa's shader cache, as any launch after the first finds it filled. The
guest has no GPU, so the instructions of Mesa's software Vulkan driver itself
are left out; what it spends in the C library stays in. The limit is the
`startup` entry of `budgets.json`, which a verifier's instruction profile can
replace with its own `startup` entry. `just client gate --counts` with no board
named counts the startup too, and the trend records it as `startup`.

### Frame calibrations

`data/client/frame-calibration.json` records the reference revision, fixture,
and runtime for each registered Ignite verifier. Native checks use the work
budgets in `budgets.json` with any calibrated per-board overrides. Instruction
checks use the verifier's measured per-board budgets and scaling limits.
`budgets.json` still records the original limits. Ignite reports a missing or
incompatible profile as incomplete.

Use `just client vm` to provision the guest. To enroll a verifier or rebase a
profile, use an Ignite lease at an accepted revision. Run the native `gate`
binary and measure the same board list twice through `counts.measure` in
`tools/src/vellum_tools/client/counts.py`. It reports the guest runtime and the
instruction count of every frame. Confirm the counts repeat and that a lowered
limit fails. Record the revision and runtimes under the verifier ID, and keep
the zero-allocation and native rank assertions.

### Measurements

- **Mac fullscreen mode, 2026-11-15.** On the development Mac at 120 Hz under
  load, fullscreen Space runs stepped down to 30 Hz and still saw late frames.
  The settled composed fullscreen runs held 120 Hz, with one and three late
  frames respectively. This is why macOS fullscreen uses a composed window
  (C15).

- **Opaque depth order, 2026-11-15.** On the llvmpipe Vulkan driver, two
  overlapping opaque quads shaded 20,480 fragments far first and 16,384 near
  first. The same result held under downlevel limits. This is why the opaque
  pass draws nearer geometry first and why the fragment gate uses the driver's
  count.

- **Rate rule on the development Mac, 2026-11-25.** The frame logs of 24 play
  sessions on a 120 Hz ProMotion display held 1,110 late frames. On late frames
  the client's work and encoding took 0.33 ms at the median. The old rule
  stepped down when 3 of 60 frames were late for any reason, so 16 sessions
  ended at 60 Hz or lower and 7 reached 30 Hz. The lower rates did not stop the
  late frames: one session had 0.03% of frames late at 120 Hz and 1.9% at 30 Hz.
  In 4 seconds at 120 Hz no session had more than 20 late frames, except one
  2-second stretch that the display held to 60 Hz with 94, each waiting for a
  drawable. That is why a step down needs 60 explained misses in 240 frames, and
  why a step up allows 30 late frames in 600 (5%, above the 1.9% seen with
  nothing wrong in the client).

- **Late ticks on the development Mac, 2026-11-25.** Each run played
  `just client app --agent expert --tier baseline --window fullscreen` to the
  end of its game (25 to 33 s) at a load average of 16 to 28. Every run drew on
  every tick, because the saved FPS monitor setting was on. Five runs at 120 Hz
  drew 15,410 frames. After the first three seconds of each run, 36 were late.
  The causes that `just client frames` names were `handler` 26 (72%),
  `link skipped` 8, `callback late` 1 and `handling only` 1. In each `handler`
  frame the frame before it had stalled in one stage: 15 times in the present
  call, for 12.2 to 30.1 ms (median 0.02 ms), and 11 times in encoding and
  submission, for 9.7 to 16.1 ms (median 0.25 ms). A 1 ms `sample` profile of a
  sixth run showed what the stalls are. Of the 568 samples in the present call,
  465 were waiting for wgpu's lock to be released by its readers, inside
  wgpu-core's `Queue::present`. A further 62 samples waited for the same lock in
  wgpu-hal's Metal `Queue::submit`. The only other thread that uses the device
  is `scene GPU timing` (`client/crates/vellum_render/src/gpu_timing.rs`). It
  calls `device.poll` every millisecond and runs in the utility class, below the
  AI's search threads, so the AI can preempt it while it holds the lock. In two
  runs with that thread in the interactive class, `handler` late frames after
  startup fell from 1.7 to 0.9 per 1,000 frames. In five background runs
  (`--window background --for 120s`) at a load average of 40 to 49 before the
  change, 16,216 frames had 51 late frames after the first three seconds
  (`handler` 35, `link skipped` 6, `handling only` 5, `drawable` 4,
  `callback late` 1; 2.16 `handler` late frames per 1,000 frames). Moving
  `scene GPU timing` to the interactive class and sleeping until 4 ms after
  `submit_ns` before the first poll reduced this across five background runs at
  a load average of 33 to 58 (15,646 frames) to 2 late frames after the first
  three seconds (`handler` 1, `callback late` 1; 0.06 `handler` late frames per
  1,000 frames).

- **A fixed 60 Hz on the development Mac, 2026-11-25.** Three pairs of runs, as
  above, asked the display link for a fixed 120 Hz and then a fixed 60 Hz
  (`--fixed-hz`). Late frames for each 1,000 frames:

  | Pair | Load at 120 Hz | 120 Hz             | Load at 60 Hz | 60 Hz             |
  | ---- | -------------- | ------------------ | ------------- | ----------------- |
  | 1    | 19.1           | 7.46 (26 of 3,484) | 24.5          | 1.06 (2 of 1,882) |
  | 2    | 28.2           | 6.18 (22 of 3,560) | 23.5          | 0.00 (0 of 1,432) |
  | 3    | 22.3           | 9.23 (33 of 3,575) | 27.9          | 1.54 (3 of 1,945) |

  After the first three seconds, the 120 Hz runs had 54 `handler`, 8
  `link skipped`, 3 `handling only` and 1 `callback late`, and the 60 Hz runs
  had 5 `handler`. A link asked for a lower rate does not add late frames by
  itself, so the macOS host keeps asking the link for the rate it chose. The
  1.9% of late frames at 30 Hz in the earlier sessions did not recur.

- **Fullscreen Space against the composed window, 2026-11-25.** Six pairs of
  runs played `just client app --agent expert --tier baseline` to the end of its
  game (23 to 46 s), once in the composed fullscreen window and once in a
  fullscreen Space (winit's `Fullscreen::Borderless`), back to back. Pairs 4 to
  6 added `--load 16:default`. Other work kept the load average at 30 to 59 in
  every run except the first. Late frames at 120 Hz for each minute after the
  first three seconds, and the late frames waiting for a drawable in the first
  three seconds:

  | Pair | Load, composed | Composed    | Startup | Load, Space | Space       | Startup |
  | ---- | -------------- | ----------- | ------- | ----------- | ----------- | ------- |
  | 1    | 15.5           | 36.7 (12)   | 15      | 42.8        | 212.8 (131) | 25      |
  | 2    | 46.8           | 130.1 (65)  | 11      | 43.8        | 174.1 (103) | 4       |
  | 3    | 40.2           | 115.3 (75)  | 12      | 37.0        | 252.3 (144) | 0       |
  | 4    | 30.3           | 154.8 (85)  | 0       | 33.3        | 337.2 (244) | 28      |
  | 5    | 51.4           | 161.9 (111) | 11      | 42.3        | 193.1 (117) | 33      |
  | 6    | 46.3           | 145.4 (77)  | 14      | 59.2        | 243.8 (137) | 24      |

  The Space had more late frames than the composed window in all six pairs. The
  rule was to switch only if the Space had at most half the composed window's
  count in five pairs, so macOS fullscreen stays a composed window (C15) and the
  Space mode was removed. After startup the composed runs had 243 `handler`, 171
  `link skipped`, 7 `handling only`, 2 `callback late` and 2 `drawable` late
  frames. The Space runs had 104 `drawable` in one run, and `link skipped` was
  their largest cause. Neither mode was free of `drawable` late frames in the
  first three seconds in all of its runs. In 149 of the `handler` frames the
  stalled frame spent longest in render encoding and submission, and 46 of those
  had 2 or more buffer sets in flight, where `Slots::write`
  (`client/crates/vellum_render/src/slots.rs`) can wait for the GPU while the
  frame holds a drawable. These figures predate the change to the
  `scene GPU timing` thread in the entry on late ticks, whose lock waits also
  show up as `handler` frames.

  `Renderer::present_timed` (`client/crates/vellum_render/src/surface.rs`) now
  writes the frame's slot before it calls `get_current_texture`, so a wait for
  the GPU holds no drawable. A frame that gets no drawable gives its slot back
  with `Slots::skip`, and the next frame writes the same slot. The write still
  counts toward render encoding in the frame log. Before the change, 149
  `handler` late frames after startup had render encoding as their largest
  stage, in 12 runs, about 12 per run. After it, three fullscreen runs of
  `just client app --agent expert --tier baseline --for 120s --window fullscreen`
  on jarvis (games of 18.7, 24.4 and 21.1 s, load average 12 to 15) had none.
  Each run had 2 late frames after startup, of any cause. The load was lower
  than in the runs before the change, and those runs also predate the
  `scene GPU timing` change, so not all of the drop need come from where the
  write now happens.

## Checks and isolation

Ignite declares source, replay, interface, corpus and frame checks in
`ignite/checks/client.toml`. The shared script checks, windowless desktop
startup, iOS Simulator build and Android APK build are in
`ignite/checks/script.toml`. The gate uses automated checks.

## Production readiness

These are the questions to ask before shipping. The commands select focused
checks. Wildcards are quoted so Ignite expands them.

| Question                                                                                                      | What checks it and how to run it                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | What the player sees                                                                                                                                                                                                   |
| ------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| What happens if the player kills the application at any arbitrary moment?                                     | The client starts on representative interrupted-write states with `ignite test 'client-test:vellum_client::*::live_begin_on_stopped_write_states_reaches_start_screen_with_notice'`. The host's interrupted update trial is covered by `ignite test 'client-test:vellum_desktop::*::a_pending_version_at_launch_is_marked_bad_and_current_runs'`.                                                                                                                                                                                                                                                                                                                                              | On reopening, Vellum resumes from a usable save if one exists, otherwise opens Start and shows a notice if it could not restore committed data.                                                                        |
| What happens if the disk is full or a save file is corrupted?                                                 | A read-only data folder stands in for failed writes in `ignite test 'client-test:vellum_client::*::read_only_data_folder_plays_with_one_save_failed_notice_and_retries_when_writable'`. Corrupt-save recovery is covered by `ignite test 'client-test:vellum_client::*::launch_moves_bad_save_aside_notifies_and_resumes_older_game'`.                                                                                                                                                                                                                                                                                                                                                         | Play continues with a save-failed notice and retries when writes work again, or on launch Vellum moves the unreadable save aside, gives a notice and resumes an older usable game if one exists.                       |
| What happens if the game runs continuously for 24 hours?                                                      | There is no 24-hour soak check. The journal rotates at 16 MiB and the upload spool caps its queue at 64 MiB and 500 items. Run `ignite test 'client-test:vellum_assets::*::trims_oldest_first_until_strictly_below_the_target' 'client-test:vellum_telemetry::*::the_byte_cap_drops_the_oldest_analytics_first' 'client-test:vellum_update::*::keeps_current_previous_and_pending_and_what_they_list' client-test:vellum_client::peak_allocation::recorded_game_peak_bytes_stay_within_budget client-test:vellum_inspect_tests::recorded_allocation::frames_allocate_nothing_across_recorded_games` for cache and spool caps, version cleanup, peak game memory and allocation-free animation. | Play continues while old cache entries, queued telemetry and versions are reclaimed in the background.                                                                                                                 |
| What happens if the player repeatedly presses every available button?                                         | The repeat-press test checks recorded prompts with `ignite test 'client-test:vellum_inspect_tests::*::a_press_delivered_twice_or_ten_times_sends_one_command_on_every_prompt'`. The `client-autoplay` family plays seeded live games, for example with `ignite test client-autoplay:1/forgetful-fish/0`.                                                                                                                                                                                                                                                                                                                                                                                       | Repeating a press on the same prompt sends one command, so the next prompt still waits for its own answer.                                                                                                             |
| What happens if the player disconnects their input device mid-action?                                         | The controller and client tests run with `ignite test 'client-test:vellum_host::*::disconnect_releases_held_buttons_and_directions_for_that_pad' 'client-test:app_client_tests::*::a_disconnect_ends_the_hold_and_keeps_the_picked_up_card'`.                                                                                                                                                                                                                                                                                                                                                                                                                                                  | Held inputs are released and a picked-up card stays picked up, so the player can continue with keyboard or mouse.                                                                                                      |
| What happens if the player upgrades from the oldest released version?                                         | The frozen installations, manifest serial guard and publisher's save-format guard run with `ignite test 'client-test:vellum_client::*::every_frozen_folder_still_opens' 'client-test:vellum_update::*::a_lower_serial_never_replaces_an_accepted_release_even_after_a_restart' pytest:tools/tests/test_publish_release.py::test_a_lower_save_format_is_refused_and_the_channel_is_unchanged`.                                                                                                                                                                                                                                                                                                  | The oldest represented installation's settings, games and decks still open, and the publisher refuses a push of a build that cannot read the newer saves.                                                              |
| What happens if every translated string is twice as long?                                                     | The `client-interface` family runs the `/doubled` locale on narrow desktop and phone windows. Run one case with `ignite test client-interface:aangs-iceberg/ability-1/you/375x647/doubled`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | Longer labels fit, wrap or scroll in the checked layouts while controls stay reachable.                                                                                                                                |
| What happens on the weakest supported hardware?                                                               | The [hardware floor](#supported-hardware) uses calibrated work budgets as a proxy for a physical device test. Run `ignite test 'client-test:vellum_client::*::a_fresh_profile_calibrates_once_after_the_start_screen_is_ready'`. Opted-in frame and decision timings give field measurements when analytics is configured.                                                                                                                                                                                                                                                                                                                                                                     | The player sees Start while Vellum calibrates the default AI effort for a long decision of about four seconds, and Automatic graphics can fall back to Baseline.                                                       |
| What happens if every external service becomes unavailable?                                                   | `ignite test 'client-test:vellum_client::*::registered_services_report_connection_failure'` sends each registered network client to a closed loopback port and checks its time limits.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         | Local play can continue with fallback card faces and the installed version, the remote table reports a relay failure, and the uploader retries in the background.                                                      |
| Can a developer reproduce a gameplay bug without manually playing through an entire game?                     | `ignite test 'client-test:vellum_telemetry::*::a_finished_game_is_put_gzipped_under_its_install_and_game' 'client-test:vellum_telemetry::*::report_is_scrubbed_bundled_and_posted_with_headers'` covers game and report uploads. Use `just review <replay>` to replay the decisions and print a transcript.                                                                                                                                                                                                                                                                                                                                                                                    | With gameplay logs enabled, a finished game can send its replay, and the in-game report sheet can send one with a report and the build commit.                                                                         |
| Can an automated agent play thousands of games without encountering a softlock or invalid state?              | `just fuzz` runs the engine and session searches that Ignite schedules as `fuzz`. The pinned `client-autoplay` checks run with `ignite test client-autoplay:1/forgetful-fish/0`, and `client-autoplay-explore` reserves new seeds on idle cores. Run the client soft-lock test with `ignite test 'client-test:vellum_client::*::a_session_that_never_offers_a_decision_fails_as_a_soft_lock'`.                                                                                                                                                                                                                                                                                                 | Play should keep advancing or offer a reachable action, so a game remains playable through its final decision.                                                                                                         |
| Can a serious production bug be diagnosed using only information collected from an affected player's machine? | `ignite test 'client-test:vellum_telemetry::*::a_panic_attaches_scrubbed_replay_journal_and_frame_log_tail' 'client-test:vellum_client::*::a_null_fault_spools_and_uploads_a_minidump_with_only_symbolication_fields' 'client-test:vellum_telemetry::*::report_is_scrubbed_bundled_and_posted_with_headers'` checks the evidence sent to Sentry and the intake Worker.                                                                                                                                                                                                                                                                                                                         | After opting in, a player's panic report can carry the current replay, journal and frame-log tail, while a native crash sends a reduced minidump and a report the player submits can send a screenshot and game state. |

## Releasing

Releases go to a small group of testers by hand, with no checks before the
upload. Every installed copy follows the `public` channel unless it was started
with `--channel canary`, and these commands publish to `public`. The publisher
supports Apple silicon macOS, x86-64 Linux and x86-64 Windows. Every platform
requires the R2 credentials and the manifest signing key. macOS and Windows
releases are published from a Mac. macOS needs the Developer ID identity, and a
notarization profile for installer releases. Windows needs the Azure signing
keys, a current `az login` and the tools `just windows-setup` installs.

| Command                  | What it does                                                                                                                                                                                                                                                                                                                                                                                                               |
| ------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `just publish push`      | Builds the newest `origin/staging` for every platform supported on this host (on macOS: `macos-arm64`, `ios-arm64`, `linux-x64`, and `windows-x64`; on Linux: `linux-x64`) in reused trees under `$VELLUM_CACHE/publish/<platform>/`, uploads the files the bucket lacks, and updates each platform's public channel to the next serial. Pass `--platform <name>` for one platform or `--commit <sha>` for another commit. |
| `just publish installer` | Publishes the updates and builds, signs/notarizes, and uploads the macOS `.dmg` and iOS `.ipa` (and an update with this build's host for Windows and Linux, whose public installers stay as they are), updating macOS's and iOS's `installers/<platform>/latest.json` (which the download page reads). Pass `--platform <name>` for one platform. The first build of a new C interface major requires this command.        |
| `just publish status`    | Prints the commit and serial each platform's public channel serves. Add `--verify-key` to check the manifest signing key instead.                                                                                                                                                                                                                                                                                          |
| `just publish page`      | Uploads the download page in `data/site/` to the bucket root.                                                                                                                                                                                                                                                                                                                                                              |
| `just publish history`   | Prints `releases.json`, the list of every version published, which `releases.html` on the download site shows. Each push and installer adds its entry. `--rebuild` adds what the bucket still holds from before the list existed: each installer folder and each manifest a channel serves now.                                                                                                                            |

The public manifest for a macOS installer release includes the host's hashes so
existing installs can replace an outdated host. The command also records that
host in `installers/macos-arm64/host.json` for later macOS pushes to keep
offering it. See [Replacing the host](#replacing-the-host).

A Windows release signs `vellum_game.dll` with Authenticode before its hash goes
in the manifest, because Smart App Control can block an unsigned DLL.
`installer` also signs this build's `Vellum.exe` and offers it to existing
installs, as on macOS, and to the installer, which holds neither the host nor
the game. When Windows is among the platforms, both commands check the Azure
sign-in and the cross-compiler before they build anything, so an expired sign-in
stops the command with no platform published. Pass `--platform` to publish the
others without it.

To publish Linux releases from macOS or Linux, install `pkg-config`
(`brew install pkgconf` on macOS), then run `just linux-setup`. It installs the
Rust target, `cargo-zigbuild`, Zig and a Linux build sysroot with ALSA and udev
without sudo. Releases target `x86_64-unknown-linux-gnu.2.31` (Ubuntu 20.04 or
Debian 11 and later). The publisher checks the host and game library for glibc
2.31 compatibility. Packaging the `.deb` checks the launcher as well. Linux
publishing uses the R2 and manifest signing credentials listed below.

- `just publish push --platform linux-x64` publishes a signed release that
  offers the matching `vellum_desktop` and `libvellum_game.so` from the same
  build.
- `just publish installer --platform linux-x64` publishes the same kind of
  release, and is needed for the first one of a new C interface major. The
  public `.deb` stays as it is.

Both commands build `origin/staging` by default in the reused tree for
`linux-x64` under `$VELLUM_CACHE/publish/`.

A new installer is also copied to an address that never changes:
`download/VellumSetup.exe`, `download/Vellum.dmg` or `download/vellum.deb` on
`https://releases.playvellum.com`. The download page links to these. The file of
each version stays under `installers/`, where the releases page links to it.

The public `VellumSetup.exe` and `vellum.deb` stay byte for byte the same,
because download checks treat a rebuilt file as a new one. No push, new host or
new C interface major needs a new one. Only
`just publish installer --platform <platform> --replace-public-installer`
replaces one, and it needs the owner's explicit approval:
`client/crates/vellum_setup/AGENTS.md` gives the criteria.

On either platform, `push` and `installer` take `--dry-run` to build and sign
against an in-memory release store. A push refuses a manifest whose save format
is lower than the one the channel serves, because the testers' installs could
not read their own saves. To undo a bad push, push an older commit again: it
gets a new serial, and the host's launch guard already returns an install to its
previous version when a new one crashes at launch. Nothing deletes old files
from the bucket.

### Keeping the public installers unchanged

The public `VellumSetup.exe` and `vellum.deb` are published once and kept.
`client/crates/vellum_setup/AGENTS.md` says when one may be replaced, which
needs the owner's explicit approval.

These problems need no new installer:

| Problem                            | Fix                                                                                                                             |
| ---------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| A fault in the game                | `just publish push`                                                                                                             |
| A fault in the host (`Vellum.exe`) | `just publish installer --platform windows-x64`, which offers the new host to installed copies and to new ones                  |
| A new C interface major            | The same command. The installer takes any major                                                                                 |
| A damaged installation             | Running the installer again. It downloads the newest release, checks every file, and clears the record of versions that crashed |
| A move to other servers            | Redirect `releases.playvellum.com`. The installer follows up to five HTTPS redirects                                            |
| A fault in uninstalling            | A new host. `Vellum.exe --uninstall` does the work, not the installer                                                           |

Every installer already downloaded keeps asking for these, so keep serving and
accepting them for good.

| What                                                                                                              | Where it is fixed                                                    |
| ----------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------- |
| `https://releases.playvellum.com`                                                                                 | `UPDATE_HOST` in `vellum_update`                                     |
| `channel/public/windows-x64-setup.json`, `linux-x64-setup.json`, and `.sig` beside each                           | `manifest::setup_path` in Rust and `manifest.setup_key` in the tools |
| Both manifest public keys                                                                                         | `Keys::compiled`                                                     |
| Manifest format 1, under 1 MiB, with a `host` entry whose interface major is the game's                           | `manifest.rs`                                                        |
| `files/<sha256>`, and `files/<sha256>.zst` where the manifest offers it                                           | `bootstrap/release.rs`                                               |
| The host files `host/Vellum.exe` and `host/vellum_desktop`, each one executable that needs no other file to start | `host_replace.rs`                                                    |
| The `update/` folder and `host-version.json`                                                                      | `paths.rs`, `host_replace.rs`                                        |
| `Vellum.exe --uninstall`, with `--silent` for the quiet command, and `Vellum.exe "vellum://..."`                  | The registry entries that `system.rs` writes                         |
| `/silent`, which installs without a window, starts nothing, and exits with 0 or 1                                 | `install.rs`. Package managers run it                                |

An installer keeps trying while a file still arrives, and gives up on it after
four failures in a row that brought nothing new. A dropped connection, a stall
of 15 seconds and an HTTP 408, 429 or 5xx status count as failures, with waits
of 0.5, 1 and 2 seconds between them. The Linux launcher trusts the system's
certificate authorities as well as the list compiled into it. The Windows
installer trusts the system's. Each Windows install, silent or not, writes its
result to `logs/setup.log` in the data folder.

The host may outgrow this layout, but the host the setup manifest offers must
still install and start from it. A later host can then change its own files.

`just publish push` and `installer` write the setup manifest as a copy of the
newest major's channel manifest whenever that offers a host. Nothing else writes
it.

What stays the same on the other platforms:

- **Linux.** The `.deb` holds only the launcher, its menu entry, icon and
  license notices. It is kept for the same reason: a player updates it by hand
  and with `sudo`, so an old one must keep working.
- **macOS.** `Vellum.dmg` holds the host itself, so it is rebuilt whenever the
  host changes. Gatekeeper judges the Developer ID certificate and the
  notarization, not the age of the file, so this costs no trust. What has to
  stay the same is the Apple team that signs it and the bundle identifier. An
  installed host refuses a library signed by another team, so a release signed
  by another team would stop every installed Mac from updating, and each player
  would have to download Vellum again. Ask the owner before changing either.

### Release secrets

`$VELLUM_SECRETS` overrides the secrets file location. The default is
`~/.config/vellum/secrets.toml` on macOS and other Unix hosts, and
`%APPDATA%\vellum\secrets.toml` on Windows. `just publish check-secrets` prints
which keys are present without printing their values.

| Purpose                              | TOML keys                                                                                                              |
| ------------------------------------ | ---------------------------------------------------------------------------------------------------------------------- |
| Release storage and signing          | `r2_account_id`, `r2_bucket`, `r2_access_key_id`, `r2_secret_access_key`, `manifest_key_path`                          |
| macOS signing and notarization       | `apple_identity`, `apple_notary_profile`                                                                               |
| Windows signing                      | `azure_endpoint`, `azure_account`, `azure_profile`                                                                     |
| Report intake and Worker deployment  | `r2_reports_bucket`, `r2_reports_access_key_id`, `r2_reports_secret_access_key`, `cloudflare_api_token`, `worker_salt` |
| Sentry symbols and crash queries     | `sentry_org`, `sentry_project`, `sentry_token`                                                                         |
| PostHog dashboard                    | `posthog_app_host`, `posthog_project`, `posthog_key`                                                                   |
| Values used to set up a client build | `manifest_public_key`, `sentry_dsn`, `posthog_project_key`, `public_host`                                              |

The website, `https://www.playvellum.com`, is a second, separate Worker,
`vellum-join` (`tools/worker/join/worker.mjs`). It serves the pages of
`data/site/` (the download page at `/`, every release at `/releases.html`) and
the JSON files they read from the releases bucket, where `just publish page` and
each release upload them. An installer link redirects to the same path on
`https://releases.playvellum.com`, the bucket's own host. `playvellum.com`
redirects to `www`, and so do `/` and `/index.html` on the releases host.

The same Worker answers `GET /j`, on `www` and on `playvellum.com`, with the
invite page: one static page that loads nothing from outside and has no
analytics. The invite code stays in the URL fragment, so the Worker never
receives it. The page's script checks that the code is 46 base64url characters,
tries `vellum://j/<code>` once, and shows an Open in Vellum link, the code with
a Copy button, and install instructions linking to the website.

`just worker deploy join` uploads the Worker and adds its routes (`JOIN_ROUTES`
in `worker_deploy.py`). When the API token gets HTTP 403 on routes, the command
says which permission to add (Zone | Workers Routes | Edit) and still succeeds.

## Telemetry and consent

With a configured destination, Vellum asks the Analytics question. Yes turns on
both Collect crash reports and Collect gameplay logs. The player can change
either switch in Settings. A crash report spooled before the answer stays on the
machine until allowed and is deleted if the player declines. A report sent from
the bug report sheet is a separate, deliberate submission. The checked-in client
destinations are disabled until configured.

Collect gameplay logs allows PostHog analytics and gzipped completed-game
replays to the intake Worker. Each event uses a random installation ID as
`distinct_id`. The common properties, when known, are `commit`, `channel`,
`platform`, `os_version`, `device_model`, `cpu_brand`, `cores`, `memory_gb`,
`adapter_name`, `adapter_backend`, `display_width`, `display_height`,
`display_scale`, `display_hz`, `tier`, `locale`, `input_kind` and
`thermal_state`. A phone's host passes `device_model` and `memory_gb`, and
reports `thermal_state` (`nominal`, `fair`, `serious` or `critical`) at start
and whenever it changes. The table lists each event's additional properties from
`vellum_telemetry::Event`.

| Event              | Properties                                                                                                                                                                                        | When collected                                                                                                               |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| `app_started`      | `first_frame_ms`, `launch_wait_ms`, `host_ms`, `last_run_clean`                                                                                                                                   | At the first frame                                                                                                           |
| `consent_answered` | Common properties only                                                                                                                                                                            | When the answer is Yes, in the first hour of matches                                                                         |
| `tier_chosen`      | `setting`, `median_ms`, `slowest_ms`, `tier`                                                                                                                                                      | When startup chooses a graphics tier                                                                                         |
| `tier_changed`     | `from`, `to`, `reason`                                                                                                                                                                            | When tier or rate changes                                                                                                    |
| `calibration_done` | `steps_per_second`, `effort`                                                                                                                                                                      | When AI calibration finishes, in the first hour of matches                                                                   |
| `match_started`    | `decks` (built-in names), `effort`, `game`                                                                                                                                                        | In the first hour of matches                                                                                                 |
| `game_finished`    | `result`, `turns`, `duration_s`, `frame_ms`, `late_frames`, `present_gap_ms`, `input_lag_ms`, `decision_thinking_ms`, `decision_wall_ms`, `peak_memory_mb`, `max_thermal_state`, `errors`, `game` | At game end                                                                                                                  |
| `frames_summary`   | `screen`, `frame_ms`, `late_frames`, `present_interval_ms`, `peak_memory_mb`, `seconds`, `reason`                                                                                                 | When a match is left, the app closes or a phone app is backgrounded, after 30 s or more of frames no `game_finished` covered |
| `prompt_answered`  | `purpose`, `answer_ms`, `input_kind`                                                                                                                                                              | In the first hour of matches                                                                                                 |
| `join_finished`    | `kind`, `outcome`, `stage`, `ms`, `tries`, `relay`, `route`, `throttled`                                                                                                                          | When a press of Join ends on the guest's app                                                                                 |
| `error`            | `kind`, `code`                                                                                                                                                                                    | On a reported failure                                                                                                        |
| `update_applied`   | `from`, `to`                                                                                                                                                                                      | After a successful swap                                                                                                      |
| `update_failed`    | `from`, `to`, `reason`                                                                                                                                                                            | After an update failure                                                                                                      |

When present, `game` is the replay file's identifier without its extension or
directory. `frame_ms` reports the 50th, 95th and 99th percentiles. Each decision
timing array adds the slowest decision to those percentiles. `present_gap_ms` is
the time between two frames reaching the display, and `input_lag_ms` the time
from an input's operating-system stamp to the display showing the first frame
drawn after it. Both add the longest to the percentiles, and both are present
only where the surface reports when frames appeared, which Metal does.

Collect crash reports allows Sentry reports. A Rust panic sends its stack trace,
build and channel, and can attach the current replay, recent journal and
frame-log tail. A stall can send a warning with the affected replay. On macOS
and Windows, a native crash can send a minidump reduced to the fields needed for
symbolication. A player-submitted bug bundle can include report text, pictures,
the replay, a view, the element tree and logs. See [Bug reports](#bug-reports).

Vellum never asks for a hardware serial number or MAC address. Analytics events
exclude free text, local paths, custom deck names and typed card names. Vellum
sends a null IP property and disables PostHog's IP-based geolocation. It omits
Sentry's user and server identity fields and scrubs recognized home paths, user
names and host names from diagnostic text. Native minidumps omit stack memory.
Screenshots and game state in a submitted bug bundle retain what the player
reported.

## Sound

The hosts use the cues and loop definitions under `data/audio/`. `game_play`
lists each due cue in `Frame::sounds` on the script clock so a replay can check
a cue against its step. The host sends cues and settings to the audio service.
Effects can be decoded ahead of play. Music is loaded as needed and uses the
shared loop definitions. Windowless runs are silent.

The app uses `rodio` for decoding and mixing. Desktop and iOS use its playback
support. On Android the Kotlin host pulls samples into an `AudioTrack`. This
keeps the library loadable on Android API 24 and 25, where `cpal`'s AAudio
backend is unavailable.

## Bug reports

Cmd+B or Ctrl+B opens the report from the menu or during a game. The client
freezes the table before raising the sheet. Until the host has read back the
picture, the client hands it the frame that was on screen when the report
opened, unchanged, so the picture and the saved tree show exactly what the
player saw: opening the report clears hover and focus, which would otherwise
remove highlights, tooltips and popups first. While the report stays open, the
client keeps that frame beneath the frames it builds (`Frame::under`), and each
of them keeps only the report's own overlay (`Element::over_under`). The
renderer draws the held frame first and the overlay over it, so the player drags
over exactly the picture the report saved, to mark the area that matters.
`screenshot.png` is the whole window with that area outlined in red, and
`window.png` is the same picture without the outline. Closing the sheet resumes
the table clock.

The native app uses the shared bug storage. A saved report can include the
picture, view and replay, `tree.txt`, and the frame log `frames.jsonl`. Its
`ui.json` identifies the client and, for a recording, the seat and time to seek
to. `just client bug <report>` prints the report and applicable reproduction
commands. With `--png`, `--film <ms>` or `--story <name>` it draws the reported
moment on the current tree, beside the report's screenshot, or writes it as a
story. A live game's report holds `fixture.json`, its latest views, which every
`just client` command that reads a recording also takes as a path; the card
records it lacks come from the card store. The moment is the frame whose tree is
nearest `tree.txt` (`just client moment`). A replay supplied with
`just client app --replay` can resume at a saved decision without putting the
reproduction among the player's saved games.

The first report from a desktop launch with local filing configured creates a
parked Ignite epic. Each report from that launch files as a child of the same
epic. The report folder keeps the launch ID, so `just bugs file` can group
reports saved while Ignite was unavailable and reports pulled from phones.

`just mobile-bugs` imports from the native app's `Documents/bugs` on iOS and
`files/bugs` on Android. Pass `--device` to include a paired iPhone.

### Sending reports

The shared Rust uploader sends a player-submitted bug report through the spool
on desktop, iOS and Android when a destination is configured. It retries failed
sends without blocking the client and keeps the report on the device.

On Jarvis, `vl bugs serve --port <port> --allow-login <login>` receives the
uploads on `127.0.0.1:<port>` only. Tailscale Serve publishes it to the tailnet
over HTTPS on a port of its own, separate from any other Serve configuration:

```sh
tailscale serve --bg --https=8443 http://127.0.0.1:8790
```

Never enable Funnel on that port. Tailscale Serve names the tailnet user who
sent each request in the `Tailscale-User-Login` header, and the receiver accepts
only the login given as `--allow-login`. A request without that header, such as
one through Funnel or from a tagged device, gets 403. The endpoint for this
setup is `https://<jarvis>.<tailnet>.ts.net:8443/bug-reports`.

Pass `--https-port 8443` to `vl bugs serve`, with the port given to Serve, and
the receiver records that URL in `<bugs folder>/.receiver/endpoint` for as long
as it runs. A developer can send a report bundle to this receiver by hand.

The receiver checks each upload as `vl bugs import` checks a bundle, and also
requires exactly one report, at most 64 MiB uploaded and at most 512 MiB
expanded, and only regular files. It stores the report in the bugs folder
(`$VELLUM_BUGS`, else the desktop app's), where `just bugs` sees it, and writes
a pending marker in `<bugs folder>/.receiver/pending/` before it answers 202. A
worker thread files a ticket for each marker, under the same launch epic and
with the same labels, body and attachments as a report filed from the desktop.
It then deletes the marker. A filing that fails is retried with a delay that
starts at 30 seconds and doubles to at most 30 minutes, and markers left by a
restart are filed when the receiver starts again.

A launchd agent starts the receiver at login on Jarvis. Save it as
`~/Library/LaunchAgents/com.playvellum.bug-receiver.plist`, with the checkout
path, the port and the login filled in, and load it with
`launchctl load ~/Library/LaunchAgents/com.playvellum.bug-receiver.plist`:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>Label</key>
	<string>com.playvellum.bug-receiver</string>
	<key>WorkingDirectory</key>
	<string>/path/to/vellum</string>
	<key>ProgramArguments</key>
	<array>
		<string>/opt/homebrew/bin/just</string>
		<string>bugs</string>
		<string>serve</string>
		<string>--port</string>
		<string>8790</string>
		<string>--allow-login</string>
		<string>you@example.com</string>
		<string>--https-port</string>
		<string>8443</string>
	</array>
	<key>RunAtLoad</key>
	<true/>
	<key>KeepAlive</key>
	<true/>
	<key>StandardErrorPath</key>
	<string>/tmp/vellum-bug-receiver.log</string>
</dict>
</plist>
```

## Saved data and compatibility

### Desktop data

`vellum_shell` resolves the desktop data paths. The data folder holds replays,
the games ledger and the deck library.

| Platform | Data folder                                    | Log folder                           |
| -------- | ---------------------------------------------- | ------------------------------------ |
| macOS    | `~/Library/Application Support/com.playvellum` | `~/Library/Logs/com.playvellum`      |
| Windows  | `%APPDATA%\com.playvellum`                     | `%LOCALAPPDATA%\com.playvellum\logs` |

Set `VELLUM_PROFILE` to give an instance its own data under
`<data folder>/profiles/<name>`, with `logs/` and `bugs/` inside the profile.
The default profile writes reports to `<data folder>/bugs`. `VELLUM_BUGS`
overrides the report folder.

Vellum 3D keeps the existing desktop saves and profiles. Each phone package
keeps its data in its own application sandbox.

### Recording timelines

`just client timeline <recording>` prints when each script step begins and ends,
with its effect and sound cues. `just client motion-film <verb>` uses
`data/vellum3d/motion-recordings.json` to choose a replay, then films the verb
from both seats on desktop and phone alongside available Arena recordings.

### Platforms and versions

| Platform | Target                  | Graphics                                    |
| -------- | ----------------------- | ------------------------------------------- |
| macOS    | Apple silicon           | Metal                                       |
| Windows  | Windows 10              | DirectX 12 or OpenGL                        |
| iOS      | iOS 15                  | Metal                                       |
| Android  | API 24                  | Vulkan or OpenGL ES                         |
| Linux    | x86_64, X11 and Wayland | Vulkan; software Vulkan in the benchmark VM |

The phone targets are set in the iOS project and Android Gradle configuration
under `rust/vellum3d/crates/vellum_3d/`. Library versions are recorded in the
workspace's Cargo manifests and the root `Cargo.lock`. Keep `wgpu` types within
the renderer boundary so upgrades stay local.

## Out of scope

- Screen-reader support. Named elements still carry roles for inspection and
  input.
- Writing systems outside the bundled and registered script fonts.
- Maintaining a second renderer or checking exact images for every board.
- A physical floor-device test in the landing gate.

## Alternatives considered

- **A full engine such as Bevy.** Owning the loop and using `wgpu` directly keep
  the per-frame scheduler and scene transfer out of Vellum's frame path. In the
  2026-11-14 prototype, Bevy used about twenty times the CPU per frame for the
  comparison scene. Slint also had its own element system, which would require a
  second layout and inspection boundary beside the table.
- **Using the web table's 2D coordinates permanently.** A perspective camera
  puts the table, movement and shadows in the same space.
- **A CPU reference renderer.** It would require a second implementation of each
  shader and new reference images for intentional visual changes.
- **One windowing library on all platforms.** Native phone hosts let the
  platform own frame pacing, lifecycle and text entry.
- **A core reserved for rendering.** It would reduce search capacity even during
  a static frame. Scheduling priority lets the frame thread take time when it
  has work.
- **Live card-face layers or an all-blended Baseline pass.** Composed faces and
  an opaque depth pass reduce sampling and repeated shading on crowded boards.
- **A smaller GPU layer such as miniquad.** The client needs Vulkan and DirectX
  backends as well as support for the Baseline feature set.
