# The Proven Sprint

The Proven Sprint raises the quality of every card that landed provisionally. It
runs for 31 days, from Sunday, January 3, 2027 at 10:00 PM to Wednesday,
February 3, 2027 at 10:00 PM, and takes about 1,000 cards a day in groups that
share mechanics, after two smaller days at the start. On the last day no card
file has a `// Provisional` line.

The work has three aims, in this order:

1. **A beautiful, usable interface.** Experience so far says that this is ten
   times harder than correct rules, so it gets half of every day's budget.
2. **Correct rules**, and for every bug an answer to "why did this ship, and
   what stops the next one like it?"
3. **Less code**, because the same idea is written one way and reads like the
   card.

Speed is not an aim. The sprint only must not make the engine, the AI or the
client slower.

This plan replaces the "Proven" epics that were filed set by set. No ticket of
the sprint is filed yet. [Tickets](#tickets) describes how they will be filed.

## Decisions by the owner

These were settled on December 31, 2026.

| Question                                               | Decision                                                                                                                        |
| ------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------- |
| What gives when a day's budget is too small?           | Depth, by risk. The end date, the daily budget and the card count stay fixed                                                    |
| When does a card lose its `// Provisional` line?       | When the sprint has reached it. Problems that remain are tickets                                                                |
| Who works on it?                                       | Only `claude-b` and `claude-c`, only in cloud sessions, and those two accounts do nothing else                                  |
| Which models?                                          | Sonnet 5.6 by default. Opus 5.6 for the design of new interactions, for complex engine changes and for the critic               |
| Who judges whether a design is good before it lands?   | A fresh Opus session that sees only films and pictures                                                                          |
| May the interface differ from MTG Arena?               | Freely where Arena shows nothing, and by adding effects that keep Arena's flow. Contradicting Arena still needs the owner's yes |
| Which choices may Vellum make silently?                | Only those where nothing is lost. Any real trade-off shows a prompt with the best choice selected                               |
| Where do sounds and effects come from?                 | Visuals are built in code. Sounds come from CC0 (public domain) packs                                                           |
| In what order are the mechanics done?                  | Shared pieces first, then a mix of widespread and rare mechanics each day                                                       |
| How does the owner follow the work?                    | A gallery every Sunday. Nothing waits for his answer                                                                            |
| What is tried before the start?                        | Nothing. The tools and infrastructure are built this week, and the first days of the sprint take the place of a trial           |
| What happens to the specific bugs the old epics found? | All 311 were kept, taken out of the epics, labelled `proven-bug` and released to the other accounts                             |

## Where things stand

Measured on December 31, 2026.

- 30,588 of the 31,670 card files have a `// Provisional` line. The words on it
  say what the card owes, and most cards owe several things:

  | Word         |  Cards | Meaning                                                 |
  | ------------ | -----: | ------------------------------------------------------- |
  | `ui`         | 30,066 | nobody has looked at the card in play from both seats   |
  | `rulings`    | 26,292 | an official ruling has no entry in the ledger           |
  | `unread`     | 14,986 | a tool wrote the definition and nobody has read it      |
  | `proof`      | 11,960 | the card's scenarios would miss some mistakes           |
  | `oracle-gap` |  1,171 | neither XMage nor Forge confirmed some of its scenarios |
  | `no-oracle`  |    325 | neither XMage nor Forge confirmed any of them           |

- Magic's catalogs (`data/catalogs.json`) list 378 mechanics: 224 keyword
  abilities, 80 keyword actions and 74 ability words. About 338 of them occur in
  Vellum's card data. 51 occur on 100 or more provisional cards, and 232 on
  fewer than 30.

- The client has 21 ability icons, 20 designation marks, 8 captions for special
  ways to use a card, 55 effect looks and about 13 mechanics with an animation
  of their own. No list ties a mechanic to its presentation, so nothing reports
  a mechanic that has none.

- `docs/bugs.md` holds 1,570 bugs. [Rules correctness](#rules-correctness) says
  what they have in common.

## Budget

Both accounts are paid by the week, and Ignite reports how much of the week each
has used. Comparing those percentages with what the same days cost at API prices
gives a rough size for each account:

| Account    | Week starts         |   A week's worth | Share of each day | Sessions at once |
| ---------- | ------------------- | ---------------: | ----------------: | ---------------: |
| `claude-b` | Sunday at 10:00 PM  |           $2,400 |              $340 |               28 |
| `claude-c` | Thursday at 7:00 AM | $1,200 (a guess) |              $170 |               10 |
| Together   |                     |           $3,600 |          **$510** |               38 |

That is about $0.51 a card for everything: design, interface, reading, repairs
and planning. In the last two weeks a card written on Sonnet cost $0.50 and a
card written at the high tier $2.85. The sprint can afford its aims only if the
expensive work is done **once per mechanic** and the work per card is cheap and
done in batches.

A day's budget is planned like this. The first days replace these estimates with
measured numbers.

| Work                                           | Model  |  Tickets | Dollars |
| ---------------------------------------------- | ------ | -------: | ------: |
| Design a family of mechanics                   | Opus   |      2–3 |      50 |
| Build its prompts, effects and sounds          | Sonnet |     8–10 |     160 |
| Judge the films                                | Opus   |      4–6 |      45 |
| **Interface**                                  |        |          | **255** |
| Read and settle cards, about 50 to a ticket    | Sonnet |       20 |     115 |
| One way to write each idea (shared vocabulary) | Sonnet |      1–2 |      25 |
| Prevent a class of bugs                        | Opus   |      0–1 |      40 |
| Oracle gaps and scenario coverage              | Sonnet |      1–2 |      20 |
| Repairs of what the day found                  | Sonnet | as found |      35 |
| Planning and the daily review                  | Sonnet |        1 |      20 |
| **Everything else**                            |        |          | **255** |

### Spending evenly

Each account should spend about 14% of its week each day, spread over the day.
This week `claude-b` was used up about 17 hours after its reset, at 3:10 PM on
December 28.

Ignite can hold an account at a fixed percentage, but it can't pace one. The
setup adds a **pace** setting: Ignite draws an even line from 0% at the start of
the account's week to its stop percentage at the end, and gives the account no
new ticket while its use is more than 3 points above that line. Work then
spreads over the day by itself, both reset times are respected, and nobody has
to edit a number each morning. `claude-c` also keeps its stop at 85% of its
5-hour window.

When an account falls more than 5 points behind the line, the daily review pulls
work forward from the next day. Unused quota is lost at the reset.

### Reserving the two accounts

Today both accounts take any work that no other provider can take. Two parts
keep the sprint and everything else apart:

- **The sprint stays on these accounts.** Ignite can do this today. The sprint's
  epic carries `machine:cloud` and a `no-provider:` label for each of `claude`,
  `claude-api`, `codex`, `agy-claude` and `agy-gemini`. Every ticket under it
  inherits them. A `provider:` label can't name two accounts, because only the
  first one on a ticket counts. This set of labels has not been used together
  before, so one ordinary setup ticket carries it before Sunday, to confirm that
  it runs in a cloud session on the right account.
- **Everything else stays off them.** The setup adds a provider setting to
  Ignite that names a label, `sprint:proven`, and refuses any ticket that
  neither has nor inherits it. A regression that Ignite traces to a landing of
  the sprint gets the label too, so that the sprint pays for its own repairs.

If the setting is late, there is a way without new code. Both accounts go to
share 0, which means that they take only tickets that name them, and
`just sprint plan` gives each ticket a `provider:claude-b` or
`provider:claude-c` label, about two to one. The cost is that a ticket can't
move to the other account when its own reaches a limit, and that repairs need
the label by hand.

## Calendar

A card belongs to the day of its **rarest** mechanic among those that a day
names. Haste occurs on 1,288 provisional cards and says little about any of
them, so a card with morph and haste goes with morph. The other cards fill each
day up to its size. They are chosen to fit the day's themes: cards that destroy
things go with targeting, and cards that make tokens go with token stacks. A
card whose day is past or full fills a later day.

A day runs from 10:00 PM to 10:00 PM Pacific. Day 1 ends on the evening of
Monday, January 4. `data/proven-sprint.json` holds the calendar, and
`just sprint days` prints it with today's counts. It assigns all 30,588 cards.
`just sprint plan` (see [Setup](#setup-before-sunday)) makes the exact lists,
and the daily review may swap days.

| Day | Ends   | Family                               | Mechanics that lead the day                                              | Cards that carry them | Cards |
| --: | ------ | ------------------------------------ | ------------------------------------------------------------------------ | --------------------: | ----: |
|   1 | Jan 4  | Creatures at large                   | defender, and creatures with no leading mechanic                         |                   217 |   600 |
|   2 | Jan 5  | Everyday combat                      | first strike, double strike, vigilance, menace, deathtouch, ascend       |                    24 |   800 |
|   3 | Jan 6  | Acting on the card                   | morph, disguise, manifest, suspend, foretell, plot, level up, the Licids |                   478 | 1,007 |
|   4 | Jan 7  | "Why can't I?"                       | hexproof, protection, ward, shroud, split second, cards that say "can't" |                   393 | 1,007 |
|   5 | Jan 8  | Targets and removal                  | fight, strive, heroic, valiant, radiance, then "destroy"                 |                   229 | 1,007 |
|   6 | Jan 9  | Optional choices                     | extort, exploit, soulbond, imprint, champion, then "sacrifice"           |                   147 | 1,007 |
|   7 | Jan 10 | Stacks of tokens                     | populate, squad, embalm, encore, myriad, fabricate, Roles                |                   211 | 1,007 |
|   8 | Jan 11 | Dungeons, Attractions and commanders | venture, Attractions, stickers, Backgrounds, partner, lieutenant         |                   317 | 1,007 |
|   9 | Jan 12 | Counters                             | proliferate, adapt, monstrosity, persist, undying, modular, graft        |                   422 | 1,007 |
|  10 | Jan 13 | Attack rewards                       | exalted, battle cry, melee, annihilator, raid, boast, exert, mentor      |                   304 | 1,007 |
|  11 | Jan 14 | Evasion                              | fear, shadow, landwalk, flanking, bushido, banding, then flying          |                   232 | 1,007 |
|  12 | Jan 15 | Poison and shrinking                 | infect, toxic, wither, corrupted, blight, then lifelink and reach        |                   125 | 1,007 |
|  13 | Jan 16 | Equipment and Auras                  | equip, bestow, reconfigure, living weapon, umbra armor                   |                   569 | 1,007 |
|  14 | Jan 17 | Vehicles, Mounts and Spacecraft      | crew, saddle, station, exhaust, max speed, prototype                     |                   332 | 1,007 |
|  15 | Jan 18 | Treasure, Food and Clues             | treasure, food, investigate, incubate, amass, bargain                    |                   697 | 1,007 |
|  16 | Jan 19 | Casting from the graveyard           | flashback, escape, disturb, unearth, aftermath, dredge, scavenge         |                   431 | 1,007 |
|  17 | Jan 20 | What the graveyard counts            | threshold, delirium, descend, morbid, mill, delve, revolt                |                   745 | 1,006 |
|  18 | Jan 21 | Paying more                          | kicker, buyback, overload, spree, replicate, casualty, gift, splice      |                   476 | 1,006 |
|  19 | Jan 22 | Paying differently                   | convoke, improvise, affinity, evoke, dash, emerge, ninjutsu, converge    |                   535 | 1,006 |
|  20 | Jan 23 | Free and repeated spells             | cascade, discover, storm, rebound, madness, miracle, prowess, magecraft  |                   374 | 1,006 |
|  21 | Jan 24 | Library work                         | scry, surveil, clash, explore, learn, connive                            |                   689 | 1,006 |
|  22 | Jan 25 | Two faces and Sagas                  | transform, day and night, meld, craft, prepared, mutate                  |                   414 | 1,006 |
|  23 | Jan 26 | Cycling and the hand                 | cycling and its variants, channel, transmute, forecast, bloodrush        |                   447 | 1,006 |
|  24 | Jan 27 | Time on the battlefield              | cumulative upkeep, echo, fading, vanishing, phasing, regenerate          |                   390 | 1,006 |
|  25 | Jan 28 | Lands                                | landfall, domain, awaken, earthbend                                      |                   270 | 1,006 |
|  26 | Jan 29 | Votes and politics                   | goad, votes, tempting offer, join forces, parley, detain                 |                   164 | 1,006 |
|  27 | Jan 30 | Bending and guest worlds             | airbend, waterbend, firebending, warp, web-slinging, power-up            |                   202 | 1,006 |
|  28 | Jan 31 | Counting the board                   | metalcraft, constellation, coven, enrage, behold, changeling             |                   272 | 1,006 |
|  29 | Feb 1  | Surprise                             | flash, and the timing of what you cast in another player's turn          |                   426 | 1,006 |
|  30 | Feb 2  | Taking, copying and swapping         | control changes, exchange, fuse, soulshift, ingest                       |                    50 | 1,006 |
|  31 | Feb 3  | What is left                         | doubling, planar cards, and whatever slipped                             |                   109 | 1,006 |

Days 1 and 2 are smaller, and their mechanics need little new design. That
leaves room to learn how the routine works, and to design the families that
follow. Days 3 to 7 build the pieces that every later day uses: acting by
clicking the card, showing why something is refused, targeting, defaults, and
stacks of tokens. Day 8 brings the first large showpieces, Attractions and
stickers. Days 29 to 31 introduce few mechanics on purpose, so that interface
work that slips has a place to land before the end.

### What a day looks like

Three days are in work at once, so that nobody waits for a design:

| Two days before                    | The day before                                                                                | The day itself                                    |
| ---------------------------------- | --------------------------------------------------------------------------------------------- | ------------------------------------------------- |
| An Opus session designs the family | Sonnet sessions build the vocabulary, prompts, effects and sounds, and the critic judges them | Sonnet sessions read and settle about 1,000 cards |

The first design is made on day 1, for day 3. The interface work of days 1 and 2
is therefore designed on day 1 and lands by day 3, after their cards.

From day 3 on, a card therefore meets finished vocabulary and a finished
interface, and the session that reads it can judge the card instead of building
around a gap.

### Depth by risk

Every card is read. How much more it gets depends on its risk, which
`just sprint plan` computes, so that no session argues about it:

| Level        | Which cards                                                                                                                                                                                       | What they get                                                                                      |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| **Deep**     | an oracle never confirmed the card, it asks for a choice no other card asks for, its mechanic occurs on fewer than 10 cards, or its vocabulary appears in three or more entries of `docs/bugs.md` | its own scenarios for the risky cases, every ruling checked, its moments looked at from both seats |
| **Standard** | any other card with a choice, a trigger or a replacement effect                                                                                                                                   | read against the Oracle text, the rulings and the [questions](#reading-a-card)                     |
| **Plain**    | cards whose generated text equals the Oracle text and that use only vocabulary the sprint has already checked                                                                                     | one read of the definition beside the Oracle text, many cards at a time                            |

When a day runs short, cards move down a level, but every card is still read.
The interface half of the budget is the last thing to be cut.

## Interface quality

### The problem to avoid

Calming Licid shows a button above Pass, "{W} End this effect (Calming Licid)",
for the rest of the game. No check fails. The button is reachable, large enough
and in the right language. It is there because `Priority::reword`
(`engine/crates/vellum_view/src/prompt/pick/priority.rs`) turns each payment
that belongs to no card into a button, and the ticket asked for a card that
works.

The sprint's standard is not "it can be played". It is "a player who has never
seen this card knows what happened, what they can do and why, without reading".

### Principles

01. **Act on the object.** An action belongs to a card, a player or a pile, and
    the player acts by clicking it. The area above Pass holds only what ends the
    decision, such as Pass, Submit and Cancel. No action of one card ever stands
    there.
02. **Words come last.** To tell the player something, try these in order and
    stop at the first that works: position, motion, light or outline, sound,
    icon, number, a word on the object, a sentence. A ticket that adds a word
    says why the earlier ones failed. Card names, rules text and Arena's own
    wording are exempt.
03. **Show the cause.** Each change on the table starts visibly at what caused
    it. Each refusal points at what forbids it.
04. **Decide what is obvious.** Vellum decides silently when every other option
    is the same or worse and deciding reveals nothing. Otherwise it asks with
    the best option selected, so that one press confirms it. Every silent
    decision can be taken back by the player with Full Control, like the
    automatic trigger and replacement orders today.
05. **Keep the table quiet.** Information has three levels: the table shows that
    something is special, hovering or a long press shows what, and a browser or
    the inspector shows everything. A new mechanic starts at the deepest level
    that works.
06. **Save presses.** Repeated identical choices can be answered once for all of
    them. The last way a player paid or answered is offered first. Every
    frequent action has a key.
07. **Effects explain, then get out of the way.** An effect never delays the
    next input, never hides a card that is being chosen, and grows with how rare
    and important the event is. A mechanic that fires each turn is subtle, and
    one that decides games may fill the table.
08. **The phone is not a smaller desktop.** Everything pressed is at least 40 by
    40 points. A group that can't keep that size becomes one target that opens a
    browser, as `client/AGENTS.md` describes. Text is never cut off or shrunk.
09. **It must read without the extras.** With Baseline graphics, no sound or
    reduced effects, the game must still be clear.
10. **Every seat sees it.** An opponent sees what was done and by whom, and in
    games of three or more, which opponent was meant.

Where the recordings show how Arena does something, its flow, order and wording
hold. An added sound, outline, light or shortcut is allowed when it leaves that
flow alone. Where Arena shows nothing, the designer decides, and the result is
recorded under "Not seen in Arena" in `data/ui-conventions.json`. If a design
would contradict Arena, the worker builds Arena's way and lists the idea in the
Sunday gallery, where the owner can say yes.

The closed Proven epics already hold Arena research for many mechanics: which
recording shows the mechanic, at which second, and what happens in which order.
A designer starts there, with `ignite ticket search "<mechanic> Arena"`, before
searching the recordings with the `arena-video` skill.

### A record for each mechanic

Each mechanic gets a file, `data/client/mechanics/<name>.json`. One file each
keeps parallel tickets from editing the same list. It names:

- the **level** of its presentation (below);
- the **icon** or mark on the card, and when it shows;
- where the player **acts**, and what a click does;
- the **prompt** it uses, and the default it selects;
- the **effect** (`data/client/effects/`) and **sound** for each event;
- what it does when it is **refused**, and which object it points at;
- what Vellum decides **silently**, and the reason nothing is lost;
- the Arena recording it follows, or "not seen".

| Level         | For                                                                                                          | Has                                                                                             |
| ------------- | ------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------- |
| **Signature** | mechanics that are events in themselves: Attractions, stickers, dungeons, meld, storm, voting, day and night | a prompt, animation, light, particles and sound of its own                                      |
| **Family**    | mechanics that vary one idea: casting from the graveyard, paying more, growing with counters                 | the family's shared animation and prompt, with its own icon, color and sound variant            |
| **Quiet**     | abilities that matter only at one moment: reach, menace, defender                                            | an icon, and a short reaction at that moment, such as a flash of the icon when it stops a block |

About 60 mechanics should be Signature. Every mechanic has at least an icon, a
reaction and a sound. A check compares the mechanics in the card data with the
records and lists those without one. That list may only shrink, and it is empty
on day 31.

### Worked examples

These show the kind of result that is wanted. The designers may find something
better.

**Licids.** While the Licid is an Aura that its controller could pay to end, the
Licid itself has the same glow as any card with an ability to activate. Clicking
it pays {W}, and it lifts off the creature and turns back. The offer never stops
the game by itself. The same rule removes every other payment without a card: a
payment to stop a delayed trigger and life paid for mana both move to the object
that offers them.

**Teferi, Time Raveler.** Today a refused click plays a sound, opens the
inspector with "Sorcery speed: Teferi, Time Raveler" and puts a notice under
Teferi. It should instead play a short, dull sound, give Teferi a red outline
that pulses once, and let the clicked card rise and drop back into the hand. The
sentence stays in the inspector for a player who looks for it. The engine
already names the permanent for timing, "can't attack" and "can't block". Day 4
extends `Refusal` (`engine/crates/vellum_kernel/src/decision.rs`) to abilities
on the battlefield, casting from other zones, and every permanent that forbids
or taxes an action.

**Attractions.** Opening one should feel like a fairground opening: the card
drops from its deck, stands up and its six numbers light one by one. The die to
visit rolls across the table where all players see it. The matching number
lights on each Attraction, and those that match open one after the other. A
prize flies to its winner. Today there is a pile, an inspector row and a flight,
without a sound for the Attraction deck.

**Stickers.** The sheet opens as a sheet. The player peels a sticker and drops
it on the card, and tickets are paid by tearing them off a strip. The sticker
then stays visible on the card on the table, where today an art sticker is only
a line of text. A name sticker changes the name on the card where the player
would look for it.

**Token stacks.** A stack is one object with a count. Clicking it takes one,
holding or dragging takes more, and the count splits visibly into the taken and
the remaining. One prompt for "how many?" replaces the ways that exist today.

### How a design is judged

Automated checks still guard what can be measured: 24 frame checks over 10
desktop and 5 phone windows, two of them also in Japanese and with text at 150%.
The setup adds two. One fails when a card's action stands beside Pass. The other
counts the words each prompt shows apart from card names and rules text, and
reports the change with every landing.

None of them can say whether a design is good. The **critic** can: a new Opus
session for each family, which gets films and pictures of each new prompt, state
and effect, from both seats, on a desktop and a phone in portrait, with the
matching clip of Arena if there is one. It gets no code, no ticket and no
description of the intent. It first writes what it believes happened and what it
could do. Then it scores each line pass, note or fail:

1. It understood the event and its cause without reading.
2. The player decides only what matters, and the selected default is right.
3. No control is on screen when it isn't useful.
4. Everything can be reached and pressed, in every window.
5. All text is legible and complete, and none could be removed.
6. Motion is readable, has one focus, and ends when the player needs the table.
7. Effects and sound fit the event's importance.
8. It looks and sounds like Vellum, and like its family.

A fail goes back to the builder with the critic's words. After two rounds the
better version lands, the failed line becomes a repair ticket, and the Sunday
gallery shows it. A new critic judges each round, because one that remembers its
own advice approves it.

### Sounds and effects

Visuals are procedural: shaders, particles, light and motion in
`client/crates/kit_fx/` and `client/crates/vellum_render/`. Sounds come from the
staged CC0 packs through `just audio`. Before the sprint, one setup ticket adds
packs where the present 49 sounds are thin, and builds a palette: about 40 base
sounds by material and gesture (paper, metal, water, bell, crowd, dice), which a
mechanic's record layers and pitches. That keeps 338 mechanics distinct without
338 unrelated sounds.

## Rules correctness

### Why the bugs shipped

`docs/bugs.md` was read as a whole for this plan. The counts come from keyword
rules and are good to about a third either way.

| What went wrong                                        | About | What would have stopped it                   |
| ------------------------------------------------------ | ----: | -------------------------------------------- |
| An action was offered that couldn't be paid, or hidden |   276 | comparing with a slow, simple payment solver |
| A wrong choice, order or legality                      |   210 | a generated scenario, XMage or Forge         |
| Copies, faces, face-down and merged cards              |   166 | a type or lint on which face is read         |
| Information about something that has left              |   143 | one way to read it, and no other             |
| Replacement and prevention effects                     |   122 | a scenario with two of them                  |
| Triggers that fired twice, late or never               |   103 | a scenario, and the static card check        |
| Stacks of identical tokens                             |   100 | playing the same game without stacks         |
| Three or more players, or one who has left             |    90 | playing the same scenario with more seats    |
| Limits, hangs and slowness                             |    79 | an assertion in random games                 |
| Values that were out of date                           |    77 | an assertion in random games                 |
| The definition itself was wrong                        |    61 | comparing with the Oracle text               |

Three findings shape the plan:

- **Only about 4% were wrong definitions.** Most were interactions in the engine
  that a card happened to reveal. Reading definitions is necessary, but it is
  not where most bugs are.
- **Most guards are one example.** About half of the entries were closed with a
  scenario or test, and only about one in six with a type, lint, card check or
  invariant that covers the class. A test for the card that failed leaves the
  next card free to fail the same way. Token stacks, departed sources and games
  of three or more each came back several times after a guard was added.
- **No entry mentions teams.** That is more likely untested than correct. The
  epic for team games, which is in work outside the sprint, brings Two-Headed
  Giant. The sprint then runs its cards in it.

### Five changes that remove whole classes

Each is one Opus ticket, or a short chain, in the first two weeks:

1. **The count can't be forgotten.** Code that walks over objects gets each with
   its number of tokens, and must say "each token" or "one of them". Clippy
   refuses the bare walk where stacks can occur. This is the most frequent
   repeat, so it lands before day 7, with the rest of the audit under "Token
   stacks" below.
2. **One way to read what has left.** A single accessor returns an object as it
   is, or as it last was, with its controller and owner. Clippy refuses the
   direct reads.
3. **One table of what a clause may refer to.** The static card check
   (`CardDef::check()`, `engine/crates/vellum_card/src/check.rs`) and the
   interpreter each keep their own idea of which player, object or amount "that
   player" or "it" is bound to. Both should read one table.
4. **Nothing is skipped when an effect is examined.** Code that searches a
   definition for its players, targets or amounts goes through one exhaustive
   walk, so that a new instruction can't be left out of a hand-kept list. It
   uses `macro_rules!` or a `const fn`, because the repository has no procedural
   macros.
5. **More seats by default.** A card whose text mentions opponents, "each
   player", attacked players or control gets its generated scenarios with three
   seats as well as two, and with two teams once team games land. Three places
   in `engine/crates/vellum_cards/src/derive/` do this today.

### Token stacks

In a large game, one slot can hold many identical tokens. A wrong count is only
one of the ways that goes wrong. Of the 102 bugs with stacks so far, many came
from code that changed a whole stack where the rules mean one token, or that
lost something when a token left its stack. The present check compares games
with and without stacks, but only for a scenario that makes a stack itself, and
few do. So the owner asked for an audit of all of it.

**The cards are audited by playing them in pairs.** A paired game takes a card's
scenario and puts three alike tokens in place of one permanent, once in a shared
slot and once in a slot each. It then plays both games with the same random
choices and stops at the first difference in what a player is offered or sees. A
prototype played 790 cards, chosen evenly from all of them. 41 differed, and by
their rules text at least 21 of those are bugs. "Sacrifice another creature",
for example, isn't offered when the other creature is a twin in the same stack.
On that sample, several hundred cards have a bug of this kind today, from
perhaps twenty causes.

**The code is audited by making the safe thing the default.** About 160 calls in
the rules engine take tokens off a stack by hand, each because someone
remembered. Four rules replace that:

1. Code that counts says which tokens it counts (the first change above).
2. A player's answer names one token. The engine takes it off its stack in the
   two places that every answer goes through, before any rule reads it.
3. An effect, event or ability acts on one token at a time, unless a list says
   that it may act on a whole stack. Today the lists name the exceptions, so
   whatever nobody added is wrong. A list that is short of an entry then costs
   speed and not correctness.
4. A token that leaves its stack takes a copy of everything. The code that parts
   them names every field of the game's state, and doesn't compile when a new
   one is missing.

Once these rules have landed, one run plays all 31,600 cards in pairs, about 35
hours of CPU on the fleet's machines. Its differences are sorted by cause, so
that each cause is fixed once and not again by every batch that meets it. The
cards that still differ then stand in a list,
`data/token-stack-differences.txt`, which only gets shorter, and the card check
plays every other card in pairs from then on.

Until that run is done, each batch plays its own cards in pairs
(`just card pairs`), and a card that differs is not done. Random four-player
games are played in pairs each night for what one card alone doesn't show. Such
a game ends without a difference where a random pick parts the two games' random
numbers, and where an order that follows slots does: combat damage that differs
alone or follows a damage division.

### The question after each bug

A repair closes only when its ticket answers four questions, and the entry in
`docs/bugs.md` records the last:

1. Which class of the table above is it?
2. Which existing check looked at this code, and why did it pass?
3. Which other cards or code can have the same fault? Search and fix those too.
4. What now stops the class: a type, a rule of the card check, a lint, a
   generated scenario or an assertion? If only an example test was possible,
   why?

The daily review counts bugs by class. The third bug of one class in the sprint
starts a ticket for a guard over the whole class, ahead of other rules work.

### Reading a card

Reading with edge cases in mind has found many bugs, so each batch does it the
same way. The session compares the definition with the Oracle text clause by
clause, then the rulings, then asks:

- What if the source, the target or its controller has left?
- What if the object is one token of a stack? Does "another" include its twins?
- What if the object is a copy, face down, or has another face?
- What if there are three players, two teams, or a player who has left? Whom
  does "they" mean?
- What if controller and owner differ?
- What if there are none, one or two of these? What if X is 0?
- What if the player declines, or can't do all of it?
- What if a replacement effect changes the event? What if two do?
- When does it end, and what remembers it?
- Who may see this information?

A doubt becomes a scenario, not an argument. Most cards need none.

### Oracles

- **Exporter gaps.** 1,496 cards lack a full confirmation by XMage or Forge,
  often because Vellum can't yet translate the scenario for them
  (`data/oracle-exporter-gaps.json`). Each day takes the gap that blocks the
  most of its cards. A gap closed once serves every later card.
- **XMage's tests** are already translated into scenarios (`data/xmage-tests/`).
  Each day extends that to its mechanics.
- **Forge's tests** are under the GPL. A worker may read them for ideas about
  which case to try, and then writes the scenario from the Comprehensive Rules
  and the card. No code, names, comments or structure may be copied.
- **Neither oracle plays shared team turns.** Rulings, the examples in the rules
  and random games with checked invariants stand in for them there.

## Code quality

Each family has one ticket, before its cards are read, that makes its vocabulary
smaller:

- **One spelling for each idea.** `just sprint spellings` groups the cards of a
  family by Oracle clause, with names and numbers removed, and lists the
  different definitions that say the same clause. More than one is a duplicate.
  The ticket keeps the clearest, rewrites the others with a script and deletes
  what is unused.
- **Close to the English.** A definition should read in the order and terms of
  the card's text. Where it can't, the vocabulary is missing a word. The
  allowlist of cards whose generated text differs from the Oracle text
  (`data/card-text-allowlist.json`) has 2,635 entries for wording alone. It is
  the list of places to start.
- **General over special.** An entry that one card uses is a sign that a more
  general one is missing.
- **Fewer lines.** The daily review reports the lines added and removed in
  `engine/cards/`, `vellum_card` and the client. New effects and tests add
  lines. The card definitions and their vocabulary must end the sprint shorter.

A rewrite must not change behavior: the scenarios of every card it touches pass
before and after, and the pinned decisions of the AI stay as they are.

A change to the kernel runs `just count-gate`, and a change to drawing runs
`just client gate`. The usual limits apply. The sprint files no work whose aim
is speed.

## Removing the provisional line

A card batch deletes the `// Provisional` line of each of its cards when it
lands. A fault that the batch couldn't fix is a ticket by then.

The line is more than a note today. Two checks read it, and would fail if 30,588
lines simply disappeared:

- `card-scenarios` fails a card whose scenarios miss possible mistakes, unless
  its line says `proof`. That affects 11,960 cards. After the change, it also
  passes a card that `data/unproven-cards.txt` names, which
  `just set debt --write-unproven` fills. Whoever proves a card deletes its
  name. A card outside the list, such as a new one, must prove itself as today.
  Nothing is lost, because the check works the gaps out afresh each time it
  runs.
- The interface corpus (`tools/src/vellum_tools/client/corpus.py`) is decided by
  `data/client/corpus.txt` alone, not by the line. Expecting recordings of every
  finished card would make each run far too expensive: about six recordings for
  each of 30,000 cards. A card is in the corpus because the file names it, which
  happens when it shows a new kind of prompt, state or effect. All other cards
  are sampled at night, one in eight.

Both changes land before the first batch does. On day 31 a last ticket confirms
that no line is left, and removes the tools that write it
(`tools/src/vellum_tools/provisional.py`, `just set check --mark`). Sets that
come later land finished, by the standard of this document, and the `set-epic`
skill stops filing a separate Proven epic.

## Tickets

### Structure

- **The sprint's epic**, "Proven Sprint", carries the labels that keep it in the
  cloud and on the two accounts, `sprint:proven`, and the shared rules as design
  sections: the interface principles, the critic's questions, the reading
  questions and the four questions after a bug. Tickets name the sections they
  need with `design:` labels, so no ticket repeats them.
- **One child epic for shared work**: the setup, the five changes and the
  oracles.
- **One child epic for each day**, filed two days ahead. Its design section
  holds the day's card lists by batch and the family's design.
- **One scheduled ticket**, the steward, whose copy runs once a day. A scheduled
  ticket has no parent, so it carries the sprint's labels itself.

Later days are not filed early. A list of 31 days made now would be wrong by the
second week, and thousands of parked tickets are what this plan replaces.

`just sprint plan` writes these tickets as a file for `ignite ticket batch`:

- `--start --batch <file>` writes the sprint's epic, the shared work, the
  steward, its extra run on Monday and days 1 to 3. It parks all but what
  [the first night](#starting-without-a-trial) runs, and the steward opens the
  rest. What runs on the first night is deferred to 10:00 PM, when the sprint
  starts. Day 1's three open batches wait for no vocabulary. The steward's
  copies fall due at the time of day the file is filed, so file it on Sunday at
  8:00 PM.
- `<day> --batch <file>` writes a later day. A day that has an epic takes no
  more cards, and a card that an open day lists stays there.
- A day's design holds its own copy of the shared sections, because a `design:`
  label names a section of a ticket's immediate parent. It holds each batch's
  card list too.
- The close waits for the design, the vocabulary and the batches. The designer
  adds the judge, which is filed later.
- Oracle gaps and coverage have no kind of their own, so the command files no
  ticket for them.

### Kinds of ticket

| Kind                             | Tier                                            | Waits for        | Done when                                                                                                             |
| -------------------------------- | ----------------------------------------------- | ---------------- | --------------------------------------------------------------------------------------------------------------------- |
| **Design** a family              | `tier:high`                                     | nothing          | every mechanic has a complete record and level, and the build tickets are filed with their files named                |
| **Vocabulary** of a family       | `tier:light`, or `tier:high` for a complex rule | nothing          | each clause has one spelling, and the cards that used others are rewritten                                            |
| **Build** one to three mechanics | `tier:light`                                    | design           | the prompts, effects, sounds and refusals work from both seats, on desktop and phone, and have a story or spec moment |
| **Judge** a family               | `tier:high`                                     | its builds       | each mechanic passed, or has a repair ticket after two rounds                                                         |
| **Card batch**, about 50 cards   | `tier:light`                                    | vocabulary       | each card is read at its level, its line is gone, and each fault is fixed or filed                                    |
| **Guard** for a class of bugs    | `tier:high`                                     | nothing          | the past bugs of the class would now fail the guard                                                                   |
| **Repair**                       | as `docs/ticket-tiers.md` says                  | nothing          | the four questions are answered                                                                                       |
| **Close the day**                | `tier:light`                                    | all of the above | the day's numbers are recorded, and what slipped has moved to a named day                                             |

On these accounts `tier:light` runs Sonnet 5.6 and `tier:high` runs Opus 5.6.
The design, judge and guard tickets carry the label `operator-tier`, because the
owner chose Opus for that work.

Card batches wait only for the vocabulary, so all 20 of a day can run at once.
They don't wait for the interface, because a batch reports a fault in a shared
prompt and never fixes it.

### Rules for every ticket

- A worker fixes what is in its own files. It files everything else as a repair
  under the same day, after searching the open tickets for the same cause. One
  cause is one ticket, however many cards show it.
- Repairs come before new cards, and the interface comes before rules when both
  wait for a session.
- No ticket waits for a person. A choice the plan doesn't settle is made, and
  recorded on the ticket.
- A batch runs `just set check` over all its cards at once. Random games, all
  windows and long oracle runs stay with the nightly checks.
- When a ticket has used twice its expected cost, the worker lands what works
  and files the rest.

## Learning each day

The **steward** is a scheduled ticket on Sonnet that runs at 8:00 PM, two hours
before the day ends. It writes no code. It:

1. **Measures** the day: cards reached, dollars and percent of the week by
   account, dollars by kind of work, landings refused or reverted, bugs by
   class, critic scores by line, words per prompt, and lines added and removed.
2. **Asks** what went badly, what was done twice, which instruction was
   misunderstood and which class of bug came back.
3. **Changes** at most three things, each with the number it should move and the
   day to look at it again. Next day it checks the earlier changes first and
   undoes those that didn't work.
4. **Files** the child epic of the day after next with `just sprint plan`, and
   moves what slipped.
5. **Rewrites** its one page of notes. It never appends, so that no two rules on
   it disagree.

| The steward may                                                                                             | The steward may not                                             |
| ----------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------- |
| change the size of batches, the split between kinds of work by up to 10 points a day, and the order of days | move the end date, or cut the interface below 40% of the budget |
| move cards between levels of depth, and file guards and repairs                                             | skip cards, or change what a finished card is                   |
| pull work forward when an account is behind its line                                                        | use another account, or change how the accounts are held        |
| stop new card batches while `staging` is blocked or repairs outnumber landings                              | switch off a check, or raise a performance limit                |

### The Sunday gallery

Each Sunday the steward's run, before `claude-b` resets, gives the owner one
page: a short film of each new prompt and effect of the week on desktop and
phone, beside its earlier state, then the week's numbers, the critic's failures,
and any idea that would contradict Arena. The first is on January 10. The films
are attached to the steward's ticket and are not committed to the repository.
What he answers becomes tickets that go ahead of the next day's work. Without an
answer the work goes on.

A wrong direction could last a week between galleries. The critic is the guard
against that. The steward also puts the week's first Signature mechanic at the
top of the page, since a style that spreads starts there.

## Setup before Sunday

This week builds tools and infrastructure only. No card is changed, no mechanic
is designed, and nothing of the sprint runs before Sunday, January 3 at 10:00
PM.

The setup tickets are ordinary work. They carry none of the sprint's labels,
except the one ticket that tests them, and any account may take them.

| What                                                                                   | Where                                                                                                 | Needed by  | If it is late                                                        |
| -------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- | ---------- | -------------------------------------------------------------------- |
| Reserve an account for a label, and pass the label to regressions the sprint caused    | `ignite/crates/ignite_hub/src/routes/dispatch_pins.rs` and the provider settings                      | Sunday     | share 0 and a `provider:` label on each ticket                       |
| Pace an account along an even line                                                     | the usage holds in Ignite's hub                                                                       | Sunday     | the steward raises each account's stop percentage by 14 points a day |
| `just sprint plan` and `report`                                                        | `tools/src/vellum_tools/sprint/`                                                                      | Sunday     | the sprint can't start                                               |
| Let `card-scenarios` and the corpus work without the provisional line                  | `tools/src/vellum_tools/ignite/card_scenarios.py`, `client/corpus.py`                                 | Sunday     | batches read cards, and their lines go later                         |
| A `proven` skill with the steps for each kind of ticket, and the critic's instructions | `.agents/skills/`                                                                                     | Sunday     | the sprint can't start                                               |
| Record which account each cloud session's cost belongs to                              | Ignite's cloud usage and `efficiency/`                                                                | day 1      | only percentages by account                                          |
| Mechanic records, and the check that lists missing ones                                | `data/client/mechanics/`, `ignite/checks/client.toml`                                                 | day 1      | the first designs wait                                               |
| Payments act on their object, and a check refuses a card's action beside Pass          | `engine/crates/vellum_view/src/prompt/pick/priority.rs`, `client/crates/kit_probe/src/agent/fault.rs` | day 3      | the Licids move to a later day                                       |
| Count the words of each prompt                                                         | beside the frame checks                                                                               | day 3      | no numbers for the first families                                    |
| More CC0 sound packs, and the sound palette                                            | `just audio`, `data/audio/`                                                                           | day 3      | the present sounds                                                   |
| `just sprint spellings`                                                                | `tools/src/vellum_tools/sprint/`                                                                      | day 3      | the vocabulary tickets search by hand                                |
| Tokens carry their count (the first of the five changes)                               | `vellum_kernel`, `engine/clippy.toml`                                                                 | day 7      | the token family swaps with a later day                              |
| Paired games, and the other three rules for token stacks                               | `engine/crates/vellum_scenario/src/run/`, `engine/crates/vellum_rules/src/`                           | day 7      | the token family swaps with a later day                              |
| The run over all cards in pairs                                                        | the fleet's machines                                                                                  | day 7      | each batch plays its own cards in pairs                              |
| `just sprint gallery`                                                                  | `tools/src/vellum_tools/sprint/`                                                                      | January 10 | the steward attaches the films by hand                               |

A change to Ignite lands alone, so its three rows are three tickets. Each tool
is tested without touching a card: `just sprint plan` prints the lists of days 1
to 3 and changes nothing, and the two checks are run on a tree whose provisional
lines were removed and then thrown away.

`claude-c` is shared with other work until Sunday, so its week may be partly or
wholly used by then. Its next week starts on Thursday, January 7 at 7:00 AM.
Days 1 to 3 are therefore planned to fit `claude-b` alone, about $340 a day, and
whatever `claude-c` still has is extra.

### Starting without a trial

The first days answer what a trial would have: what a card costs, whether the
instructions are understood, and whether the critic is strict enough.

- **Sunday, 10:00 PM.** Three card batches start, one for each level of depth,
  with about 150 cards together. The designs for day 3 start beside them.
  Nothing else runs.
- **Monday, 6:00 AM.** The steward makes an extra run. It compares the three
  batches with the numbers below, corrects the instructions and the size of a
  batch, and releases the other 450 cards of day 1.
- **Day 2** takes 800 cards with the corrected routine.
- **Day 3** is the first full day, and the first family that goes through
  design, build, critic and cards. The steward checks the interface numbers that
  evening.

| Expected                                                    | If not                                            |
| ----------------------------------------------------------- | ------------------------------------------------- |
| A card costs at most $0.15 to read and settle               | larger batches, and more cards at the Plain level |
| No landing is refused because of what the instructions said | the skill is corrected before more batches start  |
| A mechanic costs at most $25 from design to critic          | fewer Signature mechanics                         |
| The critic fails something that the automated checks passed | its instructions are too kind, and are rewritten  |

If the first batches go badly, days 1 and 2 are spent on repairing the routine.
Their 1,400 cards are then spread over the other 29 days, about 50 more a day,
which is one more batch.

## How we will know it worked

| Measure                                            | December 31 | February 3                    |
| -------------------------------------------------- | ----------: | ----------------------------- |
| Cards with a `// Provisional` line                 |      30,588 | 0                             |
| Mechanics in the card data with a complete record  |           0 | all, about 338                |
| Card actions that stand beside Pass                |     3 kinds | 0, from day 3                 |
| Refusals that point at the object responsible      |     3 kinds | every one that has an object  |
| Words on each prompt                               | not counted | lower every week              |
| Cards without full confirmation by an oracle       |       1,496 | under 500                     |
| Differences in wording from the Oracle text        |       2,635 | under 1,300                   |
| Cards that play differently with a stack of tokens |   41 of 790 | 0                             |
| Bugs whose fix guards the class, not the example   |      1 in 6 | 1 in 2, for the sprint's bugs |
| Lines of card definitions and vocabulary           | not counted | fewer than on day 1           |
| AI and client speed                                |  the limits | within the same limits        |
| Quota used each day, by account                    |   0% to 86% | 12% to 16%                    |

## Risks

- **The budget is a guess for `claude-c`.** Its size is assumed to be half of
  `claude-b`'s, from two days of data. If it is much smaller, a day has about
  $400, and depth gives way as decided.
- **Nothing was tried first.** A flaw in the routine reaches real cards. The
  three batches of Sunday night limit it to about 150 cards, and the owner's
  first gallery comes after about 6,400.
- **Sonnet writes interfaces that work but aren't beautiful.** The design is
  therefore complete before Sonnet starts, with the feel, timing and sound
  decided, and the critic doesn't know who built it. If the critic fails more
  than a third of the builds in the first week, the steward moves money from
  card batches to design.
- **Effects pile up.** 338 mechanics with effects can make a noisy game. The
  critic's sixth and seventh lines and the Quiet level hold this back. The
  Sunday gallery also shows one ordinary full game turn, where the noise would
  show.
- **Landings collide.** Twenty batches a day edit different files, but the
  vocabulary and shared prompts are edited by all. Those tickets run the day
  before, one for each family.
- **A removed line hides a weak card.** This follows from the decision that a
  line goes once the sprint has reached the card. The tickets, the nightly
  report of scenario gaps and the levels of depth are what remains.

## Choices made while writing this plan

The owner didn't decide these. Each is a default that he can change at any time:

- The interface gets half of each day's budget.
- A card goes with its rarest mechanic, and the calendar has the 31 families
  above.
- Mechanics have three levels of presentation, with about 60 at the top.
- Work on a family starts two days before its cards.
- The steward runs on Sonnet, because Opus is kept for design, complex engine
  work and the critic.
- The machinery behind the provisional line is removed at the end, and later
  sets land finished.
- Days 1 and 2 are smaller, and take the place of a trial.
- Setup tickets may run on any account.
