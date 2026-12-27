# Vellum modules

A **module** is a directory under `modules/` that adds something to the game,
such as a format, a set of cards, a screen or a single-player adventure, without
changing any other part of the repository. This document is the design of the
module system: what a module may do, the API it is written against, how the
player turns it on, and how a contribution is checked and landed.

[`modules/AGENTS.md`](../modules/AGENTS.md) holds the working rules for someone
writing or reviewing a module. This document holds the reasons.

**Status.** Nothing described here is built. [Version one](#version-one) lists
what is built first. Sections marked *designed, not built* describe a contract
that no code has tested yet, and the first module that needs one may change it.

## Goals

1. **Outside contributors can extend Vellum without knowing the rest of it.** A
   reviewer who reads a module's directory has read the whole change. Nothing it
   does can slow down, break or complicate a game that doesn't use it.
2. **A module lands by itself, in about the time its own code takes to build.**
   Landing a change to a module recompiles none of the core and runs no check
   that belongs to anything else. This holds for the project's own modules as
   much as for a contributor's, and is a reason to move a feature into a module.
3. **A module needs no change outside its directory.** The API is small, and
   where it can't express something it has an escape hatch, which may be more
   work to use but is always there.
4. **A module that is not in use costs nothing.** The engine's instruction
   count, the size of the state the AI copies, and the work of drawing a frame
   are the same as if the module did not exist.
5. **Players never manage modules.** They pick something to play, and the
   modules it needs are active for as long as they play it.

**Non-goals.**

- Loading code at run time. A module is ordinary Rust, compiled into the app and
  shipped with it.
- Protecting the player from a module. Module code is trusted: it may open files
  and sockets. It is reviewed to the same standard as the rest of the code.
- A stable API for code outside this repository. The API may change whenever the
  same change updates every module.

## Terms

- **The core** is everything outside `modules/`.
- **A mode** is a way of playing that defines the shape of the game: how many
  players, what their decks are, the starting life. Constructed is the core's
  own mode. Dandân and Commander become modules that each define one. A game has
  exactly one mode.
- **An add-on** adds rules or cards on top of a mode, such as Planechase or a
  pack of silver-border cards. A game has any number of them.
- **A screen module** adds a page of its own, such as a deck editor, a draft or
  an adventure's map. It can start games and read their results.
- **A background module** watches the games the player plays, such as
  achievements. It never changes one.
- **A core module** is one that the project itself relies on, named in
  `data/modules.json`. Dandân and Commander are core modules. The core's own
  quality bar applies to them in full ([AI](#ai), [Breakage](#breakage)).
- **`Small` and `Large`** are the two layouts the rules are compiled for
  (`docs/engine-architecture.md` §4.1). `Small` is one flat value that the AI
  copies for each playout; it holds two seats and 255 objects. `Large` keeps its
  lists on the heap and holds everything else: three to six seats, Commander,
  ante and subgames.

One module may be several of these. Conspiracy is an add-on with cards and a
draft screen.

## Decisions

| #   | Decision                                                                                                                                                                                          | Reason                                                                                                                                                                                                      |
| --- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| M1  | Module rules code runs at fixed hook points that exist only in `Large`. They are compiled out of `Small`.                                                                                         | Ordinary duels and Dandân pay nothing, not even a test of a bit. The tests for shared zones cost a game without them 0.01% to 0.03% of its instructions, and every hook point in `Small` would add another. |
| M2  | A mode that uses no hooks runs in `Small` whenever its decks fit. Dandân does, and always must.                                                                                                   | Dandân is a flagship format, and its AI is as strong as its search is fast.                                                                                                                                 |
| M3  | The kernel keeps "a shared library and graveyard" and "a command zone with commanders" as general mechanisms. The Dandân and Commander modules own everything else.                               | More than 35 kernel and rules files handle shared zones or commanders. Moving those rules into hooks would push Dandân into `Large` and rewrite working code for no gain to the player.                     |
| M4  | A game has one mode and any number of add-ons. An add-on names the modes it supports.                                                                                                             | Commander with Planechase is a normal way to play. Declared pairs are the only ones that need testing.                                                                                                      |
| M5  | A module's cards use custom Rust code where the card vocabulary can't express them. A module never adds a vocabulary entry.                                                                       | An entry is compiled into every game's interpreter and read by the AI, the renderer and the scenario generator. A joke card must not cost them anything.                                                    |
| M6  | In a module's game the AI must play legally and finish. Card knowledge is optional. Core modules keep the core's bar.                                                                             | The AI can't read Rust code as it reads effect data. Requiring strong play would mean that every contributor has to understand the search.                                                                  |
| M7  | A module draws with the toolkit, fills named places on the table, and may draw freely on a canvas in its own screens. It never sees `wgpu`.                                                       | The headless tests depend on a frame being plain data. A canvas gives an adventure map its freedom without tying modules to the renderer.                                                                   |
| M8  | Modes and add-ons are enabled by choosing them. Background modules are enabled in Settings.                                                                                                       | The player decides what to play, not what to install. Achievements must already be on before the game they count.                                                                                           |
| M9  | The API is changed by a change of its own, reviewed apart from the module that wants it.                                                                                                          | The API is the one part of a module that every other part of the repository pays for.                                                                                                                       |
| M10 | A core change must keep every module compiling. A module's failing test does not block it.                                                                                                        | Compiling against a small API is cheap to keep up. Dozens of module test suites in every landing are not.                                                                                                   |
| M11 | Outside contributors send GitHub pull requests, and nothing from one runs on the project's machines until someone has read it. The project's own modules go through Ignite like any other change. | Outside contributors have no access to Ignite, and a pull request can contain anything. Neither is true of the project's own sessions.                                                                      |
| M12 | Large assets are downloaded when a module is first opened, from an address the contributor provides, and checked against a hash in the repository.                                                | The app stays small, and the project is not a hosting service. The owner may host a small set of files for a module he especially wants.                                                                    |
| M13 | Every save a module makes goes through one service, with a version, a chain of migrations and frozen samples. Every module keeps its old saves working.                                           | A player may put weeks into an adventure. Saves written by hand in each module would each lose data in their own way.                                                                                       |
| M14 | A module's text is in its own Fluent files, with ids of its own.                                                                                                                                  | A contributor can translate a module without touching `data/words/`, and two modules can't clash.                                                                                                           |
| M15 | No core package depends on a module, tests and benchmarks included. Only the app links them.                                                                                                      | Cargo rebuilds every package above a changed one, and Ignite reruns its checks. A card is cheap to write and slow to land for this reason.                                                                  |

## What a module looks like

```
modules/
  AGENTS.md            rules for writing and reviewing a module
  registry/            generated: the two crates that list every module
  dandan/
    module.toml        who and what this is
    rules/             a crate: the mode, its decks, its cards, its hooks
    client/            a crate: screens, setup options, places on the table
    words/en-US/       Fluent files of the text the player sees; one folder a language
    saves/             frozen samples of every save it has ever written
    stories/           UI states to check and draw
    assets.json        files to download, if any
```

A module has a `rules` crate, a `client` crate, or both. They are separate
because a build of the engine compiles no client crate, and the AI runs module
rules in programs that have no window.

`module.toml` holds what the app needs before it runs any of the module's code:

```toml
id = "planechase"            # the directory's name; never changes once released
title = "title"              # a message in words/, as is every name shown
authors = ["A Contributor"]
kind = ["add-on"]            # mode, add-on, screen, background
modes = ["constructed", "commander"]   # for an add-on: the modes it supports
menu = "game-setup"          # which More page lists it
needs = []                   # other modules it uses
platforms = []               # empty means all five
```

### The API crates

A module is written against these crates and no others from this repository:

- **`vellum_module`** (`engine/crates/vellum_module`), for a `rules` crate. It
  defines `Mode` and `AddOn`, and re-exports the card vocabulary. It depends on
  `vellum_card` and `vellum_kernel` but not on `vellum_rules`, so an edit to the
  rules doesn't rebuild a mode, or a card pack made only of data.
- **`vellum_module_rules`** (`engine/crates/vellum_module_rules`), for a `rules`
  crate with code that runs during a game: custom card bodies, custom conditions
  and triggers, and hooks. It re-exports the parts of the rules library that
  such code may call. The hook trait is one of these: `vellum_rules` defines it,
  because the rules call it. *Designed, not built.*
- **`vellum_module_client`** (`client/crates/vellum_module_client`), for the
  `client` crate. It defines the registration of screens and table places, and
  re-exports the toolkit's elements, the `Feature` trait and the Amethyst
  controls. It also gives a module's code its **context**: the calls that start
  a game, read and write the module's progress, download its assets and read the
  player's decks.

A module's tests also use `vellum_module_testing`, which plays scenarios, seeded
games and frozen saves, and `vellum_module_client_testing`, which draws stories
through the UI checks.

Nothing is re-exported with a glob, so these crates are the complete list of
what modules can reach, and an addition always shows in a diff of one of them.

A module may also use the standard library and any third-party crate, including
one that is new to the repository. It needs a license that is compatible with
Apache 2.0, and a comment in `Cargo.toml` that says what it is for. A new
crate's build script and macros run on every machine that compiles Vellum, so
the reviewer checks that the crate is well known or reads it. A crate that would
change how the core's own dependencies are built needs
[one more step](#what-this-needs).

### The registry

`just module sync` writes `modules/registry/rules` and
`modules/registry/client`, whose manifests depend on every module and whose
source lists them. Cargo needs a dependency spelled out in a manifest, so this
list can't be made at build time. A check holds it current, as the `card-crates`
check does for the set crates. The workspace takes its members from
`modules/*/rules` and `modules/*/client`.

Only the app links the registry. The session, the search and the client core
take a list of modules as an argument and depend on `vellum_module` alone. The
command line, `vellum_cli`, links no module, because the checks of cards build
it. A module's games are played from the command line by its own test program,
through `just module check`.

No core package names a module, and that includes tests and benchmarks. The
core's tests of shared zones and commanders build the `Format` they need, and
take their decklists from `docs/sample-decks/`. The champion benchmark and
`just tournament` keep their own copy of Dandân's format and deck, because a
benchmark's input must not move when the product does. A test in
`modules/dandan` compares the two, so they can't drift apart unnoticed.

## Modes

A mode is data, with a few functions for what data can't say:

```rust
pub const DANDAN: Mode = Mode::new("dandan")
    .format(
        Format::constructed()
            .shared_library_and_graveyard()
            .free_redraw()
            .seats(2, 2),
    )
    .decks(&[FORGETFUL_FISH])
    .validate(validate);
```

- **`format`** is the kernel's `Format` ([below](#the-kernels-format)).
- **`decks`** are the ones the mode offers without the player building one.
- **`validate`** takes a decklist and returns every rule it breaks, as messages.
  The setup page, a deck editor and the room of a multiplayer game all call it,
  so deck legality has one definition.
- **`hooks`** and **`setup options`** are optional. An option is a value the
  player picks on the setup page, such as whether to play for ante. It is saved
  with the game.

A game is requested by the mode's id. Today a format has a different name in
each layer: `Format::SHARED_DECK` in the kernel, `"sharedDeck"` in a replay,
`"dandan"` in a multiplayer room, `DeckChoice::shared` in the protocol and
`FormatPick::Dandan` in the start screen. All of them become the id, and a
replay migration (`vellum_session/src/migrate.rs`) translates the old names in
saved games.

### The kernel's `Format`

`Format` is one private byte today, with a constant for each of three formats.
It becomes a value that a mode builds from a closed set of choices the kernel
offers. `Format::SHARED_DECK` and `Format::COMMANDER` are deleted.

A mode may choose:

| Choice                    | Values                                                                    |
| ------------------------- | ------------------------------------------------------------------------- |
| Library and graveyard     | One for each player, or one shared (which also fixes how draws are dealt) |
| Commanders                | None, or a command zone with the damage from one commander that loses     |
| Seats                     | A range within two to six                                                 |
| Starting life             | A number                                                                  |
| Mulligan                  | London, or London with a free redraw                                      |
| Deck lists and their size | Which lists a seat brings, and the fewest cards of each                   |

Everything else stays a constant in the kernel: the opening hand, the hand
limit, land plays each turn, the steps of a turn, and losing at 0 life, to
poison or to an empty library. This is a rule, not a starting point. The AI's
search reads those values when it checks for losses, finds the next stop and
offers land plays. They compile to constants today because every format agrees
on them. If a module could supply them, each would become a load from memory in
the search's main loop, for every game. A mode that needs to change one does it
with a hook.

The values a mode can choose are read at setup, at a mulligan and at a draw, and
what a rollout needs is copied into the state as the game is dealt, as
`Zones::mask` is today. The one that is read during play, commander damage, is
read only in a layout that has a command zone.

### What moves for Dandân and Commander

| Part                                                           | Today                                                                                  | Afterwards                                                     |
| -------------------------------------------------------------- | -------------------------------------------------------------------------------------- | -------------------------------------------------------------- |
| Shared library and graveyard, ownership, the taker of a card   | `vellum_kernel`, `vellum_rules`                                                        | Stays                                                          |
| Command zone, the tax, returning a commander, commander damage | `vellum_kernel/src/command_zone.rs`, `vellum_rules/src/casting/commander.rs`, `zones/` | Stays                                                          |
| Drawing the shared piles and the command zone on the table     | `game_table`, `vellum_render`                                                          | Stays: they are kernel zones                                   |
| The format's definition                                        | `vellum_kernel/src/format.rs`                                                          | The module's `rules` crate                                     |
| The decks a player is offered                                  | `vellum_card_names` (`FORGETFUL_FISH`, `commander_decks.rs`), `vellum_protocol::DECKS` | The module's `rules` crate. The lists that core tests use stay |
| Deck validation                                                | `vellum_card_names/src/commander.rs`                                                   | `modules/commander/rules`                                      |
| Building a game from a start request                           | `vellum_session/src/sessions/deck_choice.rs` (`start_commander`, the shared branch)    | One path for every mode                                        |
| Which formats a room offers and which decks suit them          | `vellum_client/src/multiplayer/host/room.rs`                                           | Read from the mode                                             |
| The format list, setup page and subtitles                      | `app_screens/src/screens/start/` (`FormatPick`, `Page::Format`)                        | Read from the mode and the module                              |
| Commander's plates of damage and the tax label                 | `game_hud/src/hud/badges.rs`, `counts/players.rs`, `game_table/src/table/badges/`      | `modules/commander/client`                                     |

Partner, background and companion cards stay in the core card pool. They are
ordinary cards whose text names commanders, and the vocabulary already covers
them.

**What must not change.** Each of the two moves leaves the player's experience
as it was, and Dandân and Commander stay in the main list of Single Player and
Host Game. For Dandân in particular:

- The champion benchmark's pinned decisions
  (`lucca::tests::decisions_never_change` today) pass unedited, so the AI makes
  the same choices and spends the same steps.
- The benchmark's Dandân count is within 0.1% of the commit before.
- A test deals the Dandân mode and asserts that the game starts in `Small`.

A table's hash covers its format. The change that replaces `Format`'s byte
either keeps the hashes of today's three formats or updates the pins that hold
them once, and says so.

## Rules hooks

*Designed, not built. Dandân and Commander use no hooks.*

A module with rules of its own implements a trait of hook points. Every method
but `uses` has an empty default. The signatures are a sketch, which the first
module to use a hook settles:

```rust
pub trait RulesHooks: Sync {
    /// The hook points this module uses. The others are never called.
    fn uses(&self) -> HookSet;

    fn setup(&self, game: &mut Game<'_, Large>);
    fn turn(&self, game: &Game<'_, Large>, plan: &mut TurnPlan);
    fn before(&self, game: &mut Game<'_, Large>, event: &mut Event<Large>);
    fn after(&self, game: &mut Game<'_, Large>, event: &Event<Large>);
    fn actions(&self, game: &Game<'_, Large>, player: Seat, offer: &mut Offers);
    fn act(&self, game: &mut Game<'_, Large>, action: Action, asked: &mut Asked) -> Flow;
    fn state_based(&self, game: &mut Game<'_, Large>) -> Changed;
    fn combat(&self, game: &Game<'_, Large>, declaring: &mut Declaring);
    fn characteristics(&self, game: &Game<'_, Large>, layers: &mut Layers);
    fn outcome(&self, game: &Game<'_, Large>, losers: PlayerSet) -> Option<Outcome>;
}
```

| Hook              | When it runs                                         | Who needs it                                                               |
| ----------------- | ---------------------------------------------------- | -------------------------------------------------------------------------- |
| `setup`           | Decks are shuffled, opening hands are not yet drawn  | Planechase's first plane, an adventure's starting permanents, conspiracies |
| `turn`            | A turn's steps are being laid out                    | Two-Headed Giant's shared turn, the scheme an archenemy sets in motion     |
| `before`, `after` | Around each event of the pipeline (§8.2)             | Shared life, "whenever chaos ensues"                                       |
| `actions`, `act`  | A player has priority, and when they take the action | Rolling the planar die                                                     |
| `state_based`     | State-based actions are checked                      | A team at 0 life                                                           |
| `combat`          | Attackers or blockers are declared                   | Team blocks                                                                |
| `characteristics` | The layers are computed                              | Alchemy's perpetual changes                                                |
| `outcome`         | A player would lose or the game would end            | A team losing together, one against many                                   |

**How it costs nothing.** `Layout` gains one more type that is `()` in `Small`
and a real store in `Large`, as `Seating`, `Command` and `Ante` are today. A
hook point in the generic rules calls through that type, so in `Small` it
compiles to nothing and `size_of::<State<Small>>()` does not change. In `Large`
it tests one bit of the table, the union of what the game's modules use. Because
hooks exist for one layout only, the trait names `Large` directly and can be
called through a `dyn` reference, so modules add no copy of the rules to
compile. A game with hooks is refused by `Small` the way a game with commanders
is, with a `Misfit` of its own.

**What a hook may do.** The same rules apply as to the engine:

- It changes the game only through the rules library's functions, as a
  `CustomBody` does, so triggers, replacement effects and the layers see the
  change.
- It is a pure function of the game. It reads no clock, file, socket or global,
  because a game must replay from its seed and its choices, and because the
  search calls hooks from every thread. The `rules` crate's Clippy settings
  refuse those functions. A module's `client` crate may use them freely.
- It draws random numbers only from the kernel's chance functions.
- It asks a player through the existing prompt shapes
  (`vellum_rules::interpret::choices`), so the UI and the AI can both answer.
- It counts against the game's budgets (§12.3), so an endless loop stalls the
  game and does not freeze the app.

**Module state.** Each module may keep one value in the `Large` state. It must
be cloned, compared and hashed with the state, since the search does all three.
Two services cover most needs without it:

- **Side piles** are ordered piles of cards beside the game, for each player or
  shared, face up or face down: a planar deck, a scheme deck, conspiracies. The
  kernel shuffles them and tracks who has seen what, so the AI never knows the
  next plane.
- **Marks** are a small number or name on a player or an object, cleared when it
  changes zones unless the module says otherwise.

A module whose state holds something a player must not see says how to redact it
for a viewer, and how to guess it when the AI imagines hidden cards.

**Compiled once.** The functions that hooks call are written for `Large`, not
generic over the layout, and are compiled in the core (`vellum_engine_large`). A
module that called a generic rules function would compile its own copy of the
rules.

**Order.** The mode's hooks run first, then each add-on's, in alphabetical order
of id. The order never depends on what the player clicked first.

A two-player mode with hooks therefore runs in `Large`, with a slower search.
That is accepted for silver-border and custom cards. Commander runs in `Large`
today for a different reason: four decks of 100 cards don't fit 255 objects. A
flat layout that could hold a four-player Commander game is a long-term wish. It
is an engine project of its own, no part of this one, and would change nothing
in the module API.

## Cards

*Designed, not built.*

**What belongs in a module.** A card in the core's card pool is a core card,
whoever writes it. It goes in `engine/cards/` and is held to the core's rules.
What the pool leaves out (**P16** in `docs/engine-architecture.md`) is a
module's card: un-cards, Alchemy cards and cards that only matter during a
draft, along with planes, schemes and invented cards.

A module's cards are files in `modules/<id>/rules/cards/`, one to a card, with
their printed facts in a `cards.tsv` beside them in the format of
`data/card-store.tsv`. The build script that serves the set crates
(`vellum_card_build`) serves these too. Module cards are found only in games
whose mode or add-ons include the module. A name that another card already has
fails a check.

A module card is written with the ordinary vocabulary where that suffices, and
most Alchemy cards need little more. Where it doesn't, there are three escape
hatches, used in this order:

1. **`CustomBody`**, which exists today: Rust code for what an ability does as
   it resolves. It runs in either layout.
2. **A custom condition or trigger**, for an "if" or a "whenever" that data
   can't say. A module card may use these. A core card may not.
3. **A hook**, for a card that changes the game itself.

A game with a card that uses the second or third runs in `Large`. A module card
made only of effect data, or with a `CustomBody`, doesn't force that.

The core's rule that a mechanic for one card means a missing abstraction does
not apply in `modules/`. Neither does the bar for a supported card (§17.3),
which rests on agreement with XMage and Forge: many of these cards have no
counterpart there. A module's cards carry hand-written scenarios for each clause
that its author can reach.

If a core card later needs what a module wrote by hand, the vocabulary gains the
entry because the core card needs it, and the module may then switch to it.

A card with a real printing shows its scan, as core cards do. An invented card
uses the face that `vellum_assets` composes.

## AI

The search runs a module's rules because they are part of the state it plays
forward, so the AI plays legally with no work from the module. The requirement
is that it finishes: `just module check` plays seeded games between agents in
each mode the module defines or supports, and a stall, a panic or an illegal
answer fails it.

A module may help the AI play better. *Designed, not built.* All of it is
optional:

- **An approximation of a card.** Beside a `CustomBody`, the card may give
  ordinary effect data that is close to what the code does, such as "draw two
  cards". The rules never run it. `vellum_search` reads it wherever it would
  have read the ability's own data, so its card values and playouts work as they
  do for core cards.
- **A value for a card**, for one that no approximation fits.
- **A term for the evaluation**, which scores the module's own state for a
  player.
- **An answer for playouts** to a question the module asks. Without one, the
  playout policy answers as it does an unknown question.

Module cards and games are left out of the ladder, the champion benchmarks and
the AI incident reports. Dandân and Commander, as core modules, are not: their
AI is held to the bar that `AGENTS.md` sets for the core.

## User interface

### Screens

A module's screen is a `Feature` (`kit_scene::feature`), the same trait that the
core's screens implement: state, a closed set of messages, `update` and a pure
`view`. It is registered in the module's `client` crate and drawn by the core's
router.

A screen may start a game. It gives the mode, the add-ons, each seat's deck,
player and starting life, and gets a message back when the game ends, with the
result. A draft, a sealed deck event and an adventure are all screens that start
games this way. A tutorial starts a game from a prepared board instead of a
deal, as the playground's examples do.

### Places on the table

During a game a module can fill named places, and draws nothing elsewhere:

| Place       | Holds                                                                 | Built               |
| ----------- | --------------------------------------------------------------------- | ------------------- |
| Badge       | A mark beside a player's life, such as the damage from each commander | In version one      |
| Label       | Text on an object in a zone, such as the commander tax                | In version one      |
| Panel       | A block of elements at the table's edge, such as a tutorial's advice  | Designed, not built |
| Zone        | A module's side pile, drawn as a pile or a spread                     | Designed, not built |
| Prompt part | An illustration or a control added to an existing prompt shape        | Designed, not built |

Each layout profile decides where a place sits, so a module does not know
whether it is on a phone or a desktop, and two modules that fill the same place
share it.

What a place shows comes from the player's view of the game. The `rules` crate
turns the module's state into a small value for each viewer, `PlayerView`
carries it under the module's id, and the `client` crate draws it. As with core
features, the client keeps no copy of the game.

### The canvas

*Designed, not built.*

A canvas is an element that a module's own full screen may contain. Each frame,
the module gives it a list of sprites, meshes and shaders with their parameters,
as plain data. `vellum_render` draws the list. This is the escape hatch for an
overworld map or a minigame. It is not available on the table, where a module
could slow or cover the game.

Shaders are WGSL files in the module. They are compiled for every backend by
`just module check`, so a shader that only works on one platform fails before
review. If one fails on a player's device all the same, the screen closes with
an error.

### Look and wording

What a module puts on the table follows the core's UI rules, including Arena's
wording and the numbered exceptions in [UI Conventions](ui-conventions.md). A
module's own screens use the Amethyst controls and typography, and need not
match anything in Arena. Both are held to the generic UI checks (overlap,
off-screen, reachability) through the module's stories.

### Text and languages

A module brings its own Fluent files, `words/<locale>/*.ftl`, written to the
same conventions as the core's in `data/words/`. `en-US` is required. Any other
language is optional and may be incomplete.

**Typed messages.** Each crate's `build.rs`, which `just module new` writes and
nobody edits, reads the module's English files and generates a `words` module
with one function for each message, taking the variables that the message uses:
`words::chaos_ensues(player)`. A misspelled id or a missing variable doesn't
compile. This is what `vellum_messages` does for the core. Its scanner and
generator (`vellum_messages/build/`) move to a crate that both use. The `rules`
crate and the `client` crate can each have these functions, because prompts and
log lines come from the rules.

**A message that names its module.** The core's message ids are one closed Rust
enum, generated from `data/words/`. A module's ids can't join it, or every edit
to a module's text would rebuild the engine. `Msg` gains a variant that holds
the module's id, the message's id and its named arguments. In JSON it is
`{"module": "planechase", "id": "chaos-ensues", "args": {"player": "Ana"}}`.
Views, recordings, saves and multiplayer therefore carry a module's text as they
carry the core's, and each player reads it in their own language.

**Formatting.** The app gives `Words` the files of every module, and `Words`
keeps a separate Fluent bundle for each:

- Two modules, or a module and the core, can use the same id.
- A message is looked up in the module's file for the player's language, then in
  its English file.
- The core's functions, such as `LIST`, and its rules for numbers, plurals and
  sorting work in a module's files.
- A bundle is built when one of its messages is first shown, so a module that is
  not in use costs nothing.

**Sharing text with the core.** A message can take another message as an
argument, in either direction, so the core's setup page can say "Start {mode}"
with a module's title. The API also offers typed functions for common core
messages, such as Cancel. A Fluent file can refer only to messages and terms of
its own module, so rewording the core never breaks a module.

**Checks.** `just module check` fails on a translation with an id or a variable
that the English files lack, and on player-facing text written in Rust, as the
`literals` check does for the client. The module's stories are also laid out in
the two test languages, `doubled` and `japanese`, which are generated from its
English files.

Card names and rules text are data, not messages, as they are in the core.

## Enabling modules

A module is **compiled in** always and **active** only when something the player
chose needs it. There are three ways it becomes active:

1. **By choosing it.** A mode or an add-on is active for the game it was chosen
   for. A screen module is active while its screen is open, and until the games
   it started have ended.
2. **In Settings.** A Modules section lists the background modules with a switch
   for each. All are off until the player turns one on, unless
   `data/modules.json` says otherwise. The section is hidden while there are no
   background modules.
3. **By default.** Core modules are always available.

**The More pages.** Single Player and Host Game list Draft, the core's formats
and the core modules, then **More**. More opens a page of every other mode. A
mode's setup page has its own More for the add-ons that support that mode, and
Home and Multiplayer have one for screen modules. A module's `module.toml` says
which page lists it. A More button appears only when its page would list
something, so in version one no player sees one.

`data/modules.json` is part of the core, so a module can't promote itself:

```json
{
  "core": ["commander", "dandan"],
  "main_menu": ["dandan", "commander"],
  "on_by_default": [],
  "switched_off": []
}
```

**Multiplayer.** Every player in a room needs the same version of the modules in
use. `WIRE_HASH` covers only the core's messages, so a change to a module
doesn't move it. Joining a room therefore also compares a fingerprint of each of
those modules, which its generated `build.rs` computes from its sources. The
room shows the add-ons that the host chose. A guest whose app must first
download the module's assets does so before they can be ready.

## Background modules

*Designed, not built.*

A background module receives what the player themselves can see: each view of
their own seat with its script, and the result when a game ends. It never
receives hidden cards, and nothing it returns reaches the game.

It runs on a thread of its own, behind a queue. If it falls behind, views are
dropped and results are not, so it can never delay a frame or the AI. It reports
to the player through the existing notices, and usually has a screen as well.

## Saved games and progress

*The first part is in version one. Progress is designed, not built, and must be
built before any module keeps some.*

A module can leave two kinds of data behind. **A game in progress** is the
replay file of one game, which the core writes. **Progress** is what lasts from
one game to the next: an adventure's campaign, a draft that is half finished, a
list of achievements. The core owns the files, the versions and the recovery of
both. A module never writes a save file itself.

One rule covers both, and it is the core's own (`vellum_session::migrate`): **a
change that would stop an old save from working brings a migration with it, in
the same commit.** It applies to every module, not only to the core modules.

### A game in progress

A replay holds decklists, answers and what chance produced, and the game is
played again from them (`docs/engine-architecture.md` §14). That already saves
most of what a module does, because hooks are pure functions of the game. The
replay file gains:

- **the mode's id**, in place of `format`;
- **the modules** the game uses, each with its id, the version of its saves and
  the options chosen for it.

Three things that a module adds need rules of their own:

- **An action a module offers** is recorded by what it does, as every answer is:
  the module's id, a name that the module gives the action, and the objects
  involved in the rules' terms. It is never recorded as a position in a list, so
  an old save still replays after the module offers one more action.
- **Chance** is recorded by the kernel, since hooks have no other source of it:
  a planar die's result, or the first sight of a card in a side pile.
- **Module state** is part of the board that is recorded as each turn begins.
  The core records side piles and marks. A module that keeps a value of its own
  implements `record`, which writes it as JSON, and `restore`, which reads it
  back. Both are required.

The recorded board does two jobs. A replay compares it with the board it
reached, so a module whose rules changed is caught at the turn where the games
part. And where a replay can't go on, the game is rebuilt from the last board
that matched, so the player loses at most a turn and not the game. If a module's
state can't be put back, `State::off_board` names it and that turn is passed
over, as it is for a delayed trigger today.

### Progress

A module declares each kind of save it keeps:

```rust
pub const CAMPAIGN: SaveKind<Campaign> = SaveKind::new("campaign")
    .version(3)
    .migrations(&[v1_to_v2, v2_to_v3])
    .slots(Slots::Many);
```

Its context then offers `list`, `load`, `save` and `delete` for that kind. A
kind has one slot, as achievements do, or many, as campaigns do. Each slot
carries a title and a short summary for the module's list of saves.

A save is one JSON file, `<data folder>/modules/<id>/<kind>/<slot>.json`. The
core writes everything but `data`:

```json
{
  "module": "shandalar",
  "kind": "campaign",
  "version": 3,
  "commit": "3f2a91c07d",
  "savedAt": "2026-12-27T18:04:11Z",
  "summary": {"module": "shandalar", "id": "campaign-summary", "args": {"day": 41}},
  "applied": ["g-7f3a"],
  "data": {}
}
```

**Writing.** Saves go through the writer that replays use
(`vellum_session::writer`). It works on a thread of its own, writes to a partial
file, syncs it, renames it into place and keeps the last three generations. A
crash or a power cut leaves the old save or the new one, never half of one. If a
module saves faster than the disk can write, only the newest waits. The app
flushes the writer when a screen closes, when it quits and when a phone suspends
it.

**Loading.** The core reads the version before it reads `data`:

| The file is                       | What happens                                                                                                                                                |
| --------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| The current version               | It loads.                                                                                                                                                   |
| Older                             | The migrations run in order, each on the JSON. The original is kept as `<slot>.v<n>.json` before the new version is written, in case a migration was wrong. |
| Newer, after the app went back    | It is refused with "made by a newer version", and never overwritten.                                                                                        |
| Unreadable                        | The older generations are tried, newest first. The bad file is moved aside, not deleted, and the player is told what was recovered.                         |
| Of a module the app doesn't offer | It stays where it is, and works again if the module returns. A module's id is never used for another module.                                                |

**What goes in `data`.** Cards are saved by name, and modes, modules and actions
by id, never by a position in a list. Text is saved as a message with its
arguments, so it follows the player's language. A new field with a default needs
no new version, as in the core's replay file. Anything that can be downloaded or
computed again goes in the cache folder.

### A game started by a module

An adventure starts a duel, and the duel's result changes the campaign. These
are two files, and the app can close between writing one and the other. The
player must neither lose a win nor collect it twice.

1. The module saves its progress and starts the game with a key that it has not
   used before. The replay file records the module, the slot and the key.
2. If the app closes during the duel, **Continue** resumes it. If the player
   opens the module first, its context says that a game with this key is still
   in progress, and the module offers to return to it.
3. When the game ends, the core records the result under the key before it tells
   anyone.
4. The core gives the result to the module, now or the next time the module
   opens that slot. The module changes its progress and saves. That one write
   stores the new `data` and adds the key to `applied`.
5. A result whose key is in `applied` is never given again. A result that was
   not yet applied when the app closed is given again. The core keeps results
   for as long as the slot exists, so a save recovered from an older generation
   is given the results that it lacks.

The result says who won, on which turn, and whether the game was edited from the
console. A game that can't be resumed or rebuilt gives the result `Abandoned`,
which is not a loss. The module lets the player play the duel again.

### How saves are tested

Each module keeps `saves/`, a folder of real files that its earlier versions
wrote: games in progress and every version of each kind of progress. Files are
added to it and never changed or removed. `just module freeze <id>` adds the
current ones, from seeded games and from sample values the module supplies.
`just module check` then:

- replays every frozen game to its end and compares each turn's board, under the
  same changes of seed, candidate order and slots that the core's corpus is
  tested with (`vellum_session::perturb`);
- loads every frozen progress file through its migrations into the current type,
  saves it, loads it again and compares the two;
- stops a write at each step (partial file, rotation, rename) and checks that a
  complete save remains;
- closes the app after each step of a game started by a module, and checks that
  its result is applied exactly once;
- compares a fingerprint of the source files that define the saved types with
  the one recorded for the current version, using the code that makes
  `WIRE_HASH`. A type that changed needs either a new version with a migration,
  or a fresh frozen sample that shows the old files still load.

A game that no migration can carry, because a rules fix changes what happens in
it, is listed in the module's `saves/breaks.json` with where it stops matching
and why, as `data/save-breaks.json` does for the core. Progress has no such
list: it can always be migrated.

A core change that breaks a module's frozen saves is handled as any failing test
is ([Breakage](#breakage)).

A bug report sent from a module's screen includes the save that is open, after
the same scrubbing and under the same consent as a replay. Saves are not synced
between devices. Since each is one file with nothing outside it, the player can
export and import it from the module's list of saves.

## The player's decks

*Designed, not built.*

The player's own decks belong to the core, because a deck editor, a draft and a
mode's setup page all use them. A module lists, reads and saves decks through
its context, each labeled with the mode it is for. A deck that exists only
inside an adventure is part of that adventure's progress.

## Downloaded assets

*Designed, not built.*

Files of up to 256 KiB in total may sit in the module's directory. Anything
larger is listed in `assets.json` and downloaded:

```json
{
  "files": [
    {
      "path": "planes/academy-at-tolaria-west.webp",
      "bytes": 184320,
      "sha256": "…",
      "license": "CC-BY-4.0",
      "sources": ["https://github.com/contributor/art/releases/download/v1/tolaria.webp"]
    }
  ]
}
```

- **The contributor hosts the files.** GitHub release files are a good free
  choice. A file may have several sources, tried in order.
- **The owner may host some.** For a small set of files that he decides are
  worth it, `just module publish-assets` puts them in the release bucket under
  their hash, beside the app's own files, and adds that address to `sources`.
  The project doesn't promise this to anyone.
- **Every file is checked** against its size and SHA-256, whatever the source,
  and one that doesn't match is refused. The download code is the updater's
  (`vellum_update`), which resumes partial files.
- **The player is asked first.** The page shows the total size and the name of
  each host, because that host will see the player's address. Nothing is
  downloaded for a module that hasn't been opened.
- **A file has a license** that allows its use here. Vellum bundles and hosts no
  Wizards of the Coast artwork. Card images come from where core card images do.

Assets are stored once by hash in the cache folder, and Settings shows how much
space each module uses with a button to delete it.

## Failures

A module must not take the rest of the app down with it:

- **A panic in a module's screen, table place or background thread** is caught
  where the core calls the module. The screen closes or the place empties, the
  player sees a notice that names the module, and the module stays off until the
  app is next started. What it held in memory is discarded, and its last save is
  untouched.
- **A panic in a rules hook or a card** is treated as an engine panic is today,
  since the game can't go on. The replay is kept.
- **A failed or missing asset** leaves the module closed, with the reason and a
  button to try again.

Crash reports and bug reports name the modules that were active, so a fault can
be told apart from one in the core.

## Building and landing a module

In the week to December 27, 2026, 1,145 landings passed their gate. The median
gate took 14.2 minutes, and one in ten took over 45. Being small doesn't help
much: the 61 landings known to have changed only card files took 17.6 minutes at
the median. A card's own crate builds quickly, but `vellum_cards` links every
card, and the session, the command line, the app and their tests are built on
top of that. The last rebuild count of a one-line edit to a card compiled 79
crates.

A module has nothing built on top of it. **The target is a median gate under two
minutes for a landing that changes only a module.**

| Before it lands                                                        | Compiles                               |
| ---------------------------------------------------------------------- | -------------------------------------- |
| Formatting, the commit subject, the source rules and `module-boundary` | Nothing                                |
| Clippy on the module's crates                                          | The module                             |
| The module's tests, frozen saves and a few seeded games of each mode   | The module, linked to the built core   |
| The module's stories through the UI checks                             | The module, linked to the built client |

That is the whole gate. The first row reads only the files that changed, and no
Python test runs. The app with every module linked, its start-up test,
`module-idle` and the core's own suites run afterwards, in tip verification and
the release train, as they do for any landing. A failure there gets a ticket or
a revert as usual.

### What this needs

Each of these was checked against the repository as it is. Any one of the first
seven left out brings the core back into a module's landing. The last two are
about checks that compile nothing and still take most of two minutes.

1. **No core package depends on a module** ([The registry](#the-registry)). The
   app's `vellum` program is in the same package as the client library today, so
   linking the registry there would rebuild the library with every module. The
   program moves to a package of its own, as `vellum_cli_main` already is for
   the command line. The programs that the core's checks run (`vellum_cli`,
   `vellum_inspect`, `record`) link no module.
2. **A module's tests build the core with the same features as the core's own
   tests do.** Cargo compiles a package again for each different set of
   features. An experimental module whose test program linked `vellum_session`
   without them compiled nine core crates again, in 101 seconds. With the same
   features, it compiled only itself, in one second. `vellum_module_testing` and
   its client counterpart turn on the right features, so no module has to know
   them.
3. **A module's dependencies leave the core's alone.** The same module, given
   one more feature of `serde_json`, compiled eight core crates and the
   workspace-hack crate again, in 95 seconds. Every other build in the workspace
   would do the same once `just workspace-hack` had copied that feature into its
   tables. So modules are left out of the tables that `just workspace-hack`
   writes, and `module-boundary` compares the versions and features of the
   core's dependencies before and after the change. If a crate would alter one,
   the alteration goes into the core first, as a change of its own that is
   checked as a core change. Most crates alter nothing.
4. **Ignite reads only the part of `Cargo.lock` that a check depends on.** Today
   the whole file is an input of every Rust check, so adding a module or a
   dependency would bring all of them into the gate. Each check should hash only
   the entries that its packages reach. The root `Cargo.toml` is also an input
   of every Rust check, but it changes only once, to add `modules/*/rules` and
   `modules/*/client` to its members.
5. **`vellum_cards` stops watching `Cargo.lock`.** Its build script does so to
   notice a new set crate, which makes any change to the lock file rebuild it
   and everything above it. It should watch something that only a new set crate
   changes.
6. **Nothing a module declares is generated into a core crate.** Modes, messages
   and actions are ids in text, and a module's cards are in its own table. A
   core enum with an entry for each would rebuild the engine whenever a module
   changed.
7. **Module checks are families of their own** in `ignite/checks/`, always run
   for a change under `modules/<id>/`. The core's families (`rust`, `clippy` and
   the `client-` ones) never select a package under `modules/`.
8. **The source rules read only the module's files.** The first version of this
   document compiled no Rust, and its landing still took 205 seconds. The
   `source` family spent 90 of them, against a budget of 30, because most of its
   22 rules read far more than the files that changed. For a one-file change
   under `modules/`, run one after another, the rules took 38 seconds with the
   files already in memory. The four that judge only changed files
   (`landing_changes` in `tools/src/vellum_tools/ignite/rules.py`) took half a
   second or less each, and `card-names` took nine seconds. Every rule that
   judges each file by itself should use `landing_changes`. A rule about the
   engine, the card pool or Phase drafts should not run for a module at all. The
   full scan still runs at the tip.
9. **The Python tests stay out of a module's landing.** They test the tools, not
   modules. Listing them took 29 seconds of that same landing, before any of
   them ran. For a change that touches only `modules/`, the registry and
   `Cargo.lock`, the gate should leave out the `pytest` family before listing
   it. The few tests that read the whole workspace, such as
   `test_workspace_hack.py` and `test_shared_units.py`, run at the tip. In the
   landing, `module-boundary` makes the comparison of dependencies that matters
   to a module.

### When the core is still compiled

- **In a new build tree.** Ignite copies one that is already built when it can.
  An outside contributor's first build compiles everything.
- **When a ticket is over 12 hours behind `staging`.** A landing is checked on
  the commit its ticket started from, so what landed since isn't compiled. Past
  12 hours (`max_base_age_hours`) the ticket is moved to the tip, and the tree
  compiles what changed.
- **When a module is listed in another's `needs`.** The change compiles both.
  The other module's tests run at the tip.

### What modules cost a core change

A core change must keep every module compiling, so its gate runs Clippy on the
modules whose API crates it reaches, and runs no module's tests except those of
the core modules. Splitting the API crates keeps that number down: a rules edit
reaches only the modules with custom code.

### Proving it

- `module-boundary` reads the dependency graph and refuses a core package that
  depends on a module.
- Two named edits, `module-rules-body` and `module-client-body`, join the
  rebuild counts in `ignite.toml`. `ignite rebuild` names every crate that an
  edit compiled, and for these it may name only the module's own.
- The efficiency dashboard shows the median gate of landings that change only
  modules, beside the median of the rest.

## Keeping the boundary

Three checks hold what this document promises. They are declared with the other
checks in `ignite/checks/`, and `just module check` runs the first for a
contributor.

**`module-boundary`.** A module change touches `modules/<id>/` and the files
that tools generate from it, and nothing else: the registry and `Cargo.lock`. No
core package may depend on a module, and a module's dependencies may not change
the version or features of one the core uses. A core change that edits a module
to keep it compiling says so with an `Adapts-Modules:` line in its commit body,
and the check refuses a mixed change without one. The check also refuses, in a
module's directory:

- a dependency on any workspace crate but the API crates and the modules named
  in `needs`;
- a `build.rs` that differs from the one `just module new` writes, since it
  would run on the machine of anyone who compiled it;
- an `AGENTS.md`, a `CLAUDE.md` or a skill, which an agent reviewing the module
  would read as instructions.

**`module-idle`.** With every module compiled in and none active, the size of
`State<Small>` is unchanged and a frame of the client does the same counted work
(`data/client/budgets.json`) as with an empty registry. The count gate covers
the engine, and its benchmark programs link no module at all.

**`module-build`.** Compiles every module on each platform it supports, and the
app with all of them linked. It runs at the tip, not in a landing.

### Changing the API

An API change is a change of its own. It lands before the module that wants it,
and its reviewer looks only at the API. Its description answers three questions:

1. What can't be built without it, and why does no escape hatch do?
2. Which two plausible modules would use it?
3. What does it cost a game that doesn't use it? The answer must be nothing,
   shown by the count gate and `module-idle`.

Removing or changing an item needs the same change to update every module.

### Breakage

| What broke                           | Core module           | Any other module                                                            |
| ------------------------------------ | --------------------- | --------------------------------------------------------------------------- |
| A core change stops it compiling     | The change can't land | The change can't land. Its author fixes the module, which sees only the API |
| A core change fails one of its tests | The change can't land | It lands. Verification at the tip of `staging` files a ticket               |
| The module's own change fails        | The change can't land | The change can't land                                                       |

If that ticket is still open 14 days after it was filed, the module's id is
added to `switched_off`. The app stops offering it, and its saves and its code
stay where they are. Fixing the test takes it off the list.

## Contributing a module

**The project's own modules** are written like any other change to the
repository: `ignite start`, a build tree, and `ignite land`. They use
`just module new` and the checks above, and skip the rest of this section.

**An outside contributor** has no access to Ignite and sends a pull request:

1. `just module new <id>` writes the directory. `just module check <id>` builds
   it, runs its tests, draws its stories through the UI checks and plays its
   seeded games. Both need only Rust, `uv` and `just`, with no access to Ignite.
2. The contributor opens a pull request. A GitHub Actions job runs the same
   `check` on GitHub's machines. It uses the `pull_request` event with a
   read-only token and no secrets, since it runs code nobody has read.
3. Someone on the project reviews the module. `modules/AGENTS.md` lists what to
   look for. A request for anything outside `modules/<id>/` is a separate
   change, made by the project and landed first.
4. `just module adopt <pull request>` brings the reviewed commit into a build
   tree under a ticket, keeping its author. It takes the exact commit that was
   reviewed, so a later push to the pull request is not picked up. From there it
   is checked and landed like any other change, and the pull request is closed
   with a link to the landed commit.

## Coverage

Whether the API holds for the modules we expect. "Fast" means that the game can
run in `Small`.

| Module                 | Kind               | What it uses beyond a screen or a mode                                                      | Fast                 |
| ---------------------- | ------------------ | ------------------------------------------------------------------------------------------- | -------------------- |
| Dandân                 | Mode               | Nothing                                                                                     | Yes                  |
| Commander              | Mode               | Badge and label                                                                             | No: over 255 objects |
| Two-Headed Giant       | Mode               | `turn`, `before`, `combat`, `state_based` and `outcome` hooks; a badge for the team's life  | No: four seats       |
| Archenemy              | Mode               | A side pile, `turn` and `outcome` hooks, a zone                                             | No                   |
| Planechase             | Add-on             | A side pile, `setup`, `actions` and `after` hooks, its own cards, a zone, downloaded art    | No                   |
| Conspiracy             | Add-on, screen     | A draft, a side pile, the `setup` hook, its own cards                                       | No                   |
| Silver-border cards    | Add-on             | Its own cards, all three escape hatches, panels and prompt parts                            | Not required         |
| Alchemy cards          | Add-on             | Its own cards, marks, the `characteristics` hook                                            | Some games           |
| Deck editor            | Screen             | The player's decks, the card store, each mode's `validate`                                  | Yes                  |
| Booster and cube draft | Screen             | Starts games; the player's decks. Drafting with other people needs messages between players | Yes                  |
| Sealed deck            | Screen             | As a draft                                                                                  | Yes                  |
| Adventures             | Screen             | The canvas, progress, downloaded art, games with chosen life and boards                     | Without `setup`      |
| Lobby                  | Screen             | Sockets of its own, and the core's rooms by invite                                          | Yes                  |
| Achievements           | Background, screen | Views and results, progress, notices                                                        | Yes                  |
| Tutorial               | Mode               | Games from prepared boards, a panel                                                         | Yes                  |

Two of these are the least certain:

- **Two-Headed Giant** changes who has priority and who shares a turn, in code
  that assumes one active player. It may turn out to need a kernel mechanism, as
  Commander did, and not only hooks.
- **Drafting with other people** needs a way for modules in one room to send
  each other messages, which the multiplayer link doesn't offer.

## Version one

Version one moves Dandân and Commander into modules and builds only what they
use. The work is in this order. Steps 5 and 6 don't depend on each other.

1. **The skeleton.** `vellum_module`, `vellum_module_client` and the two testing
   crates, `module.toml`, the registry, `just module new`, `sync` and `check`,
   and the `module-boundary` and `module-build` checks. Also everything in
   [What this needs](#what-this-needs): the app's program in its own package,
   the module check families, the two changes to how `Cargo.lock` is read, and
   keeping the source rules and the Python tests to what a module's landing
   needs. Done when a change to an empty module made by `new` lands in under two
   minutes without compiling a core crate or running a check outside it. Adding
   the module must also compile no core crate.
2. **`Format` as a value** in the kernel, with today's three formats built from
   it. Done when no pinned decision has moved and Dandân's count is within 0.1%.
3. **Modes by id** in the protocol, the session, replays, rooms and the start
   screen. The replay file gains the mode and the list of modules, with a
   migration for older files. The core's frozen corpus holds only two-player
   games from before saves named a format, so this step starts by freezing
   Dandân games and Commander games, at two and at four seats, on the build
   before the change. Done when those and the whole corpus still replay.
4. **Module text**: the shared generator, the new `Msg` variant and a bundle for
   each module in `Words`. **Badges and labels** as places on the table.
5. **`modules/dandan`.** Done when "What must not change" holds, the saves
   frozen in step 3 are in the module's `saves/` and replay there, an edit to
   the module compiles no core crate, and `Format::SHARED_DECK` is gone.
6. **`modules/commander`.** Done when a four-player game plays to its end from
   the app, by the same screens as before, its frozen saves replay and its edits
   stay as cheap as Dandân's do, and `Format::COMMANDER` is gone.
7. **The More pages** and the Settings section, each with a story, hidden while
   empty; `data/modules.json`; and the `module-idle` check.
8. **The contribution path**: the GitHub Actions job, `just module adopt`, and a
   link to `modules/AGENTS.md` from the README.

**What version one does not prove.** Neither module uses a hook, a card of its
own, the canvas, progress, a background thread or a download. Those sections are
contracts on paper. The first module that needs one builds it, as an API change
that lands before the module does, and corrects this document. Planechase is the
best first candidate, since it uses hooks, side piles, cards, a zone and
downloaded art together.

## Alternatives considered

- **A Cargo workspace for modules.** Module changes would never touch the core's
  lock file. But Cargo can't share compiled crates between workspaces, so every
  tree would compile the core twice.
- **Hooks in `Small`.** Every duel would test a bit at each hook point and copy
  a larger state for each playout, for the sake of games that don't need the
  speed.
- **Compiling the rules once for each module.** The fastest at run time, but the
  rules are already the slowest crates to build, and each module would build
  them again.
- **Driving the engine from outside**, with a module editing the state between
  steps. It needs no hooks, but a module couldn't act inside a step, and the
  AI's search would not know its rules.
- **Moving the shared zones and the command zone out of the kernel.** The purest
  boundary. It would make Dandân slower and require hooks that redefine who owns
  a card.
- **One module for each game.** Simpler, but Commander with Planechase would
  need a module of its own.
- **Direct access to the GPU.** It ties modules to the renderer's internals, and
  a module's screen could no longer be tested without a window.
- **Assets in Git LFS.** Every clone and build tree would carry them, and old
  versions would stay in the history.
