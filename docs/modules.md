# Vellum modules

A **module** is a directory under `modules/` that adds something to the game,
such as a format, a set of cards, a screen or a single-player adventure, without
changing any other part of the repository. This document is the design of the
module system: what a module may do, the API it is written against, how the
player turns it on, and how a contribution is checked and landed.

[`modules/AGENTS.md`](../modules/AGENTS.md) holds the working rules for someone
writing or reviewing a module. This document holds the reasons.

**Status.** The static module APIs, test fixtures, scaffold and registry
generator are available. [Version one](#version-one) lists the remaining work,
including the app wiring and isolated checks. Sections marked *designed, not
built* describe a contract that the first module to need it may change.

## Goals

1. **Outside contributors can extend Vellum without knowing the rest of it.** A
   reviewer who reads a module's directory has read the whole change. Nothing it
   does can slow down, break or complicate a game that doesn't use it.
2. **A module lands by itself, in about the time its own code takes to build.**
   Landing a change to a module recompiles none of the core and runs no check
   that belongs to anything else. This holds for the project's own modules as
   much as for a contributor's, and is a reason to move a feature into a module.
3. **A module needs no change outside its directory.** The API exposes existing
   engine operations. A module can supply code for behavior the ordinary
   vocabulary cannot express.
4. **An inactive module does no work during play.** The engine keeps no state
   for it. Neither the search nor the renderer looks it up or calls it.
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

| #   | Decision                                                                                                                                                                                          | Reason                                                                                                                                                                                  |
| --- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| M1  | Only `Large` has rules hooks during play. Both layouts support setup.                                                                                                                             | A game in `Small` needs no hook storage or dispatch. Setup ends before ordinary play begins.                                                                                            |
| M2  | A mode without hooks uses `Small` whenever the resulting position fits. Dandân always does.                                                                                                       | The AI copies the state for each playout. A module that only arranges the position has no reason to change that state layout.                                                           |
| M3  | The kernel keeps "a shared library and graveyard" and "a command zone with commanders" as general mechanisms. The Dandân and Commander modules own everything else.                               | More than 35 kernel and rules files handle shared zones or commanders. Moving those rules into hooks would push Dandân into `Large` and rewrite working code for no gain to the player. |
| M4  | A game has one mode and any number of add-ons. An add-on names the modes it supports.                                                                                                             | Commander with Planechase is a normal way to play. Declared pairs are the only ones that need testing.                                                                                  |
| M5  | A module's cards use custom Rust code where the card vocabulary can't express them. A module never adds a vocabulary entry.                                                                       | An entry is compiled into every game's interpreter and read by the AI, the renderer and the scenario generator. A joke card must not cost them anything.                                |
| M6  | In a module's game the AI must play legally and finish. Card knowledge is optional. Core modules keep the core's bar.                                                                             | The AI can't read Rust code as it reads effect data. Requiring strong play would mean that every contributor has to understand the search.                                              |
| M7  | A module draws with the toolkit, fills named places on the table, and may draw freely on a canvas in its own screens. It never sees `wgpu`.                                                       | The headless tests depend on a frame being plain data. A canvas gives an adventure map its freedom without tying modules to the renderer.                                               |
| M8  | Modes and add-ons are enabled by choosing them. Background modules are enabled in Settings.                                                                                                       | The player decides what to play, not what to install. Achievements must already be on before the game they count.                                                                       |
| M9  | The API is changed by a change of its own, reviewed apart from the module that wants it.                                                                                                          | The API is the one part of a module that every other part of the repository pays for.                                                                                                   |
| M10 | A core change must compile every affected module. It runs the fast tests of affected core modules and any modules it edits.                                                                       | An incompatible API change breaks the build. Unedited outside modules run their tests at the tip.                                                                                       |
| M11 | Outside contributors send GitHub pull requests, and nothing from one runs on the project's machines until someone has read it. The project's own modules go through Ignite like any other change. | Outside contributors have no access to Ignite, and a pull request can contain anything. Neither is true of the project's own sessions.                                                  |
| M12 | Large assets are downloaded when a module is first opened, from an address the contributor provides, and checked against a hash in the repository.                                                | The app stays small, and the project is not a hosting service. The owner may host a small set of files for a module he especially wants.                                                |
| M13 | Every save a module makes goes through one service, with a version, a chain of migrations and frozen samples. Every module keeps its old saves working.                                           | A player may put weeks into an adventure. Saves written by hand in each module would each lose data in their own way.                                                                   |
| M14 | A module's text is in its own Fluent files, with ids of its own.                                                                                                                                  | A contributor can translate a module without touching `data/words/`, and two modules can't clash.                                                                                       |
| M15 | Only the app links the registry. Core libraries, tools and tests have no module dependencies.                                                                                                     | Cargo rebuilds every package above a changed one, and Ignite reruns its checks.                                                                                                         |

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
    saves/             small examples of each save format
    stories/           UI states to check and draw
    assets.json        files to download, if any
```

A module has a `rules` crate, a `client` crate, or both. They are separate
because a build of the engine compiles no client crate, and the AI runs module
rules in programs that have no window.

`module.toml` holds what the app needs before it runs any of the module's code:

```toml
id = "sample-mode"           # the directory's name; never changes once released
title = "title"              # a message in words/
authors = ["A Contributor"]
kind = ["mode"]              # empty until the rules crate exports MODE
client = true                # opt in when the client crate exports REGISTRATION
needs = []                   # must be empty in version one
platforms = []               # empty means all five
```

Supported platform names are `android`, `ios`, `linux`, `macos` and `windows`.
An empty `kind` adds no mode. The only supported kind is `mode`. Add-ons, screen
registrations, background registrations and custom menu placement remain
provisional.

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
  `client` crate. It defines the registration of seat badges and object labels
  and re-exports the protocol view and message types they use. Screen
  registration and context are planned.

`vellum_module_testing` deals a deterministic test position from a game table
and puts the first player in their first main phase. Save samples are planned.
`vellum_module_client_testing` builds idle views from life totals in viewer
order and formats typed messages in English. Both helpers run in memory.

Re-export existing engine operations by name. Narrow an interface when it
protects a specific invariant, such as a player's hidden information. A glob
would publish new items without a change to the API crate.

In version one, modules are independent. A module may name a mode by id, but
`needs` must be empty. The `rules` crate may use only reviewed dependencies.
Adding one requires a separate review of its features and dependencies. The
`client` crate may use other third-party crates. Each needs a license compatible
with Apache 2.0 and a comment in `Cargo.toml` explaining its purpose. A crate
that would change a core dependency needs [one more step](#what-this-needs).

### The registry

`just module new <id>` creates an unregistered rules and client scaffold. Use
`--crate rules` or `--crate client` for one crate. Package names have the form
`vellum_module_<id>_rules` or `vellum_module_<id>_client`, with hyphens in the
id written as underscores.

`just module sync` writes `modules/registry/rules` and
`modules/registry/client`. Each registry lists that role's opted-in
registrations, ordered by id and guarded by their target conditions. The rules
crate exports `pub const MODE: vellum_module::Mode` for a mode. The client crate
exports `pub const REGISTRATION: vellum_module_client::ClientRegistration` for
table contributions. The generated source checks that each descriptor's id
matches the manifest. An empty scaffold adds no menu entry.

`just module sync --check` validates the manifests and verifies the generated
files byte for byte without writing them. The workspace takes its members from
`modules/*/rules` and `modules/*/client`. Update `Cargo.lock` with Cargo after
adding a crate or changing its dependencies.

The `vellum_app` package links both registries for the standalone executable and
the libraries loaded by desktop and phone hosts. The recovery smoke library
links the same assembly. The reusable client stays independent of the
registries. The app will supply menu metadata to the client and pass the
selected mode to the session. The search receives an ordinary game position. The
command line, `vellum_cli`, links no module because the card checks build it.
Core tests of shared zones and commanders build their own `Format` and use the
lists in `docs/sample-decks/`.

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
- **`validate`** takes a decklist and read-only card facts. It returns all
  violations as typed messages. The setup page, deck editor and room share it.
- **Setup** may replace deck choices and assign decks from the seed. The core
  checks that the resulting position is structurally valid. The module decides
  which choices its format permits. The setup page saves the player's selected
  options with the game.

For solo games the session calls `Mode::prepare` after assigning and shuffling
the decks, before the first decision. Both `Setup::place` and `Setup::enter`
take the first matching card from the top of the specified player's library. Use
`place` for the hand, battlefield, graveyard, exile or top of the library. Use
`enter` for a permanent that enters through the rules. For example, placing a
creature on the battlefield generates no event. Having it enter through the
rules allows its abilities to trigger. A module can ask questions and branch on
the answers. The author owns the sequence and decides what progress to save. The
session checks each answer to `Setup::choose` against the offered candidates. A
caller can supply human answers with `Sessions::start_mode_with_choices`.
`Sessions::start_mode` takes the first option for humans. Computer seats use the
mode's setup policy. An empty list fails setup. The replay records the completed
operations and answers. It repeats `Setup::shuffle_library` from the kernel seed
without calling the module.

Setup is deterministic. Given the same inputs, player choices and random results
from the kernel, it must produce the same starting position. For example, let a
player choose a card to put into their opening hand, then shuffle the rest of
their library. Run that setup twice in memory with the same inputs. Compare the
assigned decks, starting positions and first decisions.

Keep setup in the session. Both layouts can use these operations. Once the
module hands the game to the engine, the setup procedure is gone. Choose `Small`
whenever the position fits and the game needs no hooks. Changing a starting hand
this way leaves the ordinary opening hand rule unchanged.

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

**What must not change.** Dandân and Commander stay in the main list of Single
Player and Host Game. Check the seat limits, deck roles and menu entries
directly. A test passes Dandân's deck and format to the layout selector and
expects `Small`. Its mode cannot register hooks.

A table's hash covers its format. The change that replaces `Format`'s byte
either keeps the hashes of today's three formats or updates the pins that hold
them once, and says so.

## Rules hooks

*Designed, not built. Dandân and Commander use no hooks.*

The `setup` method below initializes rules that remain active during play. A
module that only prepares the starting position uses the
[mode setup operations](#modes) in either layout. Even an interactive setup
needs no hook.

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

| Hook              | When it runs                                         | Who needs it                                                           |
| ----------------- | ---------------------------------------------------- | ---------------------------------------------------------------------- |
| `setup`           | Decks are shuffled, opening hands are not yet drawn  | A plane or conspiracy whose rules continue during play                 |
| `turn`            | A turn's steps are being laid out                    | Two-Headed Giant's shared turn, the scheme an archenemy sets in motion |
| `before`, `after` | Around each event of the pipeline (§8.2)             | Shared life, "whenever chaos ensues"                                   |
| `actions`, `act`  | A player has priority, and when they take the action | Rolling the planar die                                                 |
| `state_based`     | State-based actions are checked                      | A team at 0 life                                                       |
| `combat`          | Attackers or blockers are declared                   | Team blocks                                                            |
| `characteristics` | The layers are computed                              | Alchemy's perpetual changes                                            |
| `outcome`         | A player would lose or the game would end            | A team losing together, one against many                               |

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

The AI must be able to finish a game and make only legal choices. For a module's
own setup questions the author may set `Mode::policy`. Its `SetupQuestion`
contains the deciding seat, the sorted names of known cards in that hand, the
library size, the prompt and the candidates in order. The session chooses the
first candidate if the policy is absent or returns a number or an invalid index.
Ordinary decisions during play still go to the usual AI.

Check one decision at a time. Give the policy two positions that differ only in
an unseen card and check that its inputs agree. Exercise a missing policy, an
invalid answer and a single legal option. These examples check the choice
contract. They cannot guarantee that every game ends.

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

Core modules keep the core's standard of AI play. The ladder and AI incident
reports include Dandân and Commander and leave out other modules.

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

Declare the table contributions in a static `ClientRegistration`. It has an
optional seat badge provider and an optional object label provider. Each reads
one viewer's `PlayerView` and uses that view's seat or object identifiers. A
registration with neither provider adds nothing to the table.

A contribution can appear on a seat’s plate, on its phone pager badge, or on
both. Commander supplies a plate on the recipient’s seat for each source of
damage. The phone pager instead totals the damage dealt to the viewer by
commanders owned by that opponent. The tax label uses the slot in the visible
command zone, so another commander in the same seat can have a different tax.
The table still owns the layout. The existing `commander-pod-4-damage` and
`commander-pod-4-command` stories describe those placements.

### The canvas

*Designed, not built.*

A canvas is an element that a module's own full screen may contain. Each frame,
the module gives it a list of sprites, meshes and shaders with their parameters,
as plain data. `vellum_render` draws the list. This is the escape hatch for an
overworld map or a minigame. It is not available on the table, where a module
could slow or cover the game.

Shaders are WGSL files in the module. If a shader fails on a player's device,
the screen closes with an error.

### Look and wording

What a module puts on the table follows the core's UI rules, including Arena's
wording and the numbered exceptions in [UI Conventions](ui-conventions.md). A
module's own screens use the Amethyst controls and typography, and need not
match anything in Arena. Each screen and table place has a story. The module
check verifies that the registration names an existing story.

### Text and languages

A module brings its own Fluent files, `words/<locale>/*.ftl`, written to the
same conventions as the core's in `data/words/`. `en-US` is required. Any other
language is optional and may be incomplete.

**Typed messages.** Each crate's `build.rs`, which `just module new` writes and
nobody edits, reads the module's English files and generates a `words` module
with one function for each message, taking the variables that the message uses:
`words::chaos_ensues(player)`. A misspelled id or a missing variable doesn't
compile. The core and module build scripts use `vellum_messages_build`. Both
crate roles generate their constructors from their own module's English files.
The functions produce a `ModuleMessage` with the module ID, local Fluent key,
and named arguments. Convert it to a `Msg` with `.into()`, or pass it directly
as an argument to another message.

**A message that names its module.** The core's message ids are one closed Rust
enum, generated from `data/words/`. A module's ids can't join it, or every edit
to a module's text would rebuild the engine. `Msg::Module` holds the module's
id, the message's id and its named arguments. In JSON it is
`{"module": "planechase", "id": "chaos-ensues", "args": {"player": "Ana"}}`.
Views, recordings, saves and multiplayer therefore carry a module's text as they
carry the core's, and each player reads it in their own language.

**Formatting.** `Words::with_modules` takes a slice of `ModuleWords`. Each entry
pairs a module id with a function that returns its compiled Fluent files for a
language tag, or an empty slice for a missing translation. The returned
formatter shares the core bundles and keeps a separate cache for that set of
modules.

- Two modules, or a module and the core, can use the same id.
- A message is looked up in the module's file for the player's language, then in
  its English file. If neither has the key, the formatter shows `module:id`.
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
`literals` check does for the client. Check the variables and references in the
Fluent source.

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

The app reads `data/modules.json` when building the Single Player and Host Game
menus. `core` names the modes covered by the core module gate. `main_menu`
orders the promoted module modes. Dandân and Commander are available through the
generated rules registry. Commander supplies the ordered decks, the solo and
room assignments, and the deck-construction messages. Legacy requests and core
tests can still read the frozen deck catalog. The core reconstructs the command
zone and any pregame color choices from saved lists. Constructed is a built-in
choice. A mode without a supported descriptor on the current target is omitted.
Only the core file can promote a mode. The other eligible modes appear under
More in catalog order. Single Player opens the selected setup page. Host Game
opens a room. The
[menu stories](../client/crates/app_screens/src/screens/start/stories/module-menus.json)
exercise both lists with and without a deck for an outside mode. A mode adds no
Settings row. Background registrations remain provisional.

```json
{
  "legacy_built_in": [],
  "core": ["commander", "dandan"],
  "main_menu": ["dandan", "commander"],
  "on_by_default": [],
  "switched_off": []
}
```

The module gate checks the policy against the manifests. `switched_off` hides
eligible registrations without deleting their saves. A core or promoted mode
cannot also be switched off. `on_by_default` must stay empty until background
registrations are supported.

**Multiplayer.** The generated rules registry fingerprints each mode's module
directory at build time using module-relative paths and file contents, excluding
Cargo target directories. The guest's first message offers the fingerprints of
its enabled modes. The host checks the room's active module before assigning a
seat or restoring one on reconnect. The core wire and release checks still
apply. Module fingerprints are separate from `WIRE_HASH`.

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

### Checking save compatibility

Keep small JSON examples in `saves/` and declare the supported range in
`saves/schema.toml`. This declaration supports versions 1 and 2.

```toml
first_version = 1
version = 2
migrations = [[1, 2]]
sources = ["rules/src/save.rs"]
```

`first_version` defaults to 1. List each consecutive migration from that version
to the current version. List the module's Rust files that define the saved types
in `sources`. A module whose saved types are defined by the core can omit
`sources`.

Run `just module freeze <id> <sample>` to copy a JSON sample of at most 256 KiB
into `saves/` under a new filename. A sample declares its version with `version`
or, for a core replay, `formatVersion`. Keep a sample for every declared
version. The boundary check compares against the landing base and rejects edits,
moves and deletions of earlier samples. A change to a declared saved-type source
or version needs a new example for the current version. An incompatible change
also needs a version bump and a migration. The local `just module check <id>`
compares uncommitted edits with `HEAD`. Use
`just module check <id> --base <commit>` to include committed edits.

A focused test decodes the affected sample, applies the migration in memory and
checks the resulting fields. For example, a legacy `sharedDeck` save must name
`dandan` and keep the same decklist. This checks the file format without playing
the game.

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

A change to one card can rebuild all the packages above the card pool. A module
should cost about as much to land as its own code costs to build. **The target
is a median gate under two minutes for a module-only change.** Use the times
Ignite already records. The result of a check must never depend on the speed of
the machine.

For an ordinary source edit, Ignite checks the diff and commit, formats and
lints the module, and runs its fast tests. Examples include a deck validator, a
setup choice, a save migration or the data for a badge. The gate skips unrelated
check families before listing them. A change to one function requires no fresh
resolution of the whole workspace.

### What this needs

1. **Only the app links modules.** Move the `vellum` program out of the client
   library's package, as `vellum_cli_main` is separate from the command line
   library. Keep the registry in the final app entry points, including the
   libraries the desktop and phone hosts load. `vellum_cli`, `vellum_inspect`
   and `record` stay independent.
2. **Reuse the core build.** The two testing crates use the same core features
   as the core's own tests. Exclude modules from `just workspace-hack`. If a
   dependency would change a core package's version or features, make that
   change separately in the core first.
3. **Track the inputs a package uses.** Add `modules/*/rules` and
   `modules/*/client` to the workspace once. Hash the lock entries reachable
   from each check's packages. In `vellum_card_build/src/generate.rs`, have
   `vellum_cards` watch the list of set crates instead of `Cargo.lock`.
4. **Generate module data inside the module.** Keep its messages, actions, cards
   and modes out of generated core types and tables.
5. **Select module checks by path.** Give modules their own families in
   `ignite/checks/`. Exclude their packages from the core Rust, Clippy and
   client families. Use `landing_changes` in
   `tools/src/vellum_tools/ignite/rules.py` for rules that judge individual
   files. Skip unrelated engine, card, Phase and Python checks before discovery,
   including the `pytest` listing.

An empty build tree still has to build the core. When a ticket moves to a newer
base, Cargo may also need to compile changes made since the previous build.
Neither case changes which checks the module itself requires.

### What modules cost a core change

Run Clippy on every module affected through its API crates. Run the fast tests
of affected core modules and every module the change edits. Other affected
modules run their tests at the tip. A mixed change always takes the normal core
gate, even if the commit explains every adaptation.

## Keeping the boundary

Use source analysis, package metadata, type checks and small fixtures. Run each
check when its inputs change. The checks below are part of the design.
`just module check <id>` shares the module checks with Ignite.

### Ownership and dependencies

`module-boundary` compares the entire diff with the landing base, including both
paths of a rename. Only one `modules/<id>/` directory and its generated outputs
qualify for the module gate. Compare the registry with the output of
`just module sync` and reject unrelated changes to `Cargo.lock`. A generated
path alone is no evidence that the change was generated.

A core change that adapts modules names them in `Adapts-Modules:` and explains
why. Check that each named module uses an API or core dependency that changed.
Reviewers judge whether the adaptation was necessary. No second build is needed.
Recheck the classification if Ignite replays the change on a new base.

The same check enforces three rules.

- Each crate uses only the workspace APIs for its role. Check aliases, features
  and target conditions. Only tests may use the testing APIs. Only the generated
  build script may use the shared generators.
- Reject a nonempty `needs`, a dependency on another module or an unreviewed
  rules dependency. Check resolved package identities, including transitive
  dependencies, and the features used by core packages. Cache these facts by the
  manifests, lock entries, target, features and policy that determine them.
- Reject a custom or modified build script, a local source path that escapes the
  module, an `AGENTS.md`, a `CLAUDE.md` or a skill.

Lint the rules crate for access to the clock, files, the network and random
numbers outside the kernel. Review new dependencies separately. A lint on a
caller cannot establish what arbitrary library code does.

### Work during play

`module-idle` checks where the code can run. Only the app entry points can reach
the registry. Resolve the chosen mode and its active callbacks once at setup.
Pass the table only its active contributions. Load a module's text when it is
first used. A small fixture registers an inactive module whose callbacks fail if
called. Selecting a different mode must leave those callbacks out of the game
and its table view.

Keep the kernel's existing compile-time assertion on the size of `State<Small>`.
Keep setup state out of both engine layouts. If hooks are added, the hook store
for `Small` must be `()` and dispatch must exist only for `Large`. Check the
dependency graph for paths from search, rules or frames to the registry. Keep
the registry type private to the app. The session receives only the selected
mode and the active contributions. A source check rejects a registry field on a
game or frame. These checks catch access to inactive modules. They cannot rule
out extra work inside a permitted call.

### Testing the checks

Use a small package graph and fake check adapters in Ignite's existing gate
tests. Assert which families it **lists**, which packages it **builds** and
which tests it **runs**. A check skipped after listing can still make a landing
expensive.

| Change in the fixture                                           | Expected result                                                |
| --------------------------------------------------------------- | -------------------------------------------------------------- |
| Add a module or edit its source                                 | Only that module's checks and packages are selected.           |
| Change a dependency that alters a core feature                  | The boundary check rejects the change.                         |
| Edit a generated file by hand or move a file outside the module | The change fails the module boundary.                          |
| Change an API used by a core module and an outside module       | Both compile. Only the core module's tests run in the landing. |
| Adapt an outside module alongside its API                       | The core gate and the edited module's checks run.              |
| Add an unrelated adaptation trailer                             | The boundary check rejects it.                                 |

Pair each rejection with a valid case. Assert the reason for the rejection. Run
these fixtures when the checks or their inputs change. The tests use the real
selection code with no application build.

### Changing the API

An API change is a change of its own. It lands before the module that wants it,
and its reviewer looks only at the API. Its description answers three questions:

1. What can't be built without it, and why does no escape hatch do?
2. Which two plausible modules would use it?
3. Which types or dependency boundaries keep this work out of games that don't
   use it, and which check would catch a violation?

When removing or changing an API item, update every affected module in the same
change.

### Breakage

| What broke                       | Core module           | Any other module                                                            |
| -------------------------------- | --------------------- | --------------------------------------------------------------------------- |
| A core change stops it compiling | The change can't land | The change can't land. Its author fixes the module, which sees only the API |
| An unedited module fails a test  | The change can't land | The core change lands. Verification at the tip of `staging` files a ticket  |
| The module's own change fails    | The change can't land | The change can't land                                                       |

Tip verification reports one `module-outside:<id>` check across the module's
crates. If its regression is still open after 14 days, an Ignite action queues a
separate core change for an eligible outside module. The worker verifies the
failure and runs `just module switch-off <id>` to add it to `switched_off`
through the usual landing gate. The app stops offering the module and
verification continues. A passing repair can restore it with
`just module restore <id>`. The restoration's gate runs the module's tests. The
module and its saves stay in place.

## Contributing a module

**The project's own modules** are written like any other change to the
repository: `ignite start`, a build tree, and `ignite land`. They use
`just module new` and the checks above, and skip the rest of this section.

**An outside contributor** has no access to Ignite and sends a pull request:

1. `just module new <id>` writes the directory. `just module check <id>` checks
   the boundary, lints the crates and runs the module's fast tests. Both
   commands need only Rust, `uv` and `just`.
2. The contributor opens a pull request. A GitHub Actions job runs the same
   `check` on GitHub's machines. It uses the `pull_request` event with a
   read-only token and no secrets, since it runs code nobody has read.
3. Someone on the project reviews the module. `modules/AGENTS.md` lists what to
   look for. A request for anything outside `modules/<id>/` is a separate
   change, made by the project and landed first.
4. In a clean Ignite ticket checkout, run
   `just module adopt <pull request number> <reviewed commit ID>` with an
   authenticated GitHub CLI. Adoption requires one commit on a base already in
   the checkout and a current maintainer approval for that exact commit. It
   preserves the author's attribution when applying the commit. If the pull
   request needs another change, ask the contributor to update the commit and
   approve the new ID before adopting it.
5. Land through Ignite. With origin's staging ref current, run
   `just module adoption-link <reviewed commit ID> <landed commit ID>` to get
   the link the reviewer can use when closing the pull request.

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
| Adventures             | Screen             | The canvas, progress, downloaded art, games with chosen life and boards                     | Yes, without hooks   |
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

Version one moves Dandân and Commander into modules. It also gives authors
general setup operations and an optional AI policy for module choices. The
author decides how to combine the operations and what progress to save.

1. **The skeleton.** Add `vellum_module`, `vellum_module_client`, the two
   testing crates, `module.toml`, the registry, `just module new`, `sync` and
   `check`. Implement [the build changes](#what-this-needs) and the boundary and
   selection checks. The gate fixtures must cover adding and editing a module,
   including a change that tries to pass itself off as generated.
2. **`Format` as a value.** Build the three current formats from the same
   choices. Check the getters and layout selection against their current values.
   Keep the kernel's assertion on the size of `State<Small>`.
3. **Modes by id.** Use the id in the protocol, session, replays, rooms and
   start screen. Before changing the save schema, retain small examples in the
   old format for Dandân and for Commander with two and four seats. Check the
   migrated ids, seats, decklists and options in memory.
4. **Setup and AI choices.** Support deck assignment, direct placement, rules
   actions and branching on player answers in both layouts. Check repeatability
   with the [small setup example](#modes). Verify that an eligible game stays in
   `Small` and retains no setup state. Test the
   [AI policy and legal fallback](#ai) using only information visible to the
   deciding player.
5. **Module text and table places.** Share the generator, add the `Msg` variant
   and load module bundles on demand in `Words`. Check the typed messages and
   the view data supplied to badges and labels.
6. **`modules/dandan`.** Check its shared deck, free redraw and `Small`
   selection. Keep its save example in `saves/`. Remove `Format::SHARED_DECK`.
7. **`modules/commander`.** Check deck legality, seat counts from two to six,
   commander damage badges and tax labels. Keep its save examples in `saves/`.
   Remove `Format::COMMANDER`.
8. **Menus and activation.** Add `data/modules.json` and `module-idle`. Check
   that the main list still offers both modes and that the More pages and
   Settings section stay hidden while empty.
9. **The contribution path.** Add the GitHub Actions job, `just module adopt`
   and a link to `modules/AGENTS.md` from the README. Add a short `module` skill
   in `.agents/skills/module/` for creating or contributing to a module.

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
