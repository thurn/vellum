# Working in `engine/`

This adds to the root `AGENTS.md`, whose rules all apply here. Read the engine's
code with `just code outline`, `show` and `uses`, as "Reading Rust code" there
says.

The engine and the native client in `client/` are one Cargo workspace, with the
manifest, the profiles and the lock file at the repository root. Run Cargo for
the engine from `engine/`: `engine/.cargo/config.toml` puts its binaries in
`engine/target` and its compiled units in the build directory `target/` at the
root, which the client's builds share. The client's own build and checks are in
`client/AGENTS.md`.

In a build tree, the `cargo` on `PATH` runs through Ignite, which gives the
command cores from the daemon and records it, so a build may wait a moment for
cores before it starts. `ignite run -- <command>` does the same for any other
heavy command.

## Crates and card files

- `crates/vellum_shell` resolves desktop data paths and named profiles.
  `crates/vellum_session` runs the engine session and supplies each seat's view
  and animation script. See `docs/engine-architecture.md` §16.
  `crates/vellum_view` builds those views, prompts, scripts and previews from an
  observation, and `crates/vellum_save` holds saved answers and checkpoints. The
  session re-exports both crates' modules at the same paths.
- `crates/vellum_kernel/src/lib.rs` describes the state and mutator contract,
  and `store_contract.rs` beside it what each store holds.
  `crates/vellum_rules/src/lib.rs` maps rules to their modules, and
  `docs/engine-architecture.md` §16 says where a rule no module implements yet
  belongs. `just citations coverage` lists the rules no module declares.
- `crates/vellum_protocol` owns the shared views, scripts and IPC definitions,
  and the commands between the client and the session.
  `crates/vellum_card_records` supplies shared printing and art records.
- `crates/vellum_messages` generates message IDs and typed `Msg` constructors
  from `data/words/en-US/`. The engine session and protocol send `Msg` values
  and arguments; they do not format player-facing text.
- `crates/vellum_words` is the formatter: it turns a `vellum_messages::Msg` into
  text from the Fluent files in `data/words/`, and does each locale's sorting,
  case, numbers, lists and possessives with ICU4X data for the six shipped
  locales, generated into its `data/icu` by the command in `src/locale.rs`. It
  is the only crate that depends on Fluent or ICU4X.
- Each card is one file, `engine/cards/<crate>/<set>/<card>.rs`, placed by the
  set it was first printed in. `just card path <name>` prints the path. Card
  crates depend only on the shared vocabulary crate.
- Nobody maintains lists of card files by hand. Build scripts
  (`vellum_card_build`) generate each set crate's module list and tables,
  `vellum_cards`' registry from them, and `vellum_card_names`' `names` from the
  card store. A creature whose rules text is only keywords the engine has needs
  no file: its set crate's build writes it from the card store
  (`just card path <name>` says so), and `just card crates` writes the set
  crates.
- Nobody types a mana cost or type line either. Each card face starts from a
  `Printed::` constant generated from the card store, and each card file's
  header comment is generated too (`just card header`). Card files name cards as
  `Card::Counterspell` and import everything with `use crate::prelude::*;`; code
  outside the card files uses `vellum_card_names::names` (also re-exported as
  `vellum_cards::names`).
- The test decks are `decks::TEST_DECKS` and `decks::FORGETFUL_FISH`, the
  80-card shared library of `Format::shared_deck()`
  (`GameTable::new(Format::shared_deck(), &CARDS, [FORGETFUL_FISH, &[]])`).

## Rules the checks hold

Each of these checks explains itself when it fails.

- `file-length`: write source files under 800 lines. A landing is refused above
  860, with exceptions in `data/file-length-allowlist.json`. When one is
  refused, move a part of the file out and leave it under 700 lines instead of
  trimming it to 860. Otherwise don't split a file someone else is editing in
  passing.
- `function-length`: a function's body may have 100 lines of code, where all the
  short arms of a `match`, and all the short entries of a struct, array or macro
  list, count as one line together. It replaces Clippy's `too_many_lines`, so
  don't add that attribute. Longer functions are listed with their counts in
  `data/function-length-allowlist.json`, and may not grow. Split a function that
  is refused.
- `rule-ownership`: each kernel and rules module declares the rules it
  implements in an `Implements:` header (`//! Implements: CR 601, CR 602.2`, or
  `none.` with the reason), cites only those or its parent module's, and marks a
  citation of another module's rule with `see`. Two modules never declare the
  same rule. `CR 400.7 only` claims a rule without its subrules.
- `card-names`: no card names in generic code, with exceptions in its allowlist.
  A card named by one word, such as Remove, counts only as `names::REMOVE`.
- `two-player`: rules, card, search and session code never name the other player
  of two. `Seat` has no `opponent` and no `BOTH`, and `TwoPlayerSeat` and the
  `two_player` module are gone, so the check refuses those names. Ask the game
  state for a player's opponents (`opponents_of`), the defending players
  (`defending_players`), the next player (`next_player`) or everyone in turn
  order (`players_in_turn_order`, `players()`). Never write `Seat::P1` or
  `index ^ 1` in their place ("Players" in `vellum_kernel`'s contract).
- `board-door`: rules code and card code never access the board directly through
  `.board()` or `board::Board`. They change the game state through mutator
  functions ("Mutators" in `vellum_kernel`'s contract).
- `discarded-push`: kernel, rules and card code never ignore a failed push onto
  a fixed-capacity list. If you can argue the list can't overflow, use
  `Queue::push_bounded`, which checks that claim in debug builds. Otherwise
  propagate the `Full` error, which makes the game switch to the slower `Large`
  state representation, which has room to grow.
- `bounded-quantity`: `vellum_search` reads a game number (power, life,
  counters, damage, mana) through `bounded::Quantity` (`.quantity()` or
  `.quantity_i64()`), never `to_i64` or `to_i32_saturating`, so no score's
  arithmetic can overflow in a `Large` game.
- `choice-position`: engine code outside tests builds an answer from a
  candidate's position with `Choice::at(position)`, never `Choice(i as u16)` or
  `u16::try_from`. A cast would wrap a position that is too large round to a
  different candidate; `Choice::at` makes it an answer the engine refuses.
- `clippy`'s `disallowed_methods` (`engine/clippy.toml`): `vellum_rules` and
  `vellum_search` read an object's characteristics through `State` queries, not
  through `CardDef::face`, `CardDef::front`, `Definition::face` or
  `Copiable::face`. A call that really means one printed face (the face being
  cast, the face a card enters with, a token's definition) carries
  `#[allow(clippy::disallowed_methods, reason = "...")]` on its function. The
  same lint refuses the `Bitboard` methods that count a token stack as one slot
  (`docs/engine-architecture.md`, "Copy-on-write token stacks"). An allow hides
  both kinds of call, so check its function for a bare count. `vellum_view`,
  `vellum_cards` with its tests, and `vellum_card_checks` deny it for the counts
  alone, each with a `clippy.toml` of its own.

## Keeping the engine quick to compile

`vellum_engine` compiles the generic code of `vellum_kernel` and `vellum_rules`
for the `Small` layout and `vellum_engine_large` for `Large`, and they are the
slowest crates to build. A function that takes `impl Fn` or `impl FnMut` is
compiled again for every closure passed to it, with everything it passes that
closure to. Take `&dyn Fn` or `&mut dyn FnMut` unless the count gate shows that
the call is on the search's main path. Sort with `vellum_kernel::sorting`, which
compiles much less code than the standard library's sorts do.

A function that returns `impl Iterator` made of several adapters is compiled
again, whole, for each `filter` or `any` a caller adds: wrap what it returns in
`vellum_card::OneAtATime`. Keep the loops of `Bitboard` written out, because the
search runs them all the time and a shared `next` cost 2.5% more instructions.
In `vellum_session`, read and write JSON through `vellum_save::json`, since
`serde_json` compiles a type's reader again for each kind of source.

## Testing rules and cards

- `just test-rust` runs the engine's tests: the workspace less the client's
  packages (`workspace.build_scope` in `tools/src/vellum_tools/workspace.py`).
- While iterating, run only the narrowest Rust test name or module you need,
  naming its package (`ignite test rust:<package>::<test>` or
  `rust:<package>::*<name>*`). Naming the package keeps Ignite from listing and
  building tests in unrelated packages, and passing the tests you want in one
  call avoids repeated `test rust` runs. Do not run `just test-rust` or a broad
  `ignite test rust:` sweep before landing unless a failed `ignite check` or
  `ignite land` tells you to: `ignite land` already runs the affected `rust`
  checks itself and prints what failed.
- While iterating, type-check and lint with
  `ignite run -- just clippy <crate>...` from your build tree, not with
  `cargo check`. Name every crate you edited in one call, and after changing a
  public type or signature, the crates that use it. It checks all targets of
  those crates, denies warnings and reuses dependencies prepared for the Clippy
  gate. As the gate does, it lints `vellum_cards` without the set crates, so
  name each `cards_*` crate you need checked. `ignite run` shows only the last
  30 lines, so search the file that its `output` line names for the other errors
  before you run it again.
- Do not build the `clippy` product (`ignite test clippy:<package>`) as a step
  before landing, even where `ignite prime` says to run your files' lint checks.
  `ignite land` runs that check itself and prints what failed, and the product
  checks every dependent of the packages you edited (minutes of CPU). Run it
  only when a failed `ignite check` or `ignite land` tells you to.
- Every engine package lists `vellum_workspace_hack` among its dev-dependencies
  (the client's list `client_workspace_hack`), so its tests can build alone with
  the dependency features of its side's whole build. The script, scenario and
  CLI builds select the workspace's libraries in the test profile so they share
  those artifacts too. After changing a dependency or its features, run
  `just workspace-hack`. The tests in `tools/tests/test_workspace_hack.py` and
  `tools/tests/test_cli_build.py` compare the host and target features.
- A test that names a real card lives in the crate's `tests/` directory and uses
  only its public API; a unit test under `src/` uses only
  `vellum_card_shared::props`. Each crate's integration tests are one binary,
  `tests/all/main.rs` with one module per file, because every test binary links
  the crate and its dependencies again after an edit.
- Only leaf crates (the benchmark, the command line and the client, listed in
  `data/card-leaves-allowlist.json`) depend on `vellum_cards` or a set crate as
  a normal dependency, and no `src/` file of any other crate names them (the
  `card-leaves` check). Cargo rebuilds every dependent of a changed crate, so
  this keeps a card edit from rebuilding the kernel, rules, search and session
  crates. A test of another crate that needs real cards goes in its `tests/`
  directory with `vellum_cards` as a dev-dependency.
- `vellum_cards` compiles again after every card edit, so keep it small. A
  module under its `src/` that generates or checks scenarios belongs to the
  crate `vellum_card_checks` (root `checks.rs`), which reads the cards through
  `src/pool.rs` and re-exports the rules library's static scenarios from
  `vellum_card_library` (compiled at `opt-level = 0`). Export its public
  functions in `src/supplied.rs`.
- `just oracle <card names>` plays a card's generated, rules-library and
  hand-written scenarios against XMage and Forge. It needs `just oracle-setup`
  once per machine. Cloud workers don't build the oracles:
  `tools/cloud/setup.sh` downloads the archive that `vl oracle-pack` builds, and
  an oracle check on Linux that finds the oracles missing downloads it then,
  since setup's time budget can run out first. A container may have no route to
  Maven Central, so Maven runs `--offline` in an unpacked archive, and the
  archive holds every Maven artifact an oracle run needs. Every Maven command
  names `maven-dependency-plugin` with its version (`DEPENDENCY_PLUGIN` in
  `oracle_pack.py`), because Maven 3.9 cannot choose the version offline.
  `vl oracle-pack` proves the archive runs by installing a copy of it, and setup
  installs it the same way: unpacked beside the cache and probed there, with the
  marker that turns on `--offline` written only when the probe passes. Setup
  fails its `oracles` step with the probe's reason. The archive is keyed by each
  oracle's pin and build arguments in `oracles.py` and by `PACK_FORMAT` in
  `oracle_pack.py`, not by the Java harnesses, which every oracle run compiles.
  Raise `PACK_FORMAT` when the archive must hold something new. After a change
  to the key, the fleet's cloud pack producer (`cloud_pack.py`) builds and
  uploads the new archive on its next round; `vl oracle-pack` and
  `ignite artifact put` of the file it prints do the same by hand.
- Rules engine code cites the Comprehensive Rules by linking to
  https://yawgatog.com/resources/magic-rules/ and quoting the relevant text from
  the rules release pinned in `data/rules-version.json`. In a doc comment, cite
  as a reference, `[CR 118.12a]`, and define its link at the end of the comment.
  `just citations` checks every citation and quote in the code against the
  pinned release. `just citations migrate <date>` moves the code to a newer
  rules release: it renumbers the citations it can match and lists the ones that
  need a human decision. `just citations shorten <paths>` rewrites the inline
  links in doc comments as references, `[CR 118.12a]`, with the links defined at
  the end of each comment.
- `just fuzz` plays long random games (run it with
  `ignite run --class batch -- just fuzz` so multi-hour fuzzing does not starve
  interactive builds), and `just exhaust` tries every sequence of decisions near
  the end positions of the scenarios. Both also play the shared-deck format:
  `just fuzz` deals each keystone family's two decks into one shared library
  (`decks::shared_deck`) and plays session games of `FORGETFUL_FISH`. Its
  `pairs` games play four-seat Commander games with and without token stacks
  (`vellum_search`'s `pairs` module says how to replay one), and `just exhaust`
  starts from the rules library's shared scenarios (those whose setup has
  `shared`). Every agent against `FORGETFUL_FISH` is
  `ignite test every_agent_plays_the_dandan_deck_against_random`, which is
  ignored by default and takes minutes on every core.
  `named_cards_keep_the_invariants` (`vellum_search`'s `batch` tests) plays the
  cards that the file `VELLUM_FUZZ_CARDS` lists (`VELLUM_FUZZ_ROUND=<n>` deals
  it other decks and seeds), and `just card ingest`'s `fuzz` step runs it on the
  cards it is about to keep.
- Follow the [card-writing skill](../.agents/skills/card-writing/SKILL.md) to
  add a card. `just card brief <name>` shows its Oracle text, a Rust draft,
  rulings and references for unresolved clauses. `just card new <name>` writes
  the generated header and draft and reports how it renders.
- `just card check <name>` builds the card, checks its scenarios and compares
  the rendered text with Oracle text. It skips the oracles by itself when an
  earlier step fails, and `--no-oracles` skips them always. The `generated` line
  names any mutants that generated scenarios miss, and lists as "unconfirmed by
  oracles" the ones they kill only where the oracles cannot see (`ORACLE_BLIND`
  in `vellum_cards/src/mutation.rs`, which may only shrink). A card whose
  generated scenarios kill every other mutant, pass in at least one oracle and
  fail in none unexpectedly meets the generated bar: its file needs no
  `scenarios` module, and gets a hand-written scenario only for a surviving
  mutant or a card-specific ruling. The `card render` subcommand prints the text
  comparison for one card or the match rate over every card file with `--all`.
- Shared compositions of vocabulary are prelude functions in
  `crates/vellum_card/src/phrases.rs`, each a documented `const fn` that takes
  what varies by card as arguments (`when_enters(effect)`). The brief's
  vocabulary search reads their doc comments, and the `card-text` check holds
  the cards that use them. A card writer may add one that combines existing
  vocabulary; a clause that needs a new variant or interpreter arm gets a
  ticket.
- `just card rulings <name>` prints a card's Scryfall rulings beside their
  entries in `data/rulings-ledger.json`, and `--add` drafts the missing ones.
  `just card rulings --unlisted [N]` finds cards with rulings and no ledger
  entry, starting with test-deck cards. `just card rulings --weak [N]` lists
  untestable entries, vocabulary coverage and waiting entries whose card files
  now exist. It includes all such entries on the last card so `--after <name>`
  can resume at the next card. The `rulings` check also validates
  `data/judge-questions.json` and `data/rules-examples.json`. See the
  [data guide](../data/AGENTS.md) for the dispositions and audit commands.
- Every keystone card and partner is in a family of
  `vellum_card_names::KEYSTONE_FAMILIES`. The fuzzers deal decks from one family
  at a time and from the pool of all of them (`decks::keystone_pool`), and
  `just exhaust --pool` searches from positions cut from pool games. A new
  keystone joins a family in the same change.
- A family is one file, `engine/crates/vellum_card_names/families/<name>.toml`,
  and every list of families is generated from that directory: the families'
  cards (`cards`) and their fuzz tests in `vellum_search`'s `families` module.
  The module comment of `vellum_card_build::families` lists a file's keys. To
  add a family, add its file and change nothing else.
- Two checks hold a definition to its card. The `card-text` step of the rust
  lane renders every card file and fails when the text uses other words than its
  Oracle text, unless `data/card-text-allowlist.json` pins them. A difference in
  phrasing alone passes, except for a card that nobody has read or that neither
  XMage nor Forge confirmed. Each card file's `card-scenarios` check
  (`vellum_cards::card_check`, run by `vellum_scenario check --card <name>`)
  plays the card's scenarios, and builds each mutant of a card, its definition
  with one node changed to a neighbouring value, and fails on any mutant that
  none of the card's scenarios (its file's, the rules library's and its
  generated ones) tells from the card, unless `EQUIVALENT` lists it with why the
  two always do the same. The check also fails on a scenario that names a card
  it may not (`scenario_names`), and `card-scenarios:names` applies that rule to
  every hand-written scenario in the landing gate. `card-scenarios:definitions`
  runs the definition check (`CardDef::check`) of every card there when the card
  vocabulary, a card file or the card store changes. Generated scenarios also
  start from witnesses (`derive/witness.rs`), position fragments under which a
  field of a vocabulary entry changes the outcome. The oracles only compare what
  a scenario reaches, so a part no scenario shows is untested. When a scenario
  needs a card nobody has implemented, implement one, even one in no deck (the
  `card-writing` skill, "Cards for scenarios").
- The check and `just card check` also play the card's paired games
  (`just card pairs`): each scenario twice, with alike tokens in one slot and in
  a slot each. A card whose games differ fails, unless
  `data/token-stack-differences.txt` lists it under its cause, and a listed card
  whose games agree fails until its line is removed.
- `just set check` tests every card file a change touches with one run of each
  step, the oracles and the interface among them, and `--mark` writes what a
  card still owes on its `// Provisional` line. `just set debt <code>` lists
  what a set's cards owe, and `just set debt --all` counts what every card file
  does. `data/unproven-cards.txt` names the cards whose scenarios may show too
  little without that line: whoever proves one deletes its name.
  `just set seen <name>` records that someone looked at a card's moments.
  `just set read <name>` records that someone compared a card that
  `just card ingest` wrote with its Oracle text and rulings, which removes
  `unread` from its line (`docs/engine-architecture.md` §17.3).
- `just set list <code>...` lists the cards printed in a set, reprints included,
  and how each is implemented. Name every set you want in one call, which reads
  the printings and card files once and starts each row with its set's code.
  `just set plan <code>` groups unwritten cards by what they need and writes
  `$VELLUM_CACHE/set-plan-<code>.json`. A tier says how far Phase's translator
  gets on a card, not what the card vocabulary can say: a card in any tier can
  still lack vocabulary. A blocker label stops counting against a card when a
  written card has the same keyword or clause, and the plan names that card. The
  `drafted` tier records complete drafts with no file yet; each new definition
  still goes through render and card checks. `landed_drafts` lists the cards
  that `just card ingest` landed. `--measured <report>` sorts that tier by a
  `just card ingest --measure` report: drafts that pass and drafts that land
  owing something, both of which `just card ingest --manifest` lands, and drafts
  that someone must correct. The drafts that no report judged go to
  `$VELLUM_CACHE/set-plan-<code>-unmeasured.json`, a manifest for that run. The
  planner reuses the local renderer and census report when available. Add
  `--tickets` to print draft ticket commands for vocabulary groups and batches
  of drafted or composed cards.
- `just census` counts which mechanics Forge's card scripts use that
  `vellum_card` has no entry for, and how many cards each one blocks, from the
  mapping in `data/census-coverage.json`. It writes its report to
  `$VELLUM_CACHE/census.json`.
- `vellum_cli script-check` runs every card's spec moments from both seats and
  every UI fixture's recording, checking each animation script against its
  assertions (the `script` family in `ignite/checks/script.toml`).

## App checks

Use the [client workspace guide](../client/AGENTS.md) for native client tests
and packaging or launching the app. `ignite test native-app:` checks desktop
startup, while `native-ios:` and `native-android:` build the phone packages.

## Benchmarks

Benchmarks follow `docs/benchmarking.md`: `just bench-count` counts instructions
and `just bench` measures time under the machine's normal load.
`just count-gate` checks the champion benchmark's instruction count against the
limit in `engine/crates/vellum_bench/count-gate.toml`. That file's comments say
when the limit may go up. A cloud worker's container counts exactly what cygnus
counts, so it judges against cygnus's limit. On a Linux host whose tools match
no calibration, `just count-gate` counts the commit the work started from and
this checkout on the host itself, and judges the change between them
(`--relative` in `docs/benchmarking.md`).

`ignite land` does not run this count. A daily run counts what has landed and
files a ticket for a rise. So a `tier:light` or `tier:sonnet` ticket that leaves
`engine/crates/vellum_kernel/` unchanged does not run it, even when its text
asks for the count, and such a ticket is filed without that line. Across the
`tier:sonnet` tickets of the week to December 26, 2026 that reported a count, no
change broke the limit by itself.

Run it as `ignite run -- just count-gate`. A count can wait its turn for the VM,
so `batch_run` in `ignite.toml` gives this command a two-hour limit in the
`batch` class. It is counted as stuck only when its progress line stays the same
for 30 minutes. The last progress line says where it is:

- `VM queue: ...`: other counts are ahead. Each line is a real advance, so the
  same line for 30 minutes means the run holding the VM is not finishing.
- `VM turn: ...` or `the sources are in the VM`: the VM is provisioning or
  starting the build.
- `cargo: ...`: the build or a benchmark's start.
- `count: ...`: Callgrind is running.

If a line stays the same for 30 minutes, run `ignite stop <handle>`, and see
what holds the VM with `limactl shell vellum-bench -- ps -ef f` (on Linux,
`ps -ef f`) before counting again. Don't start a second count beside the first.

## Tournaments

Tournaments are expensive. One game with an MCTS agent at
`--iterations 300 --trees 4` takes about 180 CPU-seconds, so a 100-game match
between two agents uses the whole machine for about 20 minutes, and a full round
robin for over 2 hours.

- `just tournament`, `just play` and `just review --agent` run at utility
  priority (`taskpolicy -c utility`) so that other sessions' checks get the CPU
  first (`nice` doesn't do this on macOS). They slow down while the machine is
  busy.
- Run a tournament under Ignite as
  `ignite run --class batch --grows --hang-limit <time> -- just tournament ...`.
  Its games start as the grant of cores grows, and it writes a progress line
  each turn of a running game.
- Reviewers (the sessions that evaluate AI changes) rerun only the matches that
  decide whether a change is accepted, never the ones that are only reported.
- Each game of a `just ladder` match is its own process, so a game that crashes
  twice at the same decision is recorded as crashed and its pair is skipped, and
  the rest of the match goes on.
- `just campaign <plan.json>` plays a plan's stages (`positions`, `gate`,
  `match`, `value-test`) in order as child processes under
  `$VELLUM_CACHE/campaign/<name>/` and writes `report.txt`. Running the same
  command again continues from the last unfinished stage and skips stages that
  already finished.
