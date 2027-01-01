---
name: card-writing
description: Write or finish one Vellum card from its drafted definition and Oracle text. Verify it with generated or focused hand-written scenarios, or record the mechanic it needs. Use when asked to add or implement a card or work through cards one at a time.
---

# Writing one card

Look up vocabulary and similar cards with `just code`, never by printing line
ranges: `just code show Players::You Trigger::attacks_alone` prints entries with
their comments, `just code outline <file>` lists a vocabulary file's entries, and
`just code uses <entry> --in engine/cards` finds cards that use one.

## Drafted-card loop

1. Use the build tree of your ticket. If you have none, run
   `ignite start "Card: <name>"` and work only in the tree it prints.
2. Run `just card brief "<name>"`. Read the Oracle text, draft and rulings.
   If it says "Complete from the store", the card needs no file.
3. Run `just card new "<name>"` for an unwritten card, or several. It writes
   `engine/cards/<crate>/<set>/<card>.rs` with the generated header and draft,
   then prints its render status. Keep the header as generated. Check the
   draft sentence by sentence against the Oracle text and rulings, including
   keywords, costs, targets, conditions and order. Use "Composing a
   definition" for gaps.
4. Remove any empty `scenarios` stub from `card new`. Run
   `just card check "<name>"` once after editing. It builds, prints the render
   diff, plays the scenarios, and reaches the oracles only when those pass, so
   don't run `card render` or `--no-oracles` before it.
   Read the `render`, `generated` and `oracles` lines.
   Follow "Checking coverage" and "Recording rulings" below.
   Run `just card pairs "<name>"` too: a card with a difference is not done.
5. The interface corpus guards only the cards that `data/client/corpus.txt` names.
   Run `just client corpus --update <card>/` and commit the file in two cases: the
   card is already named there and you changed its recordings, or it shows a new
   kind of prompt, state or effect. `<card>` is the name of the card's file with
   hyphens, such as `vincent-valentine/`. A new signature on a named card fails
   `client-corpus-coverage`, which often runs only after the landing. Every other
   card needs no name: the nightly sweep tests a sample of them.

**Stop rules for the drafted tier.** Hand the card back as a `composed` ticket if
a surviving mutant needs a scenario, a clause needs vocabulary that Vellum
lacks, a compiler error comes from outside the draft, or the render still
differs after three attempts to fix it. Give the next writer the card name,
the stop rule and the first failing output, including the mutant or Oracle
clause where applicable. Use the same handoff if there are no generated
scenarios or the card needs a hand-written scenario for oracle coverage or
a ruling. Keep any useful draft edits in the handoff.

## Several cards at once

A ticket with a batch of cards writes every definition first and then tests them
together. `just set check` takes the card files your change touches, and runs each
step once for all of them: the build, the rendered text, the scenarios in Vellum,
both oracles, and the spec moments from both seats in one desktop and one phone
window. `--fast` stops before the oracles. A card that already fails (in `build`,
`render` or `play`, as an edited draft, or as newly unproven) skips the oracles
and the UI, so a later full run can find more in it.
Fix all that a run reports before the next. Run `--fast` first
until `build`, `render`, and `play` pass, then run the full `just set check`
once (with `--mark` when your ticket lands provisionally). After fixing a
failure, re-run only the failed card names (`--fast` for `build`, `render`, or
`play` failures, and `--mark` for the full run) instead of re-checking cards
that already passed.

`just set check --mark` writes what each passing card still owes on a
`// Provisional` line in its file (`tools/src/vellum_tools/provisional.py`): a
surviving mutant, a scenario no oracle played, an unrecorded ruling, or moments
nobody has looked at, including any fault in how they look. A card with that
line may land. The same line in a file that `just card ingest` wrote also says
`unread`, which `--mark` leaves alone. Use `--mark` only when your ticket says that its cards land provisionally, as those of an epic filed with the
`set-epic` skill do. A card that owes nothing any more loses its line the next
time `--mark` runs. `just set debt <code>` lists what a set's cards owe.

## Which cards to write

Use the classification from `just set plan <code>` to group the work.
Choose each ticket's tier and review label separately using `docs/ticket-tiers.md`.

| Card classification | Work |
| --- | --- |
| `store` | Vellum builds the card from its store record. |
| `drafted` | Check the complete draft. |
| `composed` | Fill gaps using the existing vocabulary. |
| `vocabulary` | File one ticket per group that needs the same new vocabulary entry. |
| `mechanism` | Specify the missing engine support and file a ticket to implement it. |

Cards with a complete draft are ingested in bulk by `just card ingest`, so the
`drafted` tier now holds the cards that ingest rejected or has not tried. Each
card's outcome and bucket are in the run's report,
`$VELLUM_CACHE/phase/ingest-<name>.json`, and `just set plan <code> --measured
<report>` sorts the tier by them. A card file
whose `// Provisional` line says `unread` has been read by no one. Before you
change such a file by hand, compare the whole definition with the Oracle text and
the rulings, clause by clause, and fix what is wrong. Then run
`just set read "<name>"` in the same change.

## Composing a definition

The vocabulary is the public API of `vellum_card`. If the draft has gaps, read
the brief's unresolved clauses, nearby cards and the doc comments of the
vocabulary entries it names. Compose every clause, even if no current deck
can make it happen. File a ticket for a clause that needs a new variant or
interpreter arm ("When vocabulary is missing"). Use XMage's class to understand
behavior. Never use Forge's scripts or code as a source for a definition.

- Use `use crate::prelude::*;` at the top and in `scenarios`. Use `Card::X`
  for cards, `Printed::X` for faces, `Token::X` for tokens and `Prop::X` for
  scenario stand-ins. See `engine/cards/cards_1993/lea/counterspell.rs` for a
  definition with generated coverage.
- Build the definition from static and const data using vocabulary
  constructors. Keep straightforward
  expressions such as `draw(you(), 3)` inline. A small `const fn` in
  `scenarios` can share setup. A documented prelude function in
  `engine/crates/vellum_card/src/phrases.rs` can name a reusable composition.
  Pass details that vary by card as arguments.
- A single face usually starts with `Printed::X.abilities(&[...]).card()`.
  `Printed::X` carries printed characteristics. Add keywords explicitly with
  `.keywords(...)`. Put instructions in one ability in order with
  `sequence(&[...])`.
- An ability with several targets lists them in one `.targeting(&[...])`, never
  in two calls of `.target(...)`. Its effect names them `target()`,
  `nth_target(1)` and so on.
- In an ability that triggers when its own card dies, `exile(this())` does
  nothing, because the card is a new object in the graveyard. Write
  `exile(Objects::TriggeredOnIn(Zone::Graveyard))`.
- The file of a double-faced card starts
  `card_with_shape(Card::<front face>, PrintedShape::<front face>, ...)`. The
  constant that has both names builds a card that the check can't find.
- An emblem whose ability makes a token lists it itself: end the emblem's `card(...)`
  with `.creating(&[&TOKEN])`, as `kaito_cunning_infiltrator.rs` does.
  `just set check` does not notice when it is missing.
- `create_tokens`, `gain_life` and `lose_life` take a plain number. For an amount that
  is counted, write `create_tokens_arriving(player, &TOKEN, AMOUNT, Arrival::NONE)`,
  `Effect::GainLife { player, amount }` and `Effect::LoseLife { player, amount }`, as
  `haunt_the_network.rs` does.
- `drain_each_opponent(n)` gains the total life that the opponents lost. For "each
  opponent loses 1 life and you gain 1 life", write `lose_life(each_opponent(), 1)` and
  `gain_life(you(), 1)`: the two differ with several opponents.
- Cite the Comprehensive Rules only for a card-specific ruling. Quote the
  pinned text and use a reference such as `[CR 118.12a]`, with
  `[CR 118.12a]: https://yawgatog.com/resources/magic-rules/#R11812a` at the
  end of the doc comment. Run `just citations` when adding a citation.

Keep edits to card files, shared compositions in the prelude, shared scenario
props where needed, and the ledger and render entries described
here. The divergence command can record a verified oracle fault. Engine,
vocabulary variant, renderer and tooling changes belong in their own work.
Keep each check in place and fix the definition or scenario it exposes.

## Checking coverage

The `generated` line reports which mutants the generated scenarios alone
kill. A mutant changes one part of the definition. A scenario kills it when
the change alters what the scenario observes. If generated scenarios kill all
mutants, at least one passes in XMage or Forge, and neither oracle reports an
unexpected failure, omit the `scenarios` module unless a ruling needs one.
Focused tests outside the card files use their own `Scenario` constants or
the shared rules library. Those fixtures keep working when a card file drops
or reorders its hand-written scenarios.

The `generated` line counts only kills the oracles could see. It lists a
mutant that generated scenarios tell apart only at a scripted position, such
as which land paid a cost, as "unconfirmed by oracles". The card still passes,
but read that part of the definition against the Oracle text yourself, because
no oracle checks it.

For each surviving mutant, write a scenario whose outcome changes under that
mutation. If all generated scenarios are unsupported by the oracles, write a
scenario an oracle can play. Use the smallest board and sequence of decisions
that shows the difference, and assert the result using `ME` and `THEM`. See
`engine/crates/vellum_scenario_types/src/player.rs` for their methods.

- `ME.casts(card)` puts the spell on the stack. Each `Resolve` resolves one
  object, so an enters trigger needs a separate resolve from its spell.
- A player with no explicit library starts with one Island. Set a longer
  library if they draw more than once.
- Use `.battlefield(P0, &[...])` for cards and `.permanents(P0, &[...])` for
  tapped permanents, tokens or permanents with counters.

## Recording rulings

Write a scenario for a card-specific ruling that can be demonstrated and
that the vocabulary or rules library does not already cover. Reuse a
scenario if it already shows the ruling. List the card in
`data/rulings-ledger.json` when it has such a ruling or the task calls for an
audit. Otherwise leave an unlisted card out of the ledger.

Run `just card rulings "<name>" --add` to add draft entries for every
ruling. Complete each entry with exactly one of these fields.

- `scenario` is a list of exact scenario titles from the card file or the
  rules library in `vellum_cards/src/library/`.
- `covered` names a documented vocabulary entry or rules-library scenario
  that already shows the ruling.
- `untestable` explains why a scenario cannot show the ruling. A ruling that
  needs several opponents or a commander is testable: write a three-seat
  scenario as `vellum_cards/src/library/multiplayer.rs` does.
- `failing` is one sentence saying what Vellum does and what the rules require
  when a scenario on an open ticket fails. Replace it with `scenario` when the
  bug is fixed.
- `waiting` lists the full card-store names of cards whose files the scenario
  needs.
- `unconfirmed` explains why the outcome could not be established.

A published ruling can be wrong. When the Comprehensive Rules clearly contradict
one, follow the rules and add a comment that starts with `Wrong ruling (<date>)`
to the card file, quoting the rule that decides it. Before you change a card to
match a ruling, search for that comment and leave the behavior as it is.

For an audit batch, `just card rulings --unlisted [N]` lists cards with rulings
and no ledger entry, starting with test-deck cards. `just card rulings --weak
[N] [--after <name>]` revisits untestable entries, vocabulary coverage and
waiting entries whose card files now exist.

Use the same dispositions for judge questions in `data/judge-questions.json`
and examples in `data/rules-examples.json`. `just citations question <url>
--add` reads the question from standard input and drafts an entry with its
hash. Fill in the deciding rule number in `cr` unless the entry is
`unconfirmed`, and list any named cards in `cards`. `just citations examples
[N] --add` drafts entries for the next examples in the pinned Comprehensive
Rules, with the rule number, hash and card names.

## Cards for scenarios

Use a `Prop::` stand-in when its contract in
`engine/crates/vellum_card_shared/src/props.rs` promises what the scenario needs.
Describe the role in the scenario and use assertions for stats that matter.
If the scenario needs a behavior beyond the contract, use a named card and
`Scenario::interaction`.

A scenario may name only its own card, that card's faces and tokens, basic
lands and props. Naming any other handwritten card without listing it in
`interaction` fails card check's `vellum` step and the
card's part of the `exhaust::every_scenario` tests, because
the card's tests would then depend on another card's definition with nothing
in either file saying so. Don't reach for a familiar card such as Lightning
Bolt as "some instant": find the `Prop::` for the role. List a card in
`interaction` only when the scenario is about how the two cards meet, and
never list the card itself, its tokens, a basic land or a prop.

Choose an implemented or store-complete card first. If none fits, implement
the simplest real card that sets up the case, even if it is outside the deck
pool, and run its full card check too. Leonin Scimitar was implemented to
test Thieving Skydiver. If several scenarios need the same role, add a
contract, an `ALL` entry and a `Prop::` name in `vellum_card_shared`. Prefer a
store-complete card and name the role rather than the card.

## Finish

Once the card is complete, run the fast and full card checks again after
changes to its definition or scenarios. Commit as `feat: <card name>` and run
`ignite land -m "<what the card needed>"`. If it exits with code 2, fix what it
reports and land again. If a check outside your files fails, verify that
your change exposes it, then file a ticket with the card, check and failure.
Keep the card out of staging until the check passes.

## Reading failures

- `build` fails. Read the first error and the vocabulary signature it points
  to. For a drafted-tier compiler error outside the draft, hand it off.
- `vellum` reports `UnknownCard`. Use an implemented card, a store-complete
  card, or a prop. If it reports no scenarios before reaching `generated`,
  the card needs a scenario. For an assertion failure, check both the
  scenario and the definition against Oracle text and rulings.
- `Cost { card, unpayable }` means that the kernel refuses the cost itself
  (`payable::check` in `engine/crates/vellum_kernel/src/payable.rs`). No
  scenario or generator change helps: the card needs an engine change.
- `generated` lists surviving mutants. Use the node named in the output to
  choose what the scenario must observe. This line still describes generated
  coverage alone after you add hand-written scenarios. The card's
  `card-scenarios` check (`ignite test card-scenarios:<crate>/<set>/<card>`)
  plays its mutants against all sources.
- `oracles` fails in one engine while the other passes the same scenario.
  If the pinned rules side with Vellum, read the oracle's source under
  `$VELLUM_CACHE/oracles/` to find out why it fails, and record what you found:
  - Its own engine or card definition makes a game between people go wrong. Run
    `just card diverge "<name>" "<scenario>" <xmage|forge> --cr <rule> --code "<path>#<member>" --reason "<text>"`,
    where the path is from the root of that oracle's source and the reason says
    how that code causes the wrong outcome. This is the only kind of entry in
    `data/oracle-divergences.json`.
  - Our script or harness, Forge's AI (`forge-ai`) or XMage's test player
    (`Mage.Tests`) causes it, or the oracle asks a question whose answer changes
    nothing. Add an entry to `data/oracle-exporter-gaps.json`.
  - The game ends up the same, as when it only lists as playable something that
    can't be paid for or completed. Run the command with `--unconfirmed harmless`
    in place of `--code`.
  - You can't find the code, or the rule leaves room for the oracle's reading.
    Use `--unconfirmed unproven`, and never guess at a cause. Running the command
    later with `--code` moves the entry.

  The command verifies both outcomes and includes the rule quotation. Check the
  card again afterwards. An `--unconfirmed` entry needs the other oracle to pass
  the scenario. A `--code` entry does not: when both oracles are wrong, record
  each with its own code at fault. A valid entry needs nobody's permission.
- An oracle answers a decision, cost or effect that its harness or the
  scenario generator does not support yet. File a ticket against the
  mechanism's epic for that work, and do not release the card ticket for it.
- `render` shows `[-missing-]` and `{+extra+}` words. Fix differences in
  instructions, amounts, targets, conditions and order. A difference in
  phrasing alone passes by itself when both texts use the same words, so read
  the diff once for who does what to whom, which the words don't show. If the
  step still fails and the instructions mean exactly the same thing, copy the
  `entry:` line it prints to `data/card-text-allowlist.json` and say why in one
  sentence in its `note`. A missing clause requires a definition change or a
  `partial` entry ("When vocabulary is missing").
- `rulings` fails in the names lane. Run `just card rulings "<name>"` to
  compare the ruling identities and evidence. Fill any unfinished entries
  and fix stale hashes or scenario titles to match the current ruling and
  its coverage.

## When vocabulary is missing

Before deciding that a mechanic is missing, search
`engine/crates/vellum_card/src` for its key words or Comprehensive Rules number
and read similar cards. The module map in
`engine/crates/vellum_rules/src/lib.rs` points to the rules implementation.
A compile or assertion error alone does not establish a gap. The vocabulary is
missing only if no existing composition expresses the clause.

Search the tickets for the card and the mechanic (`ignite ticket search`). If
none covers the gap, file one under the card's epic, or a standalone one if it
has none. Give it the card, the clause's Oracle text, the missing mechanic, its
Comprehensive Rules number and the closest vocabulary entry. In a set epic, a
blocked card goes in a comment on the leftovers ticket first, and that ticket's
worker files the ticket only if it can't add the vocabulary itself.

If the other clauses are worth nothing without the missing one, discard the new
scratch file, and the ticket adds the card. Otherwise keep the clauses that
work, copy the `entry:` line that the failed `render` step prints to
`data/card-text-allowlist.json` with `"reason": "partial"` and a note naming the
mechanic, and say in the definition's comment what the card doesn't do yet. The
ticket's acceptance then includes removing the entry and the comment. A
definition that does something other than its Oracle text says is never a
`wording` difference, even if the words are close.
