---
name: set-epic
description: Plan and file the two Ignite epics, Playable and Proven, that implement every card of a Magic set, for a worker pool to finish in as little wall-clock time as possible. Studies the set's mechanics, cards and Arena recordings, settles the design, and files both graphs of tickets parked. Use when the user names a set and asks to implement it, support it, or file an epic or plan for its cards.
---

# Filing the epics for a whole set

The aim is every card of the set playable, with prompts and effects a player
enjoys, in the least wall-clock time. Time matters most, then CPU, then LLM
tokens. This session designs everything and files the complete graph. No
ticket's work is to figure out a design, and nothing waits for the user.

The user asks for a set by name, or a worker holds a ticket `Plan the <set>
(<code>) epic` that a vizier round filed. That ticket stands for the user's
request, and the approvals below cover it.

Read the `ignite` skill's Plan section and the `card-writing` skill first. Their
rules hold here except where this skill says otherwise. Use only
`docs/ticket-tiers.md` to choose each ticket's tier and review label. The
card classifications from `just set plan` describe the work left on a card.

The user has approved this non-coding work for every epic filed with this
skill, within these limits. Quote the line in each ticket that does the work.
Anything else on `AGENTS.md`'s list, such as a tournament or a count-gate rise
of 1% or more, needs its own yes.

| Work | Limit |
| --- | --- |
| Random games over the set's cards | 60 minutes of wall clock a run, two runs |
| UI sweeps | one ticket per 40 to 60 cards |
| Arena studies | four rounds of comparing and fixing per mechanic: one in Playable, three in Proven |
| Settling debts after the set is playable | three rounds |
| Deleting the videos that this epic added | once, when the set is playable |

## How a card lands

A set is finished twice, as two top-level epics. No epic stands above them, so each
has its own allocation and closes by itself:

- **Playable**: every card is in the game, and every new prompt and effect is
  built. This is the date that counts, so its tickets run only the checks that
  say whether a card follows its rules, whether a player can answer its prompts,
  and whether shared code still works.
- **Proven**: every other check. What the cards still owe is settled in at most
  three rounds, and the look of each headline mechanic is matched to Arena. It
  waits for the Playable epic, and stays parked until the user releases it. No
  other set waits for it.

A card lands provisionally when it compiles, its rendered text matches its
Oracle text, its scenarios pass in Vellum, neither oracle disagrees, and its
moments play from both seats. A fault in how a moment looks or moves, such as an
overlap or a flight that is partly covered, does not stop it: the card lands
owing `ui`. A control that the player can't reach does. `just set check` tests all of that for every card
file a change touches, with one run of each step. `just set check --mark` then
writes what the card still owes on a line in its own file, so tickets writing
different cards never edit the same list:

| Word | Settled by |
| --- | --- |
| `unread` | comparing the definition with the Oracle text and the rulings, clause by clause, and fixing what is wrong, then `just set read <name>`. Only a card that `just card ingest` landed owes it |
| `proof` | a scenario that kills the surviving mutant or exercises the ability |
| `oracle-gap` | a scenario an oracle can play, or an entry in `data/oracle-exporter-gaps.json` with an exporter fix |
| `no-oracle` | the same. Until then a cold read stands in (below) |
| `rulings` | an entry in `data/rulings-ledger.json` or `data/rulings-groups.json` |
| `ui` | someone looking at its moments and filing what is wrong, then `just set seen <name>` |

`just set debt <code>` lists them. Players see no difference.

## 1. Study the set

Do this in the session, from a tree of your own (`ignite start "Plan the <set>
epic"`), with read-only subagents on Sonnet for whatever reads in parallel.

0. **Claim the set** before you read anything, so that no other session plans or
   lands its cards. Title the ticket `Plan the <set> (<code>) epic`, label it
   `set-epic`, and close it only when both epics, which have the same label, are
   filed. If the Phase drafting epic has a landing coordinator, tell that
   worker with `ignite tell`, and read the manifest of any landing shard that is running
   (`ignite artifact list`): a card in it lands without you.
1. **The oracles and Phase.** Check that the pinned XMage and Forge
   (`tools/src/vellum_tools/oracles.py`) have the set's cards, and that the
   pinned Phase release drafts some of them (`just set plan <code>`). When one
   does not, look for a newer version that does. Move Phase with
   `just card phase-pin`, and an oracle by its pin. Land that before filing. If
   no version has the set, go on: the cards owe `no-oracle`, and the epic says so.
2. **The cards.** `just census`, then `just set plan <code>`, which covers every
   card printed under the code, reprints included. Commander decks, bonus sheets
   and special guests have codes of their own: add one only if the user named
   it. The JSON it writes has each card's tier. The tier says what Phase's
   translator can write, not what Vellum's vocabulary can: in one set, 70 of 95
   `vocabulary` cards needed no new vocabulary, and 25 of 80 `composed` cards did.

   Then measure the `drafted` tier. A complete draft is not a card that will
   land: `just card ingest` rejects one that is wrong or that no oracle confirms, and
   earlier rounds have landed many of the good ones. Pass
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
   `passes`, `provisional` (wrong in no step, but owing more than every ingested card
   does), `rework` (with what is wrong) and `unmeasured`, which should be empty.
   **Whose cards they are.** From the moment planning starts, every card printed
   in the set belongs to the set's epic, and the Phase drafting epic leaves those
   names out of its landing manifests. Hand a card back to it only when an open
   ticket of that epic already fixes the exact thing its draft fails on. List
   those cards in the Playable epic's body under `Handed to Phase`, each with the ID
   of that ticket. Nothing waits for them: when the leftovers ticket starts, it
   writes every handed card that still has no file.

   **What other epics are adding.** Read the Design of every open set epic
   (`ignite ticket list --label set-epic`) and the titles of the Phase epic's open
   vocabulary tickets. Do not file a clause or mechanic that one of them already
   adds. When a set epic adds it, put its cards in a card ticket that depends on
   the ticket that adds the vocabulary ("Set epics may depend on each other" in
   section 3). When the Phase epic does, put them in the leftovers ticket, with the ID
   of the ticket that adds it.
3. **Blocked cards.** Search the open tickets for the set's cards, and read the
   `partial` entries of `data/card-text-allowlist.json`, for any card that a new
   mechanic would release.
4. **The mechanics.** Read the set's release notes and mechanics article, and
   the Comprehensive Rules for each. Name the three to six **headline**
   mechanics: those that many cards have, or that players will judge the set by.
   For each mechanic, find what Vellum already has by searching
   `engine/crates/vellum_card/src` and the cards that do something close.
5. **The long tail.** Find out for every unwritten card, whatever its tier, which
   of its clauses the vocabulary cannot say. This is what the whole graph rests on.

   - *Read.* Give each of about five Sonnet subagents 45 cards with their Oracle
     text. For every clause that is not routine, it names the vocabulary entry or
     the written card that says it, or what is missing and in which module. This
     takes about five minutes. Keep the answers as JSON, since the tickets quote
     them.
   - *Compile the riskiest.* Reading reports too much as possible. Have the 30 cards
     whose answers look least certain written as definitions, and run
     `just set check --fast` on them once or twice, for measurement only. In one set
     six of 32 passed, 16 differed only in how the renderer words a clause, and seven
     needed engine work after all: five of them because the layers refuse a
     condition or an amount (`unapplied` in the `play` step), which no reading
     showed. Keep the files outside the repository, and put each definition that
     compiled in its card's ticket.
   - *Group* the missing clauses by the engine module they change, each with the
     cards that need them. A group has up to six clauses when the epic is one set,
     and up to ten when several sets are filed together. State the size in the epic.
     Whatever the number of clauses, split a group that would change 100 files or more
     under `engine/crates/`. In the first eight sets, engine tickets that
     changed 15 to 59 files took a median of 0.8 hours to land (43 tickets), those with
     60 to 119 took 1.2 (45 tickets), and the five with 120 or more took 9.5, because each file is another
     chance of a conflict. In the next six sets (118 engine tickets outside a landings
     freeze), those with 15 to 59 files took a median of 0.55 hours (46 tickets) and
     those with 60 to 99 took 0.89 (30 tickets), while the eight with 100 or more
     jumped to 2.77 hours (4.20 for 100 to 119), and across all ten tickets with 100
     or more files six took 4.2 to 10.9 hours. New variants of shared enums make a group wide: one of
     `Filter` changes about 40 files, of `Effect` 28 and of `CostPart` 23. The widest
     group of Aetherdrift had only five clauses, but added a variant to each of these
     and to `Governed`. For an estimate, count the files that name a similar variant
     (`git grep -lw 'Filter::OwnedByController' -- engine/crates | wc -l`) and add them up.
     A phrase that only the renderer words differently is no clause. If its words
     differ too (`tools/src/vellum_tools/card_words.py`), it goes to the
     Wordings ticket (section 3), with its cards.
6. **Arena.** If the set is on Arena, look for recordings with `just video card`
   (which recordings show a card) and `just video find <video id> <pattern>` (where
   in one recording), and add two to four with the `arena-recordings` skill
   where they are missing. Note the ids you added, since only those are deleted
   later. For each headline mechanic find at least two clips and write down
   recording, time and what Arena shows. That is a first pass: the ticket does
   the close study. A missing recording never delays the epic.
7. **Known UI problems.** Look at a few existing cards that ask the kinds of
   questions the set asks (`just client spec`). A weak shared prompt is cheaper to
   fix before thirty cards use it, so file the fix in the graph.

## 2. Settle the design

Write it into the Design field of each of the two epics, as the `ignite` skill's
tagged sections, because a `design:` label resolves only in the ticket's immediate
parent. The Playable epic's body holds the study: the headline mechanics, what is
known of the cards, the cards handed to Phase, the choices made without asking, the
recordings added and the code map. The Proven epic's body names the Playable epic and
leaves the study to it. The Playable epic's Design has:

- `common`: what every ticket needs and no more, since each one is shown it: how a
  card lands (above), the CPU rules, the UI rules, the IDs of the Proven epic and of the
  leftovers and Wordings tickets, and that a contract is built as written, with a correction to
  its section when it proves wrong. Copy the texts below.
- `cards`: the batch loop and what to do with a failure, for the tickets that write
  cards (`design:cards`). Copy the texts below.
- one section per mechanic: the vocabulary entry with its exact Rust shape and
  doc comment, in a form that leaves every existing card file compiling (a new
  variant, or a `const fn` beside the old one, never a new field in a struct or
  variant that card files write out), the rules cited by number, where its state
  lives (K4), what it costs a game that does not use it, the decisions it raises, and the interface
  contract below. Read each rule you cite in the pinned text
  (`$VELLUM_CACHE/rules/`) first: two of 29 written from memory were wrong.
- one section per clause group, in the same form but shorter.
- `drafting`: how a ticket that adds vocabulary writes, reviews and builds, for the
  foundation, the mechanics' engine tickets, the clause groups and the leftovers
  (`design:drafting`). Copy the text below. Wordings, card and UI tickets don't get it.
- `wordings`: each phrase that the renderer must say in the words of Oracle text.

The Proven epic has its own `common` section. Include the table of debts above
and the verification instructions below. Round one covers `unread` and the other
debts except `ui`, which the UI sweeps cover. Both include the set's Phase cards.
The `sweep` section for UI sweeps (`design:sweep`) holds the CPU and UI rules and
the Arena recordings. Each headline mechanic has an `arena-<mechanic>` section
for its Arena match (section 3).

**Verification** (copy into the Proven epic's `common` section).

> Work through one kind of debt at a time across the assigned cards. Settle
> routine cases such as a missing scenario or a rulings entry. Keep the
> evidence for each failure, including the card, how to reproduce it and the
> expected and observed results. Continue checking the other cards.
>
> Give complex repairs their own tickets. For example, if a scenario shows that
> a choice goes to the wrong player, record the seats and the failing decision.
> If fixing it requires changing how the engine assigns decisions, file that
> change separately. Search open and in-progress tickets across sets for the
> same cause. Add evidence to an existing ticket or file one repair per cause
> under Proven with all affected cards. Use `--independent` if the repair can
> start without your changes. Use `docs/ticket-tiers.md` for its tier
> and review label. Name the files, the regression test and which failed checks
> the repair must rerun. Record the repair ID with each affected finding.
>
> Leave the debt on the card until the check passes. The repair worker reruns
> the failing cases and updates the card's record. Later rounds check the
> repair's status and report any remaining debt without filing it again.

**The interface contract of a mechanic** is what lets the engine ticket and the
UI ticket run at once. For each decision it gives the `Purpose`, the options and
which are offered, the prompt's exact words, what is highlighted, where the
choice is made (on the table, in a tray, on a button), what the default and the
cancel do, and what each player sees. For each effect it gives the script step,
what moves from where to where, and what stays still. For lasting state it gives
where a player reads it and how the opponent does. Then go through the cases that
a first draft leaves out: several objects at once, a spell on the stack, a token, a
land, a double-faced card, an object whose owner does not control it, the
opponent's screen, a choice that cannot be paid for now, and Baseline graphics.

Use what Vellum has before anything new: name the existing prompt or animation
that each decision and effect reuses. Only a headline mechanic may have a new
one. Note an effect that Arena made for a single card, and do not build it.

Ask of every prompt: does the player know which card asks, what each answer does,
and why now? Is there a question whose answer is always the same? Then there is no
question. Are the choices shown as the cards or objects they are, not as a list of
words?

An AI rollout policy for a card is written only where the default answer would
wreck the game, such as paying life to death.

### Texts for `common` and `cards`

**Batch loop** (`cards`).

> Use the `card-writing` skill for how a definition is composed. Where it differs
> from this section, this section holds, because the cards land provisionally and in
> batches: use `just set check`, not `just card check`. Stop after two attempts.
> Write no scenario for a mutant, no rulings entry and no corpus entry. A blocked
> card goes in a comment on the leftovers ticket, whose worker files a ticket
> for the missing vocabulary if the card stays blocked.
>
> 1. Skip a card that has a file by now: an ingest or another ticket landed it.
> 2. Name every card of the batch in one `just card new`, and again in one
>    `just card brief`: each builds once for all of them. Print the brief to a file
>    and read it in parts: six cards print 32 KB. Write every definition before you
>    test any.
> 3. `just set check --fast` until each compiles, renders and plays, then
>    `just set check --mark`. Fix everything one run reports before the next run.
> 4. An attempt is a change to a card followed by a run in which that card compiled
>    and failed. A compile error is no attempt: look up the function it names and fix
>    it. A card that still fails after two attempts leaves the batch: delete its new
>    file and add its name, with the first failing output, as a comment on the
>    leftovers ticket. Never hold the other cards for it.
> 5. For a card neither oracle played, start a fresh subagent with only the Oracle
>    text, the rulings and the definition. It writes what the card would do. Fix
>    each difference from the Oracle text, and write one scenario from its reading.
> 6. Land the batch as one commit. Do not write scenarios to kill mutants, fill the
>    rulings ledger or add to the interface corpus: the Proven epic does.
>
> This ticket changes only card files, their scenarios, the scripts that drive
> XMage and Forge, `tools/src/vellum_tools/render_diff.py` with its test, and data
> files. It changes nothing under `engine/crates/`, not even one new enum entry: every
> engine change costs over an hour of builds, tests and `just count-gate`, and a
> vocabulary ticket pays that once for many clauses.
>
> A card that needs such a change leaves the batch: delete its new file, and comment
> on the leftovers ticket with the clause, the function or type it needs changed,
> and the card's name. Read that ticket's comments first
> (`ignite ticket show <leftovers> --comments`):
>
> - A vocabulary ticket has the clause: comment on that ticket too, with the card's
>   name.
> - What stops a card is not always a clause. A generated scenario that cannot be
>   played, a game that outgrows the `Small` layout (`Stalled(Capacity)`) and a client
>   check that fails on a shared layout each count as a clause here.
> - Your comment brings the clauses that have no ticket up to the epic's group size:
>   file one vocabulary ticket for all of them, with
>   `--parent <this epic> --independent` so that it does not wait for your batch.
>   Choose its tier and review label using `docs/ticket-tiers.md`. Name each
>   clause, what it changes and the waiting cards, which it also writes.
>   Put its ID in a comment on the leftovers ticket, whose worker then leaves those
>   cards to it.
> - The leftovers ticket is in progress or closed: file one ticket under the epic
>   for the card and its clause instead of the comment, since nobody will read it.
>   Use `docs/ticket-tiers.md` for this ticket too.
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
> - The oracle plays the card against its text or a ruling: record it with
>   `just card diverge`, with `--code` naming the oracle's code at fault once you
>   have read it, or `--unconfirmed` (the `card-writing` skill says which).
> - Our script cannot drive the oracle, such as a choice it never answers or a
>   command it does not find: add an entry to `data/oracle-exporter-gaps.json`
>   that names the oracle, the card, the scenario and the gap. The card stays in
>   the batch and owes `oracle-gap`, or `no-oracle` and the cold read of step 5
>   when the other oracle can't play it either. Do not fix the script here: the
>   Proven epic does. XMage fails this way on every card cast for its own
>   flashback cost.
>
> The interface faults that `just set check` lists as ones a card may land with
> need nothing from you: a UI sweep of the Proven epic finds them again and files
> them. Never drop a card for one.
>
> Write every comment before `ignite land`. The landing closes the ticket, and the
> hub then refuses comments from a cloud session.
>
> When the only failure is `render` and both texts give the same instructions in
> the same order, the card is right and only the phrasing differs. Never bend the
> definition to get the words. The check already accepts the same words in another
> phrasing, unless the card owes `no-oracle`. If a Wordings ticket lists the phrase
> and has landed, rebase and run the check again. Otherwise copy the `entry:` line
> that the failure prints to `data/card-text-allowlist.json`, with one sentence in
> its `note` that says why they mean the same. If three or more cards would need the
> same entry, counting those the file already lists with the same difference, since
> no batch sees the others' cards, add the phrase to `PHRASES` in
> `tools/src/vellum_tools/card_words.py` instead, with a test. Two events where
> the card has one, such as two damage instructions for damage dealt at the same
> time, are not a difference of phrasing.

**CPU** (`common`).

> `just set check` is the only heavy command a card ticket runs. Never run
> `just card check` in a loop, `just fuzz`, a full window matrix, `just count-gate`
> or a whole check family for a card file. A `tier:high` ticket that changes the
> engine, or any ticket that changes `engine/crates/vellum_kernel/`, also runs
> `just count-gate`, once, at the end. If the count exceeds the tolerance,
> the same run compares with the base. Remove only the cost this change adds.
> A `tier:light` ticket that leaves the kernel alone does not run it, and
> its acceptance criteria don't ask for it: a daily run counts what has landed.
> The random games, the full windows and the mutants have tickets of their own.
>
> After the last edit, use `ignite test client-clippy:<crate>` for each
> client crate the ticket changes. For routine client edits, leave phone Clippy
> to the macOS landing gate or tip verification after a Linux landing. To
> investigate a phone-specific lint or compile failure, run `ignite test` on
> macOS with the affected target, `client-phone-clippy:aarch64-apple-ios` or
> `client-phone-clippy:aarch64-linux-android`.
> Leave Pyre to the landing gate for `tier:light` tickets, as described in
> `AGENTS.md`. Other tickets that change Python run the affected project's
> Pyre check once after the last edit. `just set check` covers the cards.

**Engine changes** (`common`).

> Land early, because other tickets edit the same `match` arms and each hour brings new
> conflicts. Squash the ticket's work into one commit before the first `ignite land`, so
> that a rebase meets each conflict once. In `ignite test`, name the test modules that
> your change touches, never a whole crate (`rust:vellum_cards::*`) or a whole interface
> family: the landing chooses the rest. After a conflict, run only the lints, those tests
> and this ticket's cards, and land again at once.
>
> The cards that an engine ticket writes land provisionally too: write no scenario for a
> mutant and no rulings entry, and do not run `just client corpus --update` for them.
> The corpus leaves out a card that owes `ui`, and recording takes up to an hour.
>
> Never change a variant or a struct so that existing card files must be edited: add a
> variant or a `const fn` beside it. Otherwise every card that another ticket is
> writing stops compiling when this one lands.
>
> A clause, Wordings or mechanic ticket that drops a card files one ticket for it under
> the epic with `no-provider:codex`, because the leftovers ticket does not wait for
> this one. When you know that your change leaves a rule wrong, fix it or file a
> ticket for it before you land. Nobody works on a comment on another ticket until
> that ticket starts.
> An older engine fault that you find goes in a ticket too, with `--independent`. File it
> under the Proven epic, unless it gives a wrong result in ordinary two-player play.

**Engine review** (`common`).

> A ticket labelled `review:inline` has its diff read by one fresh subagent on Sonnet
> before it lands (`ignite guide review`). Give it the Oracle text and rulings of the
> ticket's cards and the clauses of the design section too, and ask it to try each
> clause in these cases: the other player's turn, X (its announced value on the
> stack, 0 elsewhere), a cost of {0} and no cost at all, a source or target that has
> left or changed controller, a copy, a token, and two of the card at once. Ask it
> also whether a game without the card runs any new code, and whether a test or
> check was skipped or loosened. Each real gap becomes a scenario with its fix. The
> landing note says what the review found.

**Drafting** (`drafting`, a section of its own, for `design:drafting`).

> A ticket that adds vocabulary writes everything first, has it reviewed, and only
> then builds. A failure that reading finds costs no build.
>
> 1. *Settle the shapes.* Read the design sections and the files they name, and write
>    down the exact Rust shape of each new entry. Name all of the ticket's cards in
>    one `just card new` and one `just card brief`, before any engine file changes,
>    because half-written engine code stops both. Put new code in a new file beside one
>    that would pass 800 lines: a landing refuses a file above 860, counting what other
>    tickets added meanwhile. Don't move existing code out of a shared file to make room
>    unless a check names that file, because each open ticket that edits it then conflicts.
> 2. *Write without building.* With four cards or more, or clauses in separate
>    modules, start two to six subagents on Sonnet at once, each with a group of
>    clauses and their cards. Give each one the Oracle text, the rulings, the design
>    sections, the shapes and the full paths of the files it may write. No two write
>    the same file. A subagent does not edit a file that two groups need: it reports
>    each such edit as the exact old and new text, and you make it. No subagent runs a
>    build, a test, a formatter, or any `just` or `ignite` command. With fewer cards,
>    write them yourself.
> 3. *Review before the first build of the whole.* Start fresh subagents on Sonnet
>    that may only read. One, or one for every 12 cards, gets only the Oracle text,
>    the rulings and the definitions, and says clause by clause what each card would
>    do and where that differs from its text. Another gets the engine diff, the rules
>    it cites and the design section, and tries the cases listed under "Engine review"
>    in the section `common`. Settle every finding: a fix, or the reason why it is
>    none. This is the review that the label `review:inline` asks for. Repeat it only
>    for engine code that changed in substance afterwards.
> 4. *Then build.* Run `just set check --fast` until each card compiles, renders and
>    plays, then the tests of what you changed, then `just set check --mark`. Fix
>    everything one run reports before the next run. Run `just count-gate` once, at
>    the end, only if the section `common` says this ticket runs it.
> 5. *Land this ticket alone, at once.* Never hold it to land with another ticket's
>    clauses, and never add clauses to it that its body does not name. A clause that
>    still fails after two rounds of repair gets a ticket of its own with its cards,
>    and the rest lands.

**UI** (`common`, and `sweep` in the Proven epic).

> Fixing the interface of an older card is in scope when this work shows a problem
> with it. A fault in a shared prompt or layout is fixed in the shared code, not on
> the card. A UI sweep files such a fault instead of fixing it. Look at pictures, not at trees alone, from both seats, on desktop and
> phone. MTG Arena decides behavior, order and wording, and Vellum's own style
> decides the look (`AGENTS.md`, "UI").

## 3. The graph

Children of the Playable epic, directly under it, in the order they can start:

| Ticket | Depends on | Size |
| --- | --- | --- |
| Foundation | nothing | one for each new mechanic, or for several that share new types: types, purposes and prompt shapes, and the plainest case of each mechanic with one card |
| Wordings | nothing | one per ten phrases that the renderer says in other words than Oracle text, with the cards that need only that |
| Ingest | nothing | one: `just card ingest --manifest` over the groups `passes` and `provisional`, whose cards land unread. A card that it rejects goes to the leftovers ticket |
| Routine cards | nothing | 15 to 20 cards each, from the `composed` tier and the `rework` group |
| Shared prompt fixes | nothing | one per prompt |
| Mechanic, engine | foundation | one per mechanic, with one card and one rules-library scenario, and both oracle harnesses |
| Mechanic, UI | foundation | one per new decision, table state or effect |
| Clause groups | foundation, only if they use its types | a group of clauses (step 5 of the study) and all the cards that need only them |
| Mechanic cards | that mechanic's engine ticket | 15 to 20 cards each |
| Leftovers | the routine cards and the ingest | the cards those tickets dropped, the clauses that never filled a group, the drafts that ingest rejected, those that no oracle confirms included, and the cards handed to Phase that never landed |

- **Batches are themed**, such as removal, or creatures with an enters trigger, so
  that one vocabulary search serves the whole batch. Name every card. No card is in
  two tickets, and together the tickets cover every unwritten card: check that with
  a script before you file. A card of the `store` tier needs no file and no ticket.
- **Ingested cards** land with `unread` on their line, and no ticket of the Playable
  epic reads them. The Proven epic does, in round one.
- **A `rework` card** goes in a routine ticket with what the plan says is wrong with
  its draft, usually one clause that renders differently. Its draft is the starting
  point. When the clause needs new vocabulary, the card goes with that clause group.
- **Never put several clause groups in one ticket.** Bloomburrow tried it, with 13 and
  17 clauses in its two kernel tickets. Writing without builds and reviewing first took
  9.6 CPU minutes a clause before landing, where kernel groups of the two sets before took
  15.3, so every group works that way now (`drafting`). The size cost that saving again:
  the larger change touched 300 files, lost landing after landing to conflicts and took
  9.5 hours to land, the other took 4.5, and the median clause ticket of the two sets
  before took under one. With landing, a kernel clause cost 38 CPU minutes either way.
  Half of the clauses had landed after 12.7 hours, against 2.5 and 3.3.
- **Group kernel changes together.** Keep clauses that change the kernel in
  as few groups as the size limits in step 5 of the study allow.
- **Clause groups that change the kernel start first.** Give them priority 1, and give
  the other clause groups, the Wordings and the card tickets priority 2. Within an epic
  the pool takes the higher priority first, then the ticket with the longest chain behind
  it, then the oldest, so file the largest kernel group before the others, and the card
  tickets last. In each of the first eight sets the last clause or mechanic ticket to land
  changed the kernel, and no Wordings ticket was ever last. Foundations got few
  sessions, and with everything at priority 1 its two Wordings tickets took two of the first
  three, while the kernel group that landed last waited 6.3 hours. None of them waits for
  another.
- **The leftovers ticket** is filed first, and each card ticket gives its ID, since
  its comments are the list of clauses that card tickets found missing. An ID exists
  only once a ticket is filed, so file the epics, the leftovers and the Wordings in
  one batch, and everything that names them in a second. Its worker
  adds the clauses that never filled a group, with their cards. It never waits for a
  clause group, a Wordings ticket or a mechanic. Each of those writes the cards that need
  its vocabulary, and files a ticket for a card it drops. In Edge of Eternities the
  leftovers waited 11 hours after the last batch for such tickets, with 14 cards ready to
  write.
- **Keep card tickets eligible for the cloud.** A card ticket may name any
  `ignite ticket` command, which a cloud session runs as a fleet machine does.
  Naming `ignite ledger`, `ignite fleet`, `ignite queue`, `ignite status` or
  `ignite flaky` keeps a ticket off the cloud.
- **Set epics may depend on each other.** The user has approved a blocking
  dependency on a ticket of an earlier set's epic, for every epic filed with this
  skill. Add it with `"external": true` on the batch's `dep_add` wherever a ticket
  needs what the other one adds. The dependency makes sure that the vocabulary is
  there, so never tell a worker to look whether another epic's ticket has landed, or
  to build its clause if it has not. Depend on the one ticket that adds the clause,
  never on a whole epic, and never on a later set, so that no two epics wait for
  each other. A ticket that waits for another set holds only the clauses and cards that
  use what it waits for, and each of the others goes in a ticket that can start now. In
  Final Fantasy one card of a clause group needed the warp ticket of Edge of Eternities,
  so the group's other four waited 10 hours more than they had to, and the set with them.
- **Never file a ticket for each card that waits for another set.** Before you file,
  look up the status of each ticket that they wait for. A card whose ticket has closed
  waits for nothing, so it goes in an ordinary batch or clause group. Put the cards that
  still wait in at most three tickets, whichever sets they wait for: one for cards that
  need only a definition, one for clauses outside the kernel and one for kernel changes.
  Each depends on every ticket that its cards need. Split one further only to keep to
  the size limits of a clause group. Streets of New Capenna filed eight tickets for nine
  such cards, seven of them for a single card. Everything they waited for had landed
  before a worker took any of the seven, so the split saved no time, and each would have
  paid for its own session, build tree and landing.
- **Do not wait for another epic's ingest** to land this set's drafts. The set lands
  its own, and the batch loop skips a card that has a file by then.
- **Keep the critical path at three**: foundation, mechanic, its cards. Accept merge
  conflicts rather than adding an edge. An edge needs a result, not a shared file.
- **Land each foundation small and at once**, since most of the graph waits for it. It
  lands when its checks pass, and leaves the pictures of its prompts to the UI ticket.
  Never put two mechanics that share no type in one: in Tarkir: Dragonstorm such a
  foundation took 9.6 hours, and five tickets waited for both of its mechanics.
- **Split a batch by what it waits for**, even into batches of fewer than 15 cards. In the
  same set, seven cards whose foundation had landed waited 6.3 hours more, because three
  cards of their batch needed the other foundation. This is for tickets of the same
  set: cards that wait for another set follow the rule above.
- **A card with two new mechanics** goes with the one that lands last.
- **The UI ticket does not wait for its engine ticket.** Specs and films need a real
  card, so the foundation gives a new mechanic its plainest case and lands one card
  with it. The UI ticket builds on that card. Whichever
  of the two lands second checks that card end to end.
- **UI depth.** Every UI ticket here gets one round: it films Arena's clips and Vellum
  side by side from both seats and both layouts, and fixes what stops a player from
  following or answering the mechanic, then the largest other difference. It lists the
  differences that are left in its landing note. An Arena match ticket of the Proven
  epic takes a headline mechanic further.

Children of the Proven epic. The epic depends on the Playable epic, and a ticket below
may also depend on single tickets of it. The two are separate epics, so each of these
dependencies needs `"external": true`, which the user has approved for every set.

Give each verification ticket a list of checks and a measurable result.
It reports what passed, what it settled and the repair ID for each complex
fault. File a known complex repair separately from the outset. When a check
finds one, follow the verification instructions in `common`.

1. In round one, file one ticket per group of 40 to 60 cards by theme. Each
   runs `just set debt <code>` and settles routine debts other than `ui`.
   Run these checks alongside them.
   - UI sweeps cover 40 to 60 cards each (below).
   - File one Arena comparison per headline mechanic with `needs:arena`. Name
     the Playable UI ticket and repeat the clips and what Arena shows in
     `design:arena-<mechanic>`. Read the UI ticket's landing note and film both
     games side by side from both seats and in both layouts. Rank the differences.
     Address the largest first. If a separate repair is needed, give its worker
     `needs:arena` and the clips to verify the fix. If another comparison
     is needed, file it with a dependency on the repair. Record the round
     number so the mechanic gets at most three Proven rounds across all tickets.
   - One ticket runs the full window matrix over the set's recordings. Record
     each failing prefix, window size, seat and moment. Group failures by cause.
     Each failure must pass on rerun or have a repair ticket.
   - Two tickets run random games as described under `named_cards_keep_the_invariants`
     in `engine/AGENTS.md`. The second depends on the first and uses other seeds.
2. File one round two ticket after all of round one and the sweeps. Run
   `just set debt <code>` again, settle routine cases and reconcile outstanding
   findings with repairs.
3. File one round three ticket after round two. Repeat the check and comment
   on the Proven epic with each remaining debt, its reason and any repair ID.
   A remainder does not prevent this ticket from closing.
4. File one video retirement ticket after the sweeps and Arena comparisons
   when the set added recordings. Before closing a comparison, make that
   ticket depend on any new repairs or comparisons that still need the clips.

Never file any of these under the Playable epic, where it would delay the date that
counts: a sweep, a run of random games, an Arena match, or a fault that one of them
found. The exception is a fault that stops a player from playing on, or a wrong game
result in ordinary play, while the Playable epic is open. A wrong result that takes an
unusual sequence, such as a creature that leaves in response to one trigger, goes under
the Proven epic too. In the first three sets, 11 sweeps filed 33 faults, of which two
were P1, and most were in shared code and not in the set's cards.

- **A sweep** runs `just set check --moments <cards>` and asks the questions of section 2.
  It reads every moment as text with one command for all its cards,
  `just client spec <card> <card>... --layout both`, never one command per card. Then it
  draws each different prompt, table state and effect once, from both seats on desktop and
  phone, and not again for each card that shows it, since a picture takes about 30 seconds
  of CPU. A table state is, for example, an Aura on a land, a land that is also a creature,
  a hybrid cost or a crowded row: the text does not show what is wrong with those.
  The sweep fixes what comes from a card's own files or its words. Before it
  files a fault in shared prompt, layout or animation code, it spends a few minutes finding
  the cause in the code. Then it looks for the same fault in
  the open tickets of every epic, because the sweeps of several sets meet the same shared
  layouts: `ignite ticket search --status open "<words>"`, and again with
  `--status in_progress`. The search finds the tickets whose title, body or ID holds every
  word, so search for the path of the shared file that the new ticket would name, such as
  `row.rs`, and then for the name of the layout or control, such as `battlefield row`. A
  fault that a ticket already has gets a comment there with the card and the moment. A new
  fault follows the repair process in `common`. Its title names the layout or control and the
  window, and its body the card, the moment, the seat, what is wrong and an estimate.
  The sweep then runs `just set seen <names>` for cards that pass `just set check`.
  For each remaining card, the repair ticket names the card and runs the command
  once the fault is fixed. It passes `--corpus` for a card that shows a new kind of
  prompt, table state or effect, so that the landing gate guards it from then on, and
  then runs `just client corpus --update <card>/` for those cards. Without a name that
  command records every card, which takes about an hour. The sweep covers the set's Phase
  drafts too, which nobody has looked at.
- **Videos** runs `just video retire <ids>` with exactly the ids that you added, and is
  left out when you added none. It needs a source Mac, so label it
  `machine:jarvis` or `machine:multivac`.

**Provider exclusions.** Codex workers have returned card implementation tickets
without writing the cards. Add `no-provider:codex` to each ticket that writes,
ingests or corrects a card definition. This includes foundations, Wordings,
Ingest, routine cards, engine mechanics, clause groups, mechanic cards, leftovers
and follow-ups for dropped cards. Apply the same rule to work under Proven that
requires a card implementation change. A ticket that only tests or displays a
card can still go to Codex.

Put the label on the individual ticket. Tickets inherit exclusions from their
ancestors, so keep this label off both epics. It excludes local and cloud Codex
workers. Keep the ticket's tier, design and capability labels so that other
eligible providers can take the work.

Label both epics `set-epic` and include the set's code in their titles. For example,
use `The Hobbit (hob), playable` and `The Hobbit (hob), proven`. The vizier and the Phase epic find
the sets by that label. `needs:arena` on tickets that study recordings, and `needs:oracle` on those that
run the oracles. Cloud workers offer both. Add no other pin unless the work needs the
machine. Every work ticket has a tier, an `estimate_minutes` and at least one `design:`
label. From claim to landing, the tickets of Edge of Eternities and Final Fantasy took a
median of 48 minutes for a batch of 11 to 18 cards, with no relation to its size, 95 for
a Wordings ticket, 210 for a clause group and 200 for the interface of a mechanic, and
the 15 sweeps of the first three sets took 190. Estimate those numbers. The ordinary
batches of the last three sets dropped five of their 342 cards, so size the leftovers
ticket by the cards it names and not by the drops. Put likely repairs from
verification in `unfiled_minutes`.

The Playable epic has no acceptance: leave its `acceptance` field empty, and that of
any child epic you file under it. The hub files a "Verify <epic>'s acceptance" ticket
when the last child of an epic with an acceptance closes, and that ticket would delay
the date that counts. With the field empty, the epic closes with its last child. This
replaces the `ignite` skill's rule that an epic states a whole-plan acceptance. Do not
file a verification ticket by hand either. The leftovers ticket's own acceptance is
that `just set debt <code>` lists no `unwritten` card, except those that another
open ticket of the epic writes and those named in the Playable epic's body with their
reason. Waiting for Phase is not a reason.

Acceptance of the Proven epic:

- The three rounds are done, and the last lists what remains, with the reasons.
- The two runs of random games left no failure without a fix or a ticket.
- A game that plays a card of each headline mechanic runs to its end in a client built
  as the installed app builds it (see the `ignite` skill, "The graph").
- The full window matrix ran. Every failure passed on rerun or has a repair ticket.
- Each headline mechanic's Arena match is done. Its last comparison lists the
  remaining differences and the tickets for outstanding complex repairs.
- The UI sweeps are done, and `just set debt <code>` lists no card that owes `ui`, except
  those that round three names with their reason.

## 4. File it

1. Write the batch as a script in the scratchpad that builds the JSON, so that the card
   lists are checked and not typed.
2. Check with the script: every unwritten card is in exactly one ticket, every
   `design:` label resolves in the ticket's parent, and every work ticket has a tier and an
   estimate. Check that every ticket assigned card definitions has
   `no-provider:codex` in its own labels, including the ingest and leftovers
   tickets. Neither epic carries that label. The Playable epic has no `acceptance`.
   Every path the tickets name is a full path that exists, and every
   `Type::Name` is in the code or is one that the design adds. Nothing waits for a
   person. Check that no verification ticket requires fixing every fault
   it might uncover. Each known complex repair has a separate owner and a
   specific check to rerun.
   Then give one card batch and one UI ticket, each with only its text and the design
   sections that its labels name, to two fresh Sonnet subagents that may only read. Ask
   what they would do first, where they would have to guess, what they could not find,
   and which clues are wrong. Fix the cause in the design or in the script. This takes
   about two minutes.
3. `ignite ticket batch <file>`, then `ignite plan check` on both epics, and fix
   what it finds. File both with allocation zero. When your planning ticket says to
   release the Playable epic, make the checks it names, then put the epic at the end of
   the queue of set epics with `ignite queue add sets <epic>` and release it with
   `ignite ticket update <epic> --allocation none`. The hub works out its weight from its
   place, so never set one.
   Otherwise the user or a vizier round releases it. Only the user releases the Proven
   one.
4. Report to the user: the two epics, the cards per kind of ticket, the headline mechanics,
   the critical path in tickets and minutes, the total agent hours, the ids of the
   recordings you added, and what the oracles or Phase do not know. Give how many
   sessions the graph can use at once beside how many the pool can run
   (`[pool.cloud]` and the machines' ceilings in `ignite.toml` and `ignite fleet`).
   When the pool is the smaller number, say so: only the operator can raise it, apart
   from the cloud limit, which a vizier round moves inside its policy's range.
