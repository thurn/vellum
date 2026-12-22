---
name: set-epic
description: Plan and file the Ignite epic that implements every card of a Magic set, for a worker pool to finish in as little wall-clock time as possible. Studies the set's mechanics, cards and Arena recordings, settles the design, and files the whole graph of tickets parked. Use when the user names a set and asks to implement it, support it, or file an epic or plan for its cards.
---

# Filing an epic for a whole set

The aim is every card of the set playable, with prompts and effects a player
enjoys, in the least wall-clock time. Time matters most, then CPU, then LLM
tokens. This session designs everything and files one complete graph. No
ticket's work is to figure out a design, and nothing waits for the user.

The user asks for a set by name, or a worker holds a ticket `Plan the <set>
(<code>) epic` that a vizier round filed. That ticket stands for the user's
request, and the approvals below cover it.

Read the `ignite` skill's Plan section and the `card-writing` skill first. Their
rules hold here except where this skill says otherwise.

The user has approved this non-coding work for every epic filed with this
skill, within these limits. Quote the line in each ticket that does the work.
Anything else on `AGENTS.md`'s list, such as a tournament or a count-gate rise
of 1% or more, needs its own yes.

| Work | Limit |
| --- | --- |
| Random games over the set's cards | 60 minutes of wall clock a run, two runs |
| UI sweeps | one ticket per 40 to 60 cards |
| Arena studies | four rounds of comparing and fixing per mechanic |
| Settling debts after the set is playable | three rounds |
| Deleting the videos that this epic added | once, when the set is playable |

## How a card lands

A set is finished twice, as two child epics:

- **Playable**: every card is in the game, and every new prompt and effect is
  built. This is the date that counts.
- **Proven**: what the cards still owe is settled in at most three rounds. It
  runs at a lower allocation, and no other set waits for it.

A card lands provisionally when it compiles, its rendered text matches its
Oracle text, its scenarios pass in Vellum, neither oracle disagrees, and its
moments play from both seats. `just set check` tests all of that for every card
file a change touches, with one run of each step. `just set check --mark` then
writes what the card still owes on a line in its own file, so tickets writing
different cards never edit the same list:

| Word | Settled by |
| --- | --- |
| `proof` | a scenario that kills the surviving mutant or exercises the ability |
| `oracle-gap` | a scenario an oracle can play, or an entry in `data/oracle-exporter-gaps.json` with an exporter fix |
| `no-oracle` | the same. Until then a cold read stands in (below) |
| `rulings` | an entry in `data/rulings-ledger.json` or `data/rulings-groups.json` |
| `ui` | someone looking at its moments, then `just set seen <name>` |

`just set debt <code>` lists them. Players see no difference.

## 1. Study the set

Do this in the session, from a tree of your own (`ignite start "Plan the <set>
epic"`), with read-only subagents on Sonnet for whatever reads in parallel.

1. **The oracles and Phase.** Check that the pinned XMage and Forge
   (`tools/src/vellum_tools/oracles.py`) have the set's cards, and that the
   pinned Phase release drafts some of them (`just set plan <code>`). When one
   does not, look for a newer version that does. Move Phase with
   `just card phase-pin`, and an oracle by its pin. Land that before filing. If
   no version has the set, go on: the cards owe `no-oracle`, and the epic says so.
2. **The cards.** `just census`, then `just set plan <code>`, which covers every
   card printed under the code, reprints included. Commander decks, bonus sheets
   and special guests have codes of their own: add one only if the user named
   it. The JSON it writes has each card's tier.

   Then measure the `drafted` tier. A complete draft is not a card that will
   land: about one draft in five passes `just card ingest`. Pass
   `--measured <report>` to `just set plan`, once for each report, oldest first.
   `ignite artifact list` names the reports of earlier measuring runs, and the
   newest merged one may hold most of the set. The plan writes the drafts that no
   report judged to `$VELLUM_CACHE/set-plan-<code>-unmeasured.json`. Measure those
   from a clean tree, in one run of 15 to 30 minutes, and plan again with its report
   added:

   ```sh
   ignite run --class batch --hang-limit 2h -- just card ingest --measure --manifest <file> --checkpoint set-<code>
   ```

   The `drafts` field of the plan then has four groups, which the graph uses:
   `passes`, `provisional` (wrong in no step, but owing what a provisional card may
   owe), `rework` (with what is wrong) and `unmeasured`, which should be empty.
   **Whose cards they are.** From the moment planning starts, every card printed
   in the set belongs to the set's epic, and the Phase epic (`EAB13`) leaves those
   names out of its landing manifests. Hand a card back to it only when an open
   ticket of that epic already fixes the exact thing its draft fails on. List
   those cards in the top epic's body under `Handed to Phase`, each with the ID
   of that ticket. Nothing waits for them: when the leftovers ticket starts, it
   writes every handed card that still has no file.

   **What other epics are adding.** Read the Design of every open set epic
   (`ignite ticket list --label set-epic`) and the titles of `EAB13`'s open
   vocabulary tickets. Do not file a clause or mechanic that one of them already
   adds. Put its cards in the leftovers ticket, with the ID of the ticket that
   adds the vocabulary.
3. **Escalations.** Read `data/card-escalations.json` for the set's cards and
   any other card a new mechanic would release.
4. **The mechanics.** Read the set's release notes and mechanics article, and
   the Comprehensive Rules for each. Name the three to six **headline**
   mechanics: those that many cards have, or that players will judge the set by.
   For each mechanic, find what Vellum already has by searching
   `engine/crates/vellum_card/src` and the cards that do something close.
5. **The long tail.** Group the clauses of the `vocabulary` tier, and those of
   `mechanism` that are not a mechanic of the set, by the engine module they
   change, each with the cards that need them. A group has up to six clauses when
   the epic is one set, and up to ten when several sets are filed together. State
   the size in the epic. Then check the `composed` cards and the `rework` group,
   since their tier only guesses that the vocabulary is enough: for every clause
   the draft left open, name the vocabulary entry or the written card that says it.
   A clause with neither joins a group, and its card goes with it.
6. **Arena.** If the set is on Arena, look for recordings with `just video card`
   and `just video find`, and add two to four with the `arena-recordings` skill
   where they are missing. Note the ids you added, since only those are deleted
   later. For each headline mechanic find at least two clips and write down
   recording, time and what Arena shows. That is a first pass: the ticket does
   the close study. A missing recording never delays the epic.
7. **Known UI problems.** Look at a few existing cards that ask the kinds of
   questions the set asks (`just client spec`). A weak shared prompt is cheaper to
   fix before thirty cards use it, so file the fix in the graph.

## 2. Settle the design

Write it into the Design field of each child epic, as the `ignite` skill's tagged
sections, because a `design:` label resolves only in the ticket's immediate
parent. The Playable epic has:

- `common`: how a card lands (above), the batch loop, the UI rules, the CPU rules
  and what to do with a failure. Copy the texts below.
- one section per mechanic: the vocabulary entry with its exact Rust shape and
  doc comment, the rules cited by number, where its state lives (K4), what it
  costs a game that does not use it, the decisions it raises, and the interface
  contract below.
- one section per clause group, in the same form but shorter.

**The interface contract of a mechanic** is what lets the engine ticket and the
UI ticket run at once. For each decision it gives the `Purpose`, the options and
which are offered, the prompt's exact words, what is highlighted, where the
choice is made (on the table, in a tray, on a button), what the default and the
cancel do, and what each player sees. For each effect it gives the script step,
what moves from where to where, and what stays still. For lasting state it gives
where a player reads it and how the opponent does.

Use what Vellum has before anything new: name the existing prompt or animation
that each decision and effect reuses. Only a headline mechanic may have a new
one. Note an effect that Arena made for a single card, and do not build it.

Ask of every prompt: does the player know which card asks, what each answer does,
and why now? Is there a question whose answer is always the same? Then there is no
question. Are the choices shown as the cards or objects they are, not as a list of
words?

An AI rollout policy for a card is written only where the default answer would
wreck the game, such as paying life to death.

### Texts for `common`

**Batch loop.**

> 1. Skip a card that has a file by now: an ingest or another ticket landed it.
> 2. Name every card of the batch in one `just card new`, and again in one
>    `just card brief`: each builds once for all of them. Write every definition
>    before you test any.
> 3. `just set check --fast` until each compiles, renders and plays, then
>    `just set check --mark`. Fix everything one run reports before the next run.
> 4. A card that still fails after two attempts leaves the batch: delete its new
>    file and add its name, with the first failing output, as a comment on the
>    leftovers ticket. Never hold the other cards for it.
> 5. For a card neither oracle played, start a fresh subagent with only the Oracle
>    text, the rulings and the definition. It writes what the card would do. Fix
>    each difference from the Oracle text, and write one scenario from its reading.
> 6. Land the batch as one commit. Do not write scenarios to kill mutants, fill the
>    rulings ledger or add to the interface corpus: the Proven epic does.
>
> This ticket changes only card files, their scenarios, the scripts that drive
> XMage and Forge, and data files. It changes nothing else under `engine/crates/`,
> not even one new enum entry: every engine change costs over an hour of builds,
> tests and `just count-gate`, and a vocabulary ticket pays that once for many
> clauses.
>
> A card that needs such a change leaves the batch: delete its new file, and comment
> on the leftovers ticket with the clause, the function or type it needs changed,
> and the card's name. Read that ticket's comments first
> (`ignite ticket show <leftovers> --comments`):
>
> - A vocabulary ticket has the clause: comment on that ticket too, with the card's
>   name.
> - Your comment brings the clauses that have no ticket up to the epic's group size:
>   file one `tier:high` vocabulary ticket for all of them, with
>   `--parent <this epic> --independent` so that it does not wait for your batch. It
>   names each clause, what it changes and the waiting cards, which it also writes.
>   Put its ID in a comment on the leftovers ticket, and run
>   `ignite ticket dep add <leftovers> <vocabulary ticket>`.
> - Otherwise the comment is enough.
>
> To find how a clause is written, search the `//!` headers of the card files.
> They wrap at 100 columns, so a plain `grep` misses most clauses. This joins the
> lines first:
>
> ```bash
> git ls-files 'engine/cards/*.rs' | xargs perl -0777 -ne 's{\n//! ?}{ }g; print "$ARGV\n" if /WORDS OF THE CLAUSE/i' | head -n 20
> ```
>
> `just set check --fast` does not run XMage or Forge, so their failures first
> show at `--mark`. When one of them fails, decide which side is wrong:
>
> - The definition is wrong: fix it.
> - The oracle plays the card against its text or a ruling: add an entry to
>   `data/oracle-divergences.json` that quotes the rule.
> - Our script cannot drive the oracle, such as a choice it never answers or a
>   command it does not find: add an entry to `data/oracle-exporter-gaps.json`
>   that names the oracle, the card, the scenario and the gap. The card stays in
>   the batch when the other oracle plays it. XMage fails this way on every card
>   cast for its own flashback cost.
>
> Write every comment before `ignite land`. The landing closes the ticket, and the
> hub then refuses comments from a cloud session.
>
> When the only failure is `render` and both texts give the same instructions in
> the same order, the card is right and only the phrasing differs. Add a
> `"reason": "wording"` entry to `data/card-text-allowlist.json` with the exact
> diff line and a note that says why they mean the same. If three or more cards
> of the set would need the same entry, add a step to `NORMALIZATIONS` in
> `tools/src/vellum_tools/render_diff.py` instead, with a test. Two events where
> the card has one, such as two damage instructions for damage dealt at the same
> time, are not a difference of phrasing.

**CPU.**

> `just set check` is the only heavy command a card ticket runs. Never run
> `just card check` in a loop, `just fuzz`, a full window matrix, `just count-gate`
> or a whole check family for a card file. A ticket that changes the engine also
> runs `just count-gate`, once, at the end. The random games, the full windows and
> the mutants have tickets of their own.
>
> A ticket that changes code outside its card files runs that code's lints and
> type checks before `ignite land`: `ignite test 'client-clippy:*'
> 'client-phone-clippy:*'` for the client and `ignite test pyre:tools` for
> `tools/`. `just set check` runs neither, and a landing that stops on one has
> already spent its builds.

**UI.**

> Fixing the interface of an older card is in scope when this work shows a problem
> with it. A fault in a shared prompt or layout is fixed in the shared code, not on
> the card. Look at pictures, not at trees alone, from both seats, on desktop and
> phone. MTG Arena decides behavior, order and wording, and Vellum's own style
> decides the look (`AGENTS.md`, "UI").

## 3. The graph

Children of the Playable epic, in the order they can start:

| Ticket | Depends on | Tier | Size |
| --- | --- | --- | --- |
| Foundation | nothing | high | one: shared types, purposes, prompt shapes and stubs of every mechanic |
| Ingest | nothing | light | one, if any draft is in `passes`: `just card ingest --manifest` over that group |
| Provisional drafts | nothing | light | up to 40 cards each, from the `provisional` group |
| Routine cards | nothing | light | 15 to 20 cards each, from the `composed` tier and the `rework` group |
| Shared prompt fixes | nothing | high | one per prompt |
| Mechanic, engine | foundation | high | one per mechanic, with one card and one rules-library scenario, and both oracle harnesses |
| Mechanic, UI | foundation | high | one per new decision, table state or effect |
| Clause groups | foundation, only if they use its types | high | a group of clauses (step 5 of the study) and all the cards that need only them |
| Mechanic cards | that mechanic's engine ticket | light | 15 to 20 cards each |
| Leftovers | every card ticket and the ingest | high | the cards the others dropped, the clauses that never filled a group, the drafts that ingest rejected, and the cards handed to Phase that never landed |
| UI sweeps | the card tickets they look at, and the leftovers for the last one | high | 40 to 60 cards each |
| Random games | every card ticket | light | one |
| Videos | sweeps and mechanic UI tickets | light | one, on a Mac |

- **Batches are themed**, such as removal, or creatures with an enters trigger, so
  that one vocabulary search serves the whole batch. Name every card. No card is in
  two tickets, and together the tickets cover every unwritten card: check that with
  a script before you file. A card of the `store` tier needs no file and no ticket.
- **Provisional drafts** are written by `just card new`, which fills in the whole
  definition. The ticket reads each one against its Oracle text, clause by clause,
  because no one has read it, and then follows the batch loop. A draft that is wrong
  is corrected there.
- **A `rework` card** goes in a routine ticket with what the plan says is wrong with
  its draft, usually one clause that renders differently. Its draft is the starting
  point. When the clause needs new vocabulary, the card goes with that clause group.
- **Clause groups start first.** Give them a higher priority than the card tickets,
  since their cards wait for them. They run beside the card tickets, which never
  depend on them.
- **The leftovers ticket** is filed first, and each card ticket gives its ID, since
  its comments are the list of clauses that card tickets found missing. Its worker
  adds the clauses that never filled a group, with their cards.
- **Keep card tickets eligible for the cloud.** A card ticket may name
  `ignite ticket list --ancestor <epic>` and `ignite ticket dep add <id> <on>`
  for a regular blocking dependency within its epic without needing `fleet`.
  Bare `ignite ticket list`, `ignite ticket dep remove`, `ignite ticket close`,
  `ignite ticket update` and `ignite ticket batch` still keep ordinary card
  tickets off the cloud.
- **Do not wait for another epic's ingest** to land this set's drafts. The set lands
  its own, and the batch loop skips a card that has a file by then.
- **Keep the critical path at four**: foundation, mechanic, its cards, sweep. Land the
  foundation small, since most of the graph waits for it. Accept merge conflicts
  rather than adding an edge. An edge needs a result, not a shared file.
- **A card with two new mechanics** goes with the one that lands last.
- **The UI ticket does not wait for its engine ticket.** It builds against the
  foundation's stubs and a fixture, and its acceptance names a real card. Whichever
  of the two lands second checks that card end to end.
- **UI depth.** A headline mechanic's UI ticket films Arena's clips and Vellum side by
  side from both seats and both layouts, and fixes the largest difference first, for
  at most four rounds. Any other UI ticket gets one round.
- **A sweep** runs `just set check --moments <cards>`, draws every kind of moment it
  lists from both seats on desktop and phone, and asks the questions of section 2. It
  fixes what it can in one session, files the rest under the Playable epic, and runs
  `just set seen <names>`. It passes `--corpus` for a card that shows a new kind of
  prompt, table state or effect, so that the landing gate guards it from then on, and
  then runs `just client corpus --update`. It covers the set's Phase drafts too, which
  nobody has looked at.
- **Random games** follow `named_cards_keep_the_invariants` in `engine/AGENTS.md`.
- **Videos** runs `just video retire <ids>` with exactly the ids that you added, and is
  left out when you added none. It needs a source Mac, so label it
  `machine:jarvis` or `machine:multivac`.

Children of the Proven epic, which depends on the Playable epic:

1. Round one: one `tier:light` ticket per 40 to 60 cards, by the same themes, that
   settles everything `just set debt` lists for its cards. Beside them, one ticket
   for the second run of random games, and one that runs the full window matrix over
   the set's recordings and fixes what it finds.
2. Round two: one ticket for what is left, after all of round one.
3. Round three: one ticket after that. It lists what still remains, with the reason, on
   the top epic, and closes. A remainder is not a failure.

Labels: `set-epic` on the top epic, with the set's code in its title, such as
`Implement The Hobbit (hob)`. The vizier and the Phase epic find the sets by that
label. `needs:arena` on tickets that study recordings, and `needs:oracle` on those that
run the oracles. Cloud workers offer both. Add no other pin unless the work needs the
machine. Every ticket has a tier, an `estimate_minutes` and at least one `design:`
label. Recent sets took a card ticket about 45 minutes and a UI ticket about 60 from
claim to landing (one in ten took over twice that), for single cards. Estimate a
batch at 60 to 120. Put the likely follow-ups of the sweeps in `unfiled_minutes`.

Acceptance of the Playable epic, for the hub to measure:

- `just set debt <code>` lists no `unwritten` card, except those named in the epic with
  their reason, and none that owes `ui`. Waiting for Phase is not a reason.
- `just count-gate` passes with no bar raised by 1% or more.
- A game that plays a card of each headline mechanic from a client built as the installed
  app builds it (see the `ignite` skill, "The graph").

## 4. File it

1. Write the batch as a script in the scratchpad that builds the JSON, so that the card
   lists are checked and not typed.
2. Check: every unwritten card is in exactly one ticket, every `design:` label resolves
   in the ticket's parent, every ticket has a tier and an estimate, and nothing waits
   for a person.
3. `ignite ticket batch <file>`, then `ignite plan check` on all three epics, and fix
   what it finds. Leave the allocation at zero: the user or a vizier round releases
   the epic.
4. Report to the user: the epic, the cards per kind of ticket, the headline mechanics,
   the critical path in tickets and minutes, the total agent hours, the ids of the
   recordings you added, and what the oracles or Phase do not know. Give how many
   sessions the graph can use at once beside how many the pool can run
   (`[pool.cloud]` and the machines' ceilings in `ignite.toml` and `ignite fleet`).
   When the pool is the smaller number, say so: only the operator can raise it, apart
   from the cloud limit, which a vizier round moves inside its policy's range.
