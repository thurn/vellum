# Engine Architecture

*How Vellum's rules engine is built for search. Decided 2026-11-04 on the
evidence in [rules-engine-research.md](rules-engine-research.md); measured the
way [benchmarking.md](benchmarking.md) describes.*

This is the design of the Rust rules engine and of the boundaries that search
and the desktop UI build on. It is not an implementation plan: milestone plans
are epics in tickets, written against this document. It was written when the
target was cube draft, and the project has since moved to fixed decklists, so
some examples and comments name cards from the earlier target. Milestone 1 built
the engine, the game UI and the first AI opponents for a mirror match of the
deck in `docs/sample-decks/2025-11-18-17lands-cb8d5d5f-wu-control.txt`, a mythic
drafter's WU Control deck from the cube's Arena run. It built the structures
described here, but only the mechanics its cards use. More decks come in later
milestones. The twenty-two decisions it rests on are marked **D1** to **D22**
where they apply and listed again in the first appendix. On 2026-11-10 the
structure was rebuilt so that it would hold every Magic card (Project 50k): a
kernel crate that owns the state, card behavior as effect data, set crates and a
card store for the whole pool. The decisions of that rebuild are marked **K1**
to **K29** and listed in the second appendix, with the measurements behind them.
Three epics followed it. The rules keystones epic built 24 cards chosen because
each forces rules machinery that would be expensive to retrofit (layers,
replacement, copies, costs, identity, the decision protocol); its decisions are
**R1** to **R16**. Part II of Project 50k built 29 more keystones that break the
engine's assumptions about the shape of a game, a turn, a cast, combat and a
card, and changed the engine's structure and the card workflow so that both hold
at 50,000 cards; its decisions are **P1** to **P16**. A fourth epic, the Phase
bridge, widened the vocabulary so that a translator of another project's card
parse can express most of the card store; its decisions are **B1** to **B14**.
All three sets are in the third appendix, with the keystone cards and the
measurements behind them.

## 1. Goals

- **Exact rules for one card pool.** The main decks and sideboards of the decks
  V1 supports, kept in `docs/sample-decks/`. Two-player Constructed uses main
  decks of at least 60 cards, sideboards of up to 15 and public registered
  decklists (**D19**, §19.2). It offers Best of 1 and Best of 3. Cards must also
  be correct in games of up to six players, such as Commander. Nothing is
  approximated inside the engine.

- **Search throughput.** The targets, in the `search` build (§18),
  single-threaded on a Super core, with caches hot, measured on the rollout
  benchmark (§18, **D16**):

  | Metric                                                    | Target                                 |
  | --------------------------------------------------------- | -------------------------------------- |
  | `size_of::<State>()`                                      | about 20 KiB, asserted at compile time |
  | Copy a state                                              | 170 ns or less                         |
  | One decision: `next` plus `apply`, averaged over rollouts | 1.5 µs or less                         |
  | The rollout policy's choice, per decision                 | 300 ns or less (**D21**)               |
  | Heap allocations on the hot path                          | 0                                      |
  | Decisions per turn under the search profile               | reported; about 8 expected (**D18**)   |
  | Games ending in `Stalled` under random play               | below 0.5%                             |

  Where the numbers come from:

  - **The workload** is rollouts as MCTS runs them: from mid-game positions
    between real cube decks, under the rollout policy (§19.1) and the search
    profile (§15). Random games stay for fuzzing and stall rates, but they
    undercount the decisions search pays for, because a random agent spends its
    fetchlands and instants at once.
  - **Per decision**, dirac costs 4.54 µs in its random games (its 2.7 µs figure
    is a single-transition microbenchmark), so 1.5 µs is about a third of dirac
    in play. The layout in §4 is designed around this budget.
  - **Decisions per turn** multiply it. Under exact stops, a policy that holds a
    fetchland or an instant faces 16 to 20 empty-stack priority passes a turn on
    top of about 5 real decisions. Smart stops (§15) bring a turn to about 8
    decisions, an estimate. At 1.8 µs per decision with the policy, a 24-turn
    game then costs about 350 µs, about 2,900 games per core-second; the
    machine-wide figure that follows is a consequence, not a target.
  - **The copy** target is what the hardware does: a hot 20 KiB copy measured
    167 ns on an M5 Max Super core, store-bandwidth bound at about 120 bytes per
    ns, and 12 KiB measured 110 ns. Rollouts copy once each, so the copy matters
    for tree nodes (§19.1), not for rollouts.

- **Hardware.** Apple M5 Max: 6 Super cores with 128 KiB of L1 data cache each,
  12 Performance cores with 64 KiB, 128-byte cache lines, 64 GiB of memory. A 20
  KiB state and its scratch buffers fit in L1 on either kind of core.

**Non-goals.** Hidden decklists, WebAssembly, parsing Oracle text (**P1**), any
mode that plays a different game from the real one, and the cards **P16** leaves
out: un-cards, Alchemy cards and cards that only matter during a draft. A module
may add such a mode or such cards without changing the engine
([Vellum modules](modules.md)).

**The rules surface the cube needed.** Written for the earlier cube target; the
supported decks' own list is drawn up once they are chosen. From the cube's card
list: the full stack with APNAP trigger ordering, replacement and prevention
effects, layers including a type-changing land (Yavimaya), copy effects
(Phyrexian Metamorph, Phantasmal Image, Thespian's Stage, Shifting Woodland,
Lutri, Fractured Identity), control change (Oko, Dack Fayden, Wishclaw Talisman,
Coveted Jewel), energy (Galvanic Discharge), poison (Etali, Primal Conqueror),
sagas (Urza's Saga, Fable of the Mirror-Breaker), vehicles and crew, equipment
and reconfigure, transforming double-faced cards, modal double-faced cards,
split and adventure cards, extra turns (Time Walk, Emrakul), emblems, storm
(Brain Freeze, Tendrils of Agony), delve, improvise, overload, evoke, flashback,
Phyrexian mana, day and night (Outland Liberator), opponent choices during
resolution (Karn, Scion of Urza), piles (Liliana of the Veil), face-down exile
(Memory Jar, Shelldock Isle), manifest dread (Abhorrent Oculus), coin flips
(Mana Crypt), and an alternative win condition (Jace, Wielder of Mysteries).
Absent, and so not designed for: votes. The monarch, the initiative and the
Undercity dungeon were built since, for the Legacy keystone cards (third
appendix). Controlling another player, game restarts, subgames, phasing, wishes,
companions, dredge and morph were built since, for the keystone cards (third
appendix). Poison counters, infect, wither, toxic, proliferate, ward, split
second, changing a target, the combat keywords, the alternative and additional
costs, the enters-and-dies and counter keywords, equipment and attack-time
keywords, face-down variants, day and night, the Ring, dice, battles and speed
were built after that, for the second set of keystone cards (third appendix).
Spectacle, surge, web-slinging, sneak, harmonize, cleave, riot, unleash,
ravenous, graft, amplify, tribute, afflict, rampage, melee, dethrone, training,
ingest, poisonous, provoke, decayed, enlist, extort, squad, conspire,
demonstrate, collect evidence, strive, heroic, battalion, expend, valiant, and
the revealed top of a library, game locks and combat damage assigned by
toughness were built after that, for the Phase bridge keystones (third
appendix).

## 2. Principles

01. **One exact engine** (**D2**). Speed comes from the representation and from
    restriction profiles (§15), smart stops above all, that offer fewer
    decisions during search. Every transition is rules-exact, so any line search
    finds is a legal line.
02. **The engine never calls the AI.** It is a state machine: `next` advances
    until it needs a choice or the game ends, `apply` consumes one choice, and
    the pending decision lives inside the state.
03. **The state is a flat `Copy` value** with fixed capacities and no heap
    (**D3**, **D4**). Everything static lives in shared read-only tables: one
    for the cube, and one built per game from the two decklists (**D20**).
04. **Data for interfaces and for behavior** (**D1**, **K1**). What the engine
    must inspect about an ability, and what the ability does, are typed effect
    data that one interpreter runs. A Rust function is the escape hatch for what
    the vocabulary cannot say.
05. **Decisions at the granularity of distinct consequences** (**D6**).
    Candidates that lead to the same game state are one candidate.
06. **Determinism.** A game is a pure function of the decks, the seed and the
    sequence of choices. No clocks, no global state, no randomly seeded hashing.
07. **The engine tracks who knows what** (**D9**). Agents, rollout policies and
    the UI see an Observation, a borrowed view that masks what the viewer does
    not know, never the state.
08. **Budgets with an honest outcome** (**D11**). Magic is Turing complete, so
    every loop has a bound, and running out is a distinct terminal.
09. **Correctness by black-box scenarios**, checked against XMage and Forge
    (**D13**).
10. **No `unsafe`.** The workspace denies it, and nothing here needs it: u8
    indices into fixed arrays bounds-check in a cycle the predictor hides.

## 3. The engine in one loop

```rust
pub fn next(s: &mut State, t: &GameTable, x: &mut Scratch, a: &mut dyn Answers) -> Step;
pub fn apply(s: &mut State, t: &GameTable, x: &mut Scratch, a: &mut dyn Answers, c: Choice);

pub enum Step { Decide(Decision), Over(Outcome) }
pub struct Choice(pub u8);
```

- `CardTable` is immutable, built once at startup from `vellum_cards`, and
  shared by every thread as a `&'static`.
- `GameTable` is built at game start from the two decklists (§6.4) and shared,
  read-only, by every thread searching that game. It holds the `CardTable`.
- `Scratch` is per-thread working memory: candidate buffers, the mana solver's
  arrays, the event buffer the UI reads, and a spare `State` used by
  transactional replay (§7.3). It is never copied with the state.
- `Answers` is where the choices asked while something resolves come from
  (§7.3). `Replay` answers from the choice record and pauses the resolution when
  the record runs out, for tree nodes and the UI; the rollout policy answers
  inline and never pauses.
- A rollout is the loop below. The search crate inlines it, so the "callback"
  shape costs nothing where it is the right shape:

```rust
let mut s = root; // State is Copy
loop {
    match next(&mut s, t, x, &mut policy) {
        Step::Over(outcome) => break outcome,
        Step::Decide(d) => {
            let c = policy.choose(Observation::new(&s, d.player), &d);
            apply(&mut s, t, x, &mut policy, c);
        }
    }
}
```

**A game inside a game.** Only `State<Large>` can suspend a game: a subgame (CR
730\) boxes the main game inside the state of a new one, and `next` and `apply`
act on the innermost game. When it ends, the engine takes the main game back and
gives the subgame's result to the resolution that started it. A restart (CR 728)
replaces the state with a new game dealt from the same cards. Both are in §12.1.

**A cast that is undone.** A spell with assist is cast before its caster knows
whether the player who helps will pay enough. If they don't, the whole cast is
reversed (CR 734.1). A card moved back to exile, a graveyard or a library would
be a new object without the permission it was cast with, so `State<Large>` keeps
a boxed copy of the game before such a cast (`vellum_kernel/src/before_cast.rs`)
until the caster begins to pay, and an undone cast restores it. In `Small` the
cast returns `Full`, which widens the game.

**Why the engine does not call the AI.** A synchronous callback is the fastest
structure for a rollout, and the loop above matches it; inside a rollout the
policy even answers mid-resolution choices inline (§7.3). It fails everywhere
else. Tree search must be able to hold a position at any node and copy it to
expand; a position paused inside a running function has no copyable
representation, so no node could sit at a mid-resolution choice. The choices
that decide games in this cube are exactly those: what to fetch with Demonic
Tutor, what to put back with Brainstorm, what to keep from a scry, what the
opponent puts down with Show and Tell. Under callbacks the AI answers them by
heuristic because it cannot copy the position and simulate forward. DeepScry and
Ironsmith both started with callbacks and both had to bolt on
checkpoint-and-replay to get back into a decision. Here the paused position is a
value (§7.3), so a tutor choice is an ordinary node with forty legal children.

## 4. State layout (D3, D4)

### 4.1 Shape and budget

```rust
#[derive(Clone, Copy)]
pub struct State {
    objects: [Object; 255],        // base data, one per slot          ~6 KiB
    battlefield: Fixed<Slot, 128>, // slots currently on the battlefield
    derived: [Derived; 128],       // layer results, by battlefield index ~5 KiB
    zones: Zones,                  // bitboards and the ordered zones    ~1 KiB
    players: [Player; 2],
    turn: Turn,
    stack: Fixed<StackEntry, 64>,                                    // ~2 KiB
    triggers: Fixed<PendingTrigger, 64>,                             // ~1 KiB
    delayed: Fixed<DelayedTrigger, 32>,
    effects: Effects,              // the stores of what cards create:
    memos: Memos,                  // continuous effects, what an object
    trackers: Trackers,            // remembers, this turn's facts, and the
    counters: CounterTable,        // counters no object keeps in a field
    pending: Pending,              // the open question and its choice record
    knowledge: [Bitboard; 2],      // who knows the identity in each slot
    rng: Rng,                      // two SplitMix64 streams
    budgets: Budgets,
    flags: Flags,                  // derived_dirty and friends
}
const _: () = assert!(size_of::<State>() <= 20 * 1024);
```

- `Fixed<T, N>` is an in-house fixed-capacity vector: `[T; N]` plus a `u8`
  length, `Copy` whenever `T` is. Pushing past `N` is a stall (§12.3), never a
  panic in release.
- `Bitboard` is `[u64; 4]`: one bit per slot. Zone membership, tapped, "is a
  creature", "controlled by player 1" and every filter the engine evaluates are
  AND and OR over these, in the style of chess bitboards.
- There are no pointers, `Vec`s, `Box`es, maps or `fn` pointers anywhere in
  `State`. Copying it is one `memcpy`; hashing it is a walk over plain fields;
  serializing it needs no custom code.
- The estimate above lands near 17 KiB. The assertion at 20 KiB leaves room for
  what the card work discovers; growth past it must be argued for in a
  benchmark. Raising the deck cap from 60 to 100 slots added 160 bytes, and cost
  the decision benchmark's pairings without a 61-card deck nothing measurable.
- A hot 20 KiB copy costs about 170 ns (§1). A leaner layout of about 12 KiB
  would save about 60 ns per copy, which a rollout pays once, and would not
  change what bounds tree memory, the search's node-storage policy (§19.1). So
  the layout stays generous.
- `State<Small>` has a ceiling of 22 KiB, asserted at compile time (**R4**,
  **P14**). The first budget was 20,480 bytes, the planned 20 KiB, but nothing
  measured a cost there: the 100-card deck cap's 160 bytes cost about 1.4 ns per
  copy, and two states of 22 KiB still fit the 64 KiB first-level cache. The
  ceiling is not the exact size, because every change that grew or shrank the
  state then edited the same line. `vellum_kernel`'s contract lists what holds
  the bytes. What a card creates goes to a store (**K4**), so a mechanism that
  needs a field of its own must first take bytes back elsewhere, or show in a
  benchmark that its growth costs nothing.

The engine is generic over the storage layout, `State<L: Layout>`, resolved at
compile time. The struct above is `Small`, the layout search and rollouts run
on. `Large` stores the same fields with `Vec` queues whose push never fails and
tables with an entry per slot; it is `Clone`, not `Copy`, and only it can hold a
suspended game (§12.1). A player game starts in `Small`. When an engine call
stalls it for a capacity, the session widens the state as it stood before the
call (`State::widen`, which keeps every slot, queue order and knowledge bit) and
makes the call again in `Large`, where the game stays. Effect data is the same
for every layout, and only its interpreter is compiled for each; a Rust body,
where a card has one, is a generic function instantiated once per layout
(`custom_body`). The slot and index types are the layout's too (`Layout::Slot`,
`Layout::Index`): `Large` has 2,048 slots (`LargeSlot`, a `u16`, with 2,048-bit
bitboards: six decks of 256 slots, then a shared pool for tokens and copies from
slot 1,536), and grows the queues nested in other values (a stack entry's
targets, a player's emblems, a paused resolution's choice record, a decision's
options). Numeric quantities also widen in `Large`: `Pt` (`i8` to `i64`), `Life`
(`i16` to `i64`), `Count` and `Mana` (`u8` to `u64`), and `ManaSupply` (`u16` to
`i64`). Three layout-specific types — `Layout::Multiplicity`,
`Layout::StackedMask`, and `Layout::Batch` — are `()` in `Small` so
`State<Small>` pays zero bytes and zero hot-path branches, and carry
copy-on-write token stacks and batched stack entries in `Large`. Two more carry
what only a game of more than two players or a Commander game needs:
`Layout::Seating` (`vellum_kernel/src/seating.rs`) records who was dealt in and
who has left, and `Layout::Command` (`vellum_kernel/src/command_zone.rs`) holds
the command zone, the commanders, the number of casts of each and the combat
damage each commander has dealt each player. In `Small` both are `()`: its two
seats are always seated, a game of two ends when either player leaves it, and a
table with commanders is refused (`Misfit::Commanders`), so neither costs a byte
or a branch. `LargeSeating` holds the seated and the departed as player sets;
`Command` is a lazy store in `Large`, hashed only while it holds a commander, so
a game without one hashes as it did before the store. `LargeSeating` also keeps
who is on whose team and what teams share, from the format, because a `State`
method can't reach the format. A game without teams is a game of teams of one,
which `Small` answers from constants, and a table with teams is refused there
(`Misfit::Teams`). The teams never change during a game, so no hash includes
them. Per-player tables are `L::PerPlayer`, with an entry per `Seat::ALL` (`P0`
to `P5`); a walk over players uses `State::players()` (the seated minus the
departed) or `State::seated()` and writes only seated entries. So `ObjectRef`,
`Decision`, `Opt`, `Pending` and `Event` take the layout as a parameter, and
`Relayout` moves any of them to the other layout by slot number; the session
keeps its own copies in `Large`. The mana solver (§10) grows too: in `Large` a
payment holds any number of classes of interchangeable sources, plans and spent
units.

### 4.2 Objects and slots

Every card, token and spell copy occupies one of 255 slots, addressed by a
`Slot`: a `u8` stored plus one, so `Option<Slot>` is one byte and "no object" is
`None`, never a reserved slot. Players are a `Seat` and game-table indices a
`CardIx` (stored plus one the same way), so one cannot pass for another. The
object in a slot:

| Field                         | Size | Notes                                                                                                          |
| ----------------------------- | ---- | -------------------------------------------------------------------------------------------------------------- |
| `card: CardIx`                | 1    | Index into the game's table (§6.4). Tokens and copies point at their definition too                            |
| `incarnation: u16`            | 2    | Bumped on every zone change (§5)                                                                               |
| `zone`, `owner`, `controller` | 3    | Small enums; `controller` is the base one, the layer-2 result is in `Derived`                                  |
| `flags`                       | 1    | `ObjectFlags`, one bit per `Flag`: tapped, summoning sick, token, a copy's 1/1 exception                       |
| `damage: u8`                  | 1    | Marked damage this turn                                                                                        |
| `counters`                    | 3    | +1/+1, -1/-1 and loyalty; any other kind is a row of a table keyed by object and kind                          |
| `attached_to`                 | 1    | `Option<Slot>`: equipment and auras. What exiled a card is a memo of the card                                  |
| `timestamp: u16`              | 2    | Battlefield entry order, for layers                                                                            |
| `face`                        | 1    | Which face is up; a chosen color or type joins it with the first card that names one                           |
| `combat: CombatRole`          | 5    | None; attacking a player, a planeswalker or nothing (blocked, struck first); or blocking up to three attackers |

22 bytes, aligned to two bytes so that none is padding, so the table is about
5.5 KiB.

- **Deck cards get fixed slots.** Each player's deck, up to 100 cards, is
  assigned slots by a random permutation drawn from the hidden RNG at game
  start. Slot numbers therefore carry no information about identity or library
  position, which closes the leak Arcana found when it allocated IDs in decklist
  order.

- **Tokens and spell copies** share the remaining 55 slots in `Small`, allocated
  from a free bitboard and recycled once they cease to exist. The incarnation
  counter makes a stale reference to a recycled slot detectable.

- **Copy-on-write token stacks and batched entries in `Large`** (`stacks.rs`,
  `zones/tokens/stack.rs`, `stack/batch/mod.rs`). In `Large`, identical tokens
  and repeated triggers or spell copies collapse onto single slots and entries
  instead of allocating one slot per object:

  - `Layout::Multiplicity` (`StackCount(NonZeroU64)`, capped at `i64::MAX`)
    records how many identical tokens a slot represents, and
    `Layout::StackedMask` (`Bitboard<LargeSlot>`) tracks which slots have
    multiplicity above 1, so that counting tokens costs one test more than
    counting slots while none is stacked. Code in `vellum_rules` and
    `vellum_search` says which tokens it means, because Clippy refuses the bare
    `Bitboard` methods there (`engine/clippy.toml`):
    - `State::each_token`: every token counts. Use it wherever a rule or an
      estimate counts or adds up creatures, permanents or tokens, and when in
      doubt.
    - `Bitboard::one_per_stack`: a slot counts once, on purpose. Use it where
      the code changes a whole stack alike, asks a question with the same answer
      for one token as for many, or splits one token off before changing it.
    - `State::unstacked`: cards in a zone that never holds a stack, such as a
      hand, a library or a graveyard. A debug build checks this.
  - The `can_stack` predicate (`zones/tokens/stack.rs`) is always `false` in
    `Small`. In `Large`, plain, keyword, activated, triggered, and self-only
    static (`Objects::This`) tokens stack; tokens with non-self layer static
    abilities, replacement effects, rule changes, mana-change abilities, or
    Auras (`Subtype::Aura` / `Capability::ChoosesAsEnters`) allocate individual
    slots.
  - `split_token_stack` peels `take` tokens into a fresh pool slot whenever an
    individual token is mutated, targeted, attached to, or named. The two parts
    are alike: every store says of the new slot what it says of the stack, both
    where it is about the stack and where it names each of its tokens.
    `coalesce_tokens` merges face-up battlefield tokens that share a
    `signature()` and that nothing else in the state names. Both take `State`
    apart with a pattern that names every field, so a new field doesn't compile
    until it says what they do with it, and a debug build asserts that the parts
    of a split are alike.
  - `Layout::Batch` (`Batch { count: NonZeroU64, per_member: bool }`) batches
    identical `PendingTrigger`s and `StackEntry` items in `Large`. Identical
    pending triggers coalesce on insertion into `State::triggers` (with
    deduplicated `State::captured_words`), targetless triggers transfer their
    full batch onto one `StackEntry`, and Storm or `CopySpell` allocates one
    pool slot and pushes one `StackEntry` with `per_member: false`. Targeting,
    countering, or choosing new targets for a copy peels one copy off
    (`count -= 1`).
  - `stack/batch/mod.rs` (`try_resolve`) resolves batched entries in `O(1)` when
    no player responds: `per_member` self-mutating triggers (such as Prowess)
    apply once to an intact stack or split when peeled; linear effects
    (`GainLife`, `LoseLife`, `DealDamage`, non-Lore `AddCounters`,
    `CreateTokens`, `CreateCopies(Objects::This)`, `Mill`, `Draw`, and invariant
    `If` conditions) execute in closed form with state-based-action
    short-circuiting (`CR 704.5a`, `CR 704.5b`, lethal creature damage), unless
    the game hears an event that tells the copies apart
    (`stack/batch/heard.rs`). A batched resolution counts as one step against
    `Budgets::decisions_per_turn`.
  - Anything else acts one token at a time. `Effect::on_a_stack` names what may
    act on a whole stack, in a `match` without a wildcard, and for any other
    effect `part_one_token` (`stack/batch/members.rs`) takes one token off its
    stack before the ability resolves. The token takes its own copies of the
    other waiting abilities along (`State::share_triggers`). An effect joins the
    list with a test that has a stack of three act on it and three tokens with a
    slot each (`one_token_at_a_time.rs`).

- **Emblems** are not objects: each player holds up to four, as game-table
  indices of their definitions. The continuous-effect machinery treats an emblem
  as a source like any other.

- **Capacities** of `Small`, each a stall when exceeded (§4.1):

  | Quantity                                 | Capacity |
  | ---------------------------------------- | -------- |
  | Players                                  | 2        |
  | Object slots                             | 255      |
  | Cards per deck                           | 60       |
  | Permanents on the battlefield            | 128      |
  | Stack entries                            | 64       |
  | Pending triggers                         | 64       |
  | Delayed triggers                         | 32       |
  | Continuous effects                       | 64       |
  | Different locked-in sets of effects      | 4        |
  | Memos                                    | 32       |
  | Rows of counters                         | 32       |
  | Rows of ability grants                   | 16       |
  | Targets per stack entry                  | 8        |
  | Choice record per process                | 32       |
  | Source classes per payment               | 16       |
  | Payment plans offered                    | 64       |
  | Rows of last-known information           | 16       |
  | Spells kept after leaving the stack      | 2        |
  | Copy exceptions per copiable value       | 3        |
  | Effects that reach other zones           | 4        |
  | Text-change sets kept by stack abilities | 4        |
  | Entries of mana that remembers, per pool | 4        |
  | Steps left in a turn plan                | 24       |
  | Abilities a permanent can lose, by index | 16       |

  The heaviest known users: Brain Freeze and Tendrils of Agony at storm 10 to 20
  for the stack, Sheoldred, the Apocalypse against a Wheel of Fortune for
  triggers, and Myr Battlesphere, Lingering Souls and Elspeth, Storm Slayer's
  doubling for tokens.

### 4.3 Zones

- **Membership** is a bitboard per zone per player: library, hand, battlefield,
  graveyard, exile, command, plus the shared stack. Each object also carries its
  zone, and a debug invariant keeps the two in agreement.
- **Order** is kept for `library` and `graveyard`, and for the stack. Hand,
  battlefield and exile are unordered. The two libraries are one `Layout::Piles`
  value, and so are the two graveyards: two lists of at most `DECK_SLOTS` (100)
  slots, or, in a shared-deck game (§12.4), one list of up to
  `SHARED_DECK_SLOTS` (200). `State::library(player)` and
  `State::graveyard(player)` pick list `player & mask`, where `Zones::mask` is 1
  in a per-player game and 0 in a shared one, so a read has no branch. In a
  shared game the library and graveyard bitboards of both players hold the same
  set, so a read of `ZoneKey::Of(player, Zone::Library)` is right for either
  player.
- **Linked information** is a memo of the card (`vellum_kernel`'s contract,
  "Stores"): a card in exile remembers the slot of the object that exiled,
  imprinted or hid it, so Skyclave Apparition, Chrome Mox, Memory Jar, Shelldock
  Isle and Agatha's Soul Cauldron need no fields of their own. Dauthi
  Voidwalker's void counters are ordinary counters on exiled objects.
- **Cards outside the game** (CR 400.11). Each player's sideboard is a multiset
  of card indices in the `GameTable`, with no slots. A wish asks its controller
  to pick a matching card, as a search of a hidden set does, and the card takes
  a free slot of the pool as a card, not a token
  (`vellum_kernel/src/sideboard.rs` records which entered). While an effect lets
  a player play a card from outside the game, each card they own there has an
  object in `Zone::Outside`, which is no zone of the game and goes once the
  permission does (`vellum_kernel/src/sideboard/offered.rs`). A companion is
  declared before the opening hands, where its condition holds for the deck
  (`game/companion.rs`, `Pending::Companion`), and put into the hand by a {3}
  special action.
- **The ante zone** (`Zone::Ante`, `vellum_kernel/src/ante.rs`). All players
  share one ante zone, and each card in it keeps its own owner. Its store lives
  in `Layout::Ante`, which is `()` in `Small` and `Lazy<L>`
  (`Option<Box<AnteZone<L>>>`) in `Large`, allocated on first write and hashed
  only while it holds something. `AnteZone` tracks the cards in the zone
  (`cards`), the first owner of each card whose owner has changed (`original`),
  the deck slots whose owner `State::set_card_owner` has ever set (`given`),
  pool-slot cards that left the game with a new owner (`gone`), and the cards of
  a permanent that left with an ability waiting to give them away (`followed`).

### 4.4 Players and turn

`Player` holds only what the rules give a player: life, the mana pool (six `u8`
counts), land drops this turn, the mulligan's progress and the emblems. **Every
history fact a rule reads is a tracker noted at the mutation chokepoint**
(§4.5), and only in a game with a card that reads it: a loyalty ability
activated this turn, a permanent that entered this turn. None is derived from a
log, which is the trap DeepScry fell into when its rollouts ran with the log
off.

`Turn` holds the turn number, active player, step, the priority holder and pass
count, and the player controlling the active player, if any (CR 724). Extra
turns are entries of the Effects store (§4.5). When a game's cards can add or
skip steps or phases (`Capability::TurnStructure`), the turn also holds a plan
of the steps still to come, a 24-entry queue in `Small`
(`vellum_kernel/src/turn/plan.rs`, §12.1). A step's ordinal identifies its
occurrence within the turn; its name still tells triggers, stops and the session
what kind of step began.

### 4.5 Queues

- `stack`: entries with the object slot, kind (a spell, an activated ability or
  a triggered ability, each with only the fields of its kind), controller, up to
  eight targets with their damage divisions, modes, X, the chosen costs, and
  which set of captured text changes its words read (§9).

- `triggers`: abilities that have triggered and wait to be put on the stack,
  with their source and event payload; what they read of an object that left is
  a row of the last-known table (§5).

- `delayed`: delayed triggered abilities with their duration and source (Mana
  Drain, Sneak Attack, Memory Jar, Fable's Reflection).

- `stack_damage` and `carried_objects`: queues that hold only what a few entries
  need. `stack_damage` holds the damage shares announced for a spell or
  triggered ability whose damage is divided among several targets and was given
  a choice; it is keyed by stack position because a triggered ability has no
  object slot for a memo. `carried_objects` holds the objects a delayed ability
  carries when it needs more than one, and the kinds of counters that a "one or
  more counters are put on" ability triggered on when its effect names them.

- `player_counters`: counters on a player (energy), as rows of player, kind and
  count; a ninth row is `Full`. `Capability::PlayerCounters` gates it, so a game
  with no such card never reads it.

- `player_marks`: who holds each designation a player can have, and where each
  player is in a dungeon (`vellum_kernel/src/player_marks.rs`). The monarch (CR
  726\) and the initiative (CR 727) each have at most one holder, and a
  `DungeonPlace` holds the dungeon a player has in the command zone, the room
  their venture marker is on and how many dungeons they have completed (CR 309).
  No object stands for a designation or a dungeon: the monarch and the
  initiative are card definitions (`vellum_card::designations`) whose abilities
  fire as an emblem's do, and a dungeon is a card of the game table
  (`GameTable::dungeon`) that its owner brings into the command zone as they
  first venture. `Capability::PlayerMarks` and `Capability::Dungeons` keep the
  store empty in every other game, and the store's eight bytes are part of the
  budget of §4.1 (`size_of::<State<Small>>()`). The card store carries the
  Undercity as a dungeon card, which it draws from a token record.

- `effects`, `memos` and `trackers`: the three stores of what cards create
  (**K4**; `vellum_kernel`'s contract, "Stores"). Effects are continuous effects
  with a source, timestamp and duration, whose affected side is an object, a
  player, a locked-in set or the game, and whose payload is a layer change, a
  rule change, a replacement, a cost change or a permission. Memos are what an
  object remembers about how it was cast or entered, cleared as it changes
  zones. Trackers are this turn's facts that a card of the game reads. Each
  store implements duration, expiry, layout conversion, saving and observation
  once.

  An effect whose duration is bound to its source ("for as long as this creature
  remains on the battlefield", "for as long as you control this creature", "for
  as long as this artifact remains tapped") cannot name that source in its
  entry: the entry's `source` is a card index, which names a definition, not an
  object, so it cannot tell two Sowers of Temptation apart. The link lives on
  the source permanent instead, as a `Memo::Holds` with the effect's timestamp
  (`State::start_bound`). The source leaving the battlefield ends the effects it
  holds as its memos end (`State::forget_keyed`), and a state-based check under
  `Capability::BoundDurations` ends those whose source has untapped or changed
  controller (`State::end_unbound`). Renumbering timestamps renumbers the memos
  with the effects.

## 5. Identity, zone changes and last-known information

CR 400.7: an object that changes zones becomes a new object. The engine models
that by bumping the slot's `incarnation` on every zone change and clearing the
battlefield-only fields (damage, counters, attachments, flags) and whatever the
stores held about it. A reference is an `ObjectRef` (a slot and an incarnation),
so a target that left and came back is recognized as a different object and the
spell fizzles, as the rules require. Bumping past 65,535 stalls the game in
either layout.

**Typed references** (**P7**). A rules function that acts on one kind of object
takes a reference that says what the object was when the reference was made:
`Permanent` (on the battlefield at this incarnation), `Spell` (a spell's object;
ability entries are named by their place on the stack), `CardIn<Zone>` (a card,
never a token or a copy, in one zone), and the sets `Permanents` and
`Cards<Zone>`. Only kernel queries make one, and each checks:
`State::permanent(raw)` returns `Option<Permanent>`, and
`State::cards_in(player, Graveyard)` leaves tokens out. A function that takes
one makes no `is_current` test of its own. A reference stored earlier, such as
an ability's source, is read through `State::current` once, immediately before
mutating. Phasing keeps the incarnation, so a stored battlefield reference is
checked with `State::permanent`. The types are transparent wrappers, so the
state does not grow, and `Relayout` maps them as it maps `ObjectRef`. Decisions
and open questions name objects by bare slot, which means something only in the
state that asked; the kernel's contract lists the other records that hold a bare
slot and why each is safe.

**Last-known information** (CR 603.10). Leaves-the-battlefield abilities look
back in time. The zone-move pipeline (§8.2) matches look-back triggers
**before** the move, reading each permanent's abilities from its layer results,
so a creature that lost its abilities has no dies trigger. For each object an
ability looked back at, the kernel writes a row of a table of the state
(`vellum_kernel::last_known`, 16 rows in `Small`, keyed by the `ObjectRef` of
the object that left): its layer result, counters, token flag, copiable values
and what it was attached to. An effect reads any characteristic of an object
that has left through `State::last_known`. The engine forgets the rows that no
waiting trigger, stack entry or delayed trigger names each time a player would
receive priority. A permanent that leaves while an ability of something attached
to it is waiting or on the stack, and that ability names what its source is
attached to, gets a row too, and the attached permanent remembers it
(`Memo::WasAttachedTo`), since the move detaches it. `State::departed_host`
finds that row for the ability. A spell countered or otherwise taken off the
stack while an ability of its own that copies it waits (CR 113.7a) is kept in a
second table of two rows (`last_known::DepartedSpell`), only in a game whose
cards ask. The interpreter keeps its own record of the targets an effect moves
(`interpret::scene::Known`, CR 608.2h), which also holds every kind of counter
and the mana value. Token slots are not recycled until the state-based pass that
removed them has finished enqueuing triggers.

**An ability as a target** is named by its place on the stack (**R10**). An
entry names abilities below it when it goes on the stack, and one above it only
after an effect changed its target (CR 115.7a). When any entry leaves, the
kernel moves the names in every entry that pointed above it and marks those that
pointed at it as gone. Stack entries get no identity field, which every rollout
would copy.

**Merged and melded permanents** (CR 731, CR 713) are one object in the slot the
permanent always had (**R11**). The other cards wait in `Zone::Merged`, which no
zone set holds, each with a `Memo::PartOf` naming the permanent, and leave with
it. The permanent's copiable values are a copy effect: the top card's face and
every ability of each other card. Whether the permanent is a token is its top
component's answer (`Object::is_token_permanent`), while `Object::is_token` is
that of the component in its slot. A melded permanent is the card with the meld
ability as a copy of the combined back face (`Shape::Melded`), whose mana value
is the sum of the two front faces.

**Phased-out permanents** (CR 702.26) leave the battlefield list and bitboard
and keep their zone, incarnation and everything stored about them, so nothing
triggers and every walk of the battlefield skips them for free (**R11**). They
are in a set of their own that the untap step reads.

## 6. Cards: typed data (D1, K1)

### 6.1 Why data

The transition budget is about 20,000 instructions. Nearly all of it goes to
machinery that is identical however card text is expressed: legal-move
generation, payability, zone moves, trigger matching, state-based actions, layer
recomputation. An effect like Lightning Bolt's is three primitive calls, and
abilities resolve 10 to 20 times a game, so dispatching through a `match` on a
typed enum costs about 0.02% of a rollout (the count gate held with no bump when
every card moved to effect data). So the choice between data and code turns on
other things:

- **Resumability.** Resolution must stop for a player's choice without the
  engine calling anyone. A suspended function cannot be copied; §7.3 shows how a
  resolution pauses anyway.
- **Inspectability.** The engine must look inside abilities: which spells have a
  legal target now, what mana a permanent can make, which events a trigger
  listens to, what layer a static effect sits in, whether an activated ability
  is a mana ability. Search and evaluation want the same facts. As opaque code
  these become hand-maintained metadata on hundreds of cards, and a mismatch is
  a silent rules bug.
- **Hot predicates.** Target and affected-set filters run per candidate per
  legality check. They must be bitboard operations, never tree walks.
- **Tools.** The AI's card knowledge (§19.1), the renderer that turns a
  definition back into rules text to compare with Scryfall's (**K13**), the
  generated scenarios (**K3**) and the oracle exporters all read the data.

Hence: **an ability, interface and behavior, is typed Rust data that one
interpreter runs.** A Rust function is the escape hatch (§6.3). No scripting
language, no text parsed at runtime, no general-purpose VM. Everything is built
with `const fn`, so a definition is a static with no startup cost and no macro.

### 6.2 The table

A `CardDef` is a name, a `Shape` and the faces that shape has
(`Shape::face_count`): `Single`, `Transforming`, `Modal`, `Split { fuse }`,
`Adventure`, `Prepared`, `Flip`, `Meld { with, into }` and `Melded`, generated
from the card store's layout. `check` refuses a face count the shape does not
allow, and the rules read the shape where they branch on it, never inferring it
from the faces. A split card off the stack answers with both halves combined
(two names, both sets of types and colors, the sum of the mana values), and on
the stack is the half cast (CR 709.4). A Room (`Shape::Room`, CR 709.5) is a
split card whose permanent has only its unlocked halves, so its definition has
two more faces, made of the halves by `doors`: `FaceIx::FUSED` with both doors
unlocked, whose abilities are the left half's and then the right half's, and
`FaceIx::LOCKED` with neither. The face up says which doors are unlocked, and no
other state does, except under a copy effect (`Memo::Doors`).
`State::change_door` is the one mutator, and it renumbers what names an ability
by its index. A prototype's inset is a face of its own at `FaceIx::PROTOTYPE`,
and a face-down spell or permanent uses `FaceIx::DOWN`, a nameless 2/2. A face
holds its printed characteristics and its abilities. An `Ability`'s fields are
private, set by `const fn` builders (`vellum_card`'s `ability.rs`):

- its kind (spell, activated, mana, triggered, static, replacement), cost (mana,
  tap, sacrifice, discard, life, exile and the rest) and timing;
- its targets, each a `TargetSpec` of a filter and a count;
- for a triggered ability, its `Trigger` (the event and the filter of what it
  matches), and for a static or replacement ability, or an intervening "if", a
  `Condition`;
- for a static ability, its `LayerSpec` or `RuleChange`; for a replacement
  ability, the event it modifies; for a mana ability, what it produces;
- its body, a `Behavior`: effect data (`Behavior::Data(&Effect)`) or a Rust
  function (`Behavior::Custom`, §6.3).

What an ability needs to do anything (`Ability::needs`) and whether it may ask a
question as it resolves (`Ability::asks`) are read from the data, never declared
beside it.

- `Filter` is a small enum over bitboard-backed predicates: creature, controlled
  by, tapped, mana value at most, has counter, subtype, color, and combinations.
  Evaluating one is a few ANDs over `State`'s bitboards.
- `fn` pointers are fine in the table because the table is `&'static` data
  shared by all threads; they are banned from `State`, which stores only
  game-table indices and ability indices.
- Generated names (`Card::Counterspell` in a card file, `names::COUNTERSPELL`
  elsewhere) make a misspelled card a compile error in both card files and
  scenarios. No list of names is committed: each set crate's build script writes
  `own_names`, the names of its cards with a file and of its cards complete from
  the card store, and `names`, those plus the other cards its files name. Code
  outside the card files names cards through `vellum_card_names::names`
  (re-exported as `vellum_cards::names`), a constant for every card of the card
  store, with or without a file. Its only input is the store, so crates that
  name cards, such as the search's heuristics, depend on it rather than on
  `vellum_cards` and do not recompile after a card file edit. Since the
  registry's build script only lists the set crates, an edit to a card file
  reruns no build script but its own crate's.
- One file per card, `engine/cards/<crate>/<set>/<card>.rs`, by the card's first
  printing (`just card path <name>` prints it). `data/set-groups.json` puts each
  first-printing set in the crate of its release year, `cards_2010`; a year of
  more than 1,200 cards, and the current year and later ones, are split into
  halves by release date (`cards_2024_h1`, `cards_2024_h2`), and a half of more
  than 1,200 into quarters (`cards_2026_q1`). The cap keeps the crate that a
  one-card edit rechecks small. The file holds the `CardDef` and, unless its
  generated scenarios meet the bar (§17.3), its black-box scenarios (§17.1).
  Nothing lists the files by hand: a new card is a new file
  (`vellum_card_build`).
- Nobody types a printed characteristic (**K2**). A set crate's build script
  writes a `Printed::<Face>` constant for each face of its cards, and a
  `Token::<Token>` for each token its files name, from the card store; a face
  starts from it and adds its abilities, and a file that types a cost, type,
  subtype, color, power, toughness, loyalty or face name fails the build. Each
  file opens with a generated header of its card's printed faces, which
  `just card header` rewrites and the `names` lane holds to the store.
- A card complete from the store has no file (**K2**): a single-faced creature
  with a cost the engine can hold whose Oracle text, less reminder text, is
  empty or only keywords of `Keywords`, read from `characteristics.rs` so the
  rule follows that list. Its set crate's build script writes its `CardDef`, its
  printed face with those keywords, into `STORE_CARDS` (`vellum_card_build`'s
  `complete`), and a file for it, if one is written, replaces that definition.
  `CARDS.get` finds these cards, but `CARDS.cards()` and `scenarios()`, which
  tests and sweeps walk, hold only the cards with files; a store card's spec and
  generated scenarios are made when someone names it (`/specs/<card>`,
  `just oracle <card>`). The set crates themselves are written from
  `data/set-groups.json` by `just card crates`, which the `card-crates` check
  holds current.

### 6.3 Bodies

What an ability does as it resolves is a `Behavior`: effect data, or a Rust
function where the vocabulary cannot say it (**K1**). Every card of the pool is
effect data, written with `vellum_card`'s `const fn` builders:

```rust
// "Return target spell to its owner's hand. Draw a card."
Ability::spell()
    .target(&TargetSpec::spell())
    .effect(&sequence(&[return_to_hand(target()), draw(you(), 1)]))
```

Compositions that many cards share are prelude functions in
`vellum_card/src/phrases.rs` (**P9**): a documented `const fn` that names an
operation and takes what varies by card as arguments, such as
`when_enters(effect)`. Simple expressions such as `draw(you(), 3)` stay inline.
The renderer checks every definition that uses one against its Oracle text, as
it checks any other.

The interpreter (`vellum_rules`' `interpret`) carries the instructions out in
order. Each entry's arm calls a function of the rules library: free functions
over a `Game` (the state, the tables and the event sink) and, where what they do
makes sense only while something resolves, a `Resolution` (the source, the
controller, the targets and the record of answers), in modules named for the
Comprehensive Rules they implement (`actions::scry`, `zones`, `tokens`).
`vellum_rules`' `lib.rs` is the contract. What the engine, the AI and the UI
need to know of an ability (whether it asks, what it takes from a target) they
read from its data.

The escape hatch is a `CustomBody`: a unit type in the card's file whose
`resolve` is generic over the layout and takes the game and the resolution, made
the ability's body by `custom_body`. It calls the same library, and says of
itself what nothing can read from code (`CustomBody::SAYS`). No card has one.

A question asked while resolving goes through `choices`, which asks the answer
source (§3): the record answers it or, when the record has none, the resolution
stops with `Err(Stop::Pause)` through `?` and the question stays on the
`Resolution`; the rollout policy answers inline. The library's functions are the
only way an effect touches the state, and each builds the event that flows
through §8. The cost modifiers of Elite Spellbinder, Thalia and Leyline Binding
are reached through explicit engine hooks rather than the battlefield layer
pass.

### 6.4 The per-game table (D20)

Both decklists are public (§13), so the cards a game can contain are known when
it starts: the two decks plus every token they can create. `GameTable` is built
from them once per game:

- **Dense game-local indices**, which is what `State` stores, in the width its
  layout gives one (`Layout::Card`): a byte in `Small`, so at most 255 distinct
  cards there, and two in `Large`, 65,535. The table itself holds any number,
  and a game with more than a layout numbers is refused where its state is made
  (`Misfit::TooManyCards`). The hot static data for those cards sits
  contiguously, a few KiB that stay in L1: types, costs, timing class, keywords,
  listener masks and mana production, with each mana source's flexibility rank
  (§10).
- **Capability masks** per game and per player: whether any card can create a
  replacement effect, a layer effect or an instant-speed action. A mechanic that
  is absent costs one AND. The game's capabilities are a
  `Capabilities([u64; 3])` (`vellum_kernel/src/table/capability/set.rs`) of 192
  bits, of which 130 are named. `GameTable::can(c)` tests one word, whose index
  is a constant at each call site, so it is still one AND. `Capability::bit`
  returns a `Capabilities` to combine with `|` and test with `contains`,
  `intersects` or `contains_all`. The set lives on the table, so it adds nothing
  to `State`.
- **Static filter parts** become per-slot attribute bitboards in `State` (card
  types, colors, mana value), rebuilt from the table wherever identities bind:
  game start, shuffles and determinization. Most target and affected-set checks
  are then one to three ANDs.

A build compiled for one matchup (only its cards, absent mechanics as constants,
bodies and filters inlined) gains in the same places the table already targets.
What remains is constant-folding table reads; dispatch to inlined bodies still
compiles to a jump table, an indirect branch like the call through a `fn`
pointer. It is estimated at single-digit percent over the table, costs a minute
or more of compilation per matchup. It is tried once the champion benchmark
exists and adopted only if it clears 10%. Engine variants compiled per
combination of mechanics (about 1 to 2%) and a JIT, which would need the engine
expressed as an IR (the path **D1** rejected), were considered and dropped.

## 7. Decisions (D6) and transactional replay

### 7.1 The decision value

```rust
pub struct Decision { pub player: Seat, pub decider: Seat, pub kind: DecisionKind, pub candidates: Candidates, pub prompt: Prompt, pub about: Bitboard }
pub enum Candidates { Objects(Bitboard), Options(Fixed<Opt, 64>) }
```

`player` is whose decision it is: whose resources it spends and what a card's
"you" means for it. `decider` is who answers it: the same player, or the player
controlling them this turn (CR 724, **R12**). A player-controlling effect is an
Effects entry the controlled player's turn takes as it begins; every agent, the
rollout loop and the session are asked for the decider, and the decider's view
joins what both players know.

`DecisionKind` is the closed list of factored single picks: a priority action
(pass, cast a card with a given face or alternative cost, activate an ability,
play a land, a special action such as ninjutsu), one target, one mode, X, a
payment plan, one attacker, an attack target, one blocker, the attacker it
blocks, a damage division, the next trigger to put on the stack, the next
replacement to apply, one card from a set, the next card in an ordering, yes or
no, a number, a color, a player, a pile assignment, keep or mulligan. Every
answer is `Choice(u8)`: an index into the candidates. The index is only for the
engine and its search. A save records an answer by what it does
(`vellum_session::save`, §14), and every `DecisionKind` and `Opt` has a
description there, checked by exhaustive matches.

The one thing a player decides that is not an index is how they release a thrown
card (`vellum_card::throw::Release`). The decisions that pick the player and aim
the card are ordinary candidates. A person's release then takes the place of the
draws that would have aimed the throw, so it enters the engine as an outcome of
chance (§14). Search never looks at releases.

The kind says the form of one answer, and no kind belongs to one mechanic: the
card a mulligan puts on the bottom, the cleanup discard, the legendary permanent
to keep, the creatures that crew and the cards an exile cost takes are each one
card from a set, the life an entering land asks is a yes or no, and the
permanents a waterbend taps are a payment. The `Prompt` (`vellum_card::prompt`)
says which prompt the pick belongs to: its purpose, from a closed list (a scry,
a look that may take a card, a fateseal, an explore, "untap up to six", "unless
pays", the cleanup discard); the shape that purpose is answered in; the shape's
parameters (counts, destinations, a mana cost); and the part of the shape this
pick answers. `about` is the set of objects the prompt concerns beyond the
pick's candidates. The record has no slot in it, so it is the same in every
layout, and a decision is no bigger for it. Card code states the prompt where it
asks, so the UI and agents dispatch on it and never on the name of the card
asking, and a card whose question fits a purpose needs no code outside its own
file.

A `Shape::Throw` prompt takes one `Part::Pick` for a card on the selected
player's mat and one `Part::Aim` for an entry in `vellum_card::throw::AIMS`.
Each card occupies a different cell, so even identical cards remain separate
choices. The mat lists creatures, then other nonlands, then lands, in
battlefield order within each group. An empty mat asks neither question.

### 7.2 What the engine settles itself

The exact profile offers a choice only across **distinct consequences**:

- A choice with one legal answer is applied silently, but for the target of a
  spell or ability a human casts or activates: a profile naming them
  (`asks_targets`) asks it, so they choose it on the board and may take back a
  cast begun at their priority.
- A player with no legal action passes priority silently. In this cube that is
  rarer than it sounds: an uncracked fetchland, Wasteland, a manland, Lightning
  Bolt or Brainstorm is a legal action at almost every priority pass, so under
  the exact profile most of the 16 to 20 empty-stack passes in a turn are
  decisions. Search profiles cut them with smart stops (§15).
- Interchangeable objects collapse to one candidate: two untapped basic Forests,
  two identical tokens with the same counters and nothing attached. The
  signature compared is every field of the object but its incarnation and
  timestamp (card, face, zone, owner, controller, counters, damage, flags,
  attachment, link, copy, chosen value), what the stores hold about it and which
  players know it: a copy in hand the opponent has seen is not one they haven't.
  An object that another record of the state names is never collapsed with a
  twin, since nothing about the object itself shows it: a target or the source
  of an ability on the stack, what a triggered ability will act on, a blocked
  attacker, the permanent an Aura is on, the permanent a card is exiled with.
  The kernel answers which they are in one query (`State::named`), beside the
  fields that name them.
- Under the smart stops, for a seat with `Profile::group_picks` (search, its
  rollouts and an agent's seat, never a human's), a class of two or more
  interchangeable eligible attackers is also offered as one pick,
  `Opt::AttackAll`, which declares every member in battlefield order exactly as
  the single picks would. It is offered only when the defending player controls
  no planeswalker and the game has no combat requirement, restriction or attack
  cost, so that nothing is asked between those single picks. A board of sixty
  identical tokens then attacks in one decision, not sixty.
- Triggers of the same ability from interchangeable sources, on the same event
  with interchangeable objects, are equivalent and ordered silently, where
  renaming one's source and object to the other's leaves the waiting triggers
  what they were; non-equivalent simultaneous triggers are ordered by their
  controller under APNAP.
- Under the smart stops, a seat with `Profile::passes_identical_triggers`
  (search, its rollouts and an agent's seat, never a human's) that passes
  priority with a triggered ability on top of the stack passes again without
  being asked while each next entry to resolve is the same trigger again: same
  card, face, ability, controller, X and targets, from the same source or a
  source alike in itself. Anything put on the stack, or a different entry next,
  asks again. Thirty identical triggers then cost one priority decision, not
  thirty. A pass is always legal, so the seat only loses the chance to answer a
  later trigger of the run after declining the first.
- Mana payments and combat damage divisions are offered only when plans differ
  in outcome (§10, §11).
- Alternative and optional costs are separate cast candidates: Force of Will for
  mana and Force of Will exiling a blue card are two options, and the card to
  exile is a following pick.

The result is that the surface the UI offers and the surface search expands
differ only by the restrictions of §15, and the branching factor never
multiplies by factors that cannot change the game.

### 7.3 Transactional replay

Casting and combat declaration are engine-generic and hot, so they are explicit
state machines whose step lives in `pending`. Resolutions are the long tail, and
they pause differently. A resolution is a `Resolution` (the source, the
controller, the targets and the record of answers) that the interpreter runs the
ability's effect against.

1. When something must resolve, the engine copies the committed state into the
   scratch `State` and runs the resolution there with the choice record so far.
2. If it completes, the scratch state becomes the committed state and the record
   is cleared.
3. If it asks a question the record does not answer, the scratch state is
   discarded, and the question is stored in `pending` with the record intact.
   The committed state is still the pre-resolution state.
4. The next `apply` appends the answer to the record and runs the resolution
   again from step 1.

A paused position is therefore just pre-state plus a short record, and search
copies it like any other state. Randomness inside a resolution replays
identically because the RNG is part of the copied pre-state. A resolution with k
choices costs k short re-runs. A `Small` record holds 32 answers and random
outcomes, which covers Balance and Doomsday, and overflowing it continues the
game in `Large`, whose record grows. Events emitted during a run that ends
pending are discarded with the scratch state. Viewing a paused position (§13)
replays the resolution once into scratch and takes the view there, so the viewer
sees, for example, the three cards Brainstorm just drew.

Only an ability that may ask a question runs on the scratch copy, which costs
about 170 ns. `Ability::asks` says which: effect data says so itself, since its
effect contains an instruction that asks (`Effect::asks`), and a Rust body,
which nothing can read, says it in `CustomBody::SAYS`. The alternative, a
hand-written step enum per multi-step card, was rejected (**D1**) as the
error-prone half of the work for no measurable speed.

**The transaction around a step.** A replacement effect's choice can come up
where no resolution is open: dredge in the draw step, or a damage multiplier
against a prevention shield as combat damage is dealt. While the state says such
a choice is possible (`replacement::may_ask`: a live optional replacement, or
two that differ), the turn-based actions of a step run on the scratch copy too.
They pause as `Pending::StepActions` and run again from the start with the
record (**R6**). The answers of any run that may pause are in the sink
(`vellum_kernel::asking`), so a choice can stop the run from any depth, and a
resolution's own questions and a replacement's choice below it share one record.
A game whose cards cannot make such a choice pays one AND for it.

**Rollouts never pause.** Their answer source is the rollout policy, called
inline, so a resolution that may ask runs once on the committed state, with no
scratch copy and no re-run. This cube is full of such abilities: twelve
fetch-style lands, tutors, Thoughtseize, Brainstorm, Ponder, Preordain, Stock Up
and Dig Through Time. At 10 to 20 resolutions a game, replaying them would cost
about 2 to 3% of rollout time. Both paths must reach the same state for the same
answers, so a differential test records a rollout's inline answers, replays them
through `Replay`, and compares state hashes at every decision (§17.4). An undo
log that rolls back on pause was considered and rejected: exact undo for every
primitive is the bug class that broke DeepScry's rewind.

### 7.4 Casting

Casting follows CR 601.2 as an explicit machine: announce, choose face and
alternative cost, choose modes and X, choose targets, determine total cost with
modifiers, choose a payment plan, pay, then emit the cast event. Spells whose
cost cannot be paid or that have no legal target are never offered, so the
machine never has to rewind an illegal cast.

**Casts that skip or change a cost.**

- Modes are asked before X (CR 601.2b), so a cost that reads the chosen modes is
  known when X is announced. When a `Large` state can pay more than 63 for X
  (`casting/x_options.rs`, capped at `i64::MAX`), `x_options` emits a compact
  canonical set of at most 64 `Opt::Number` values (`0..=32`, powers of 2 and
  powers of 10 up to `max_x`, `max_x / 2`, and `max_x`) so neither search nor
  preview enumerates every integer.
- `Governed::AlternativeCost` lets a rule cast spells of a filter from a zone
  for a fixed cost, as an alternative cost (X is zero, and it cannot combine
  with another), under `Capability::AlternativeCostRule`. Where the free way is
  legal the rollout never offers the paid one. `CastTerms::free` is the same for
  a permission, and a permission may play a land from exile with a land play
  (`engine/questions.rs`, `priority_decision`).
- `SpellCost::LessBy` reduces generic mana by an amount (CR 601.2f), and a rule
  on the spell's own face (affinity) applies to that spell alone, under
  `Capability::SelfCostReduction`.
- `Governed::ExtraLandPlays` is summed over the permanents that make it, and
  `turn::may_play_land` compares the land plays so far with the format's count
  plus that sum.
- Flashback is printed on a card with any cost, not only mana (CR 702.34a,
  `keywords/flashback.rs`): a cost such as sacrificing creatures is paid in
  place of the mana cost.
- Cumulative upkeep (CR 702.24, `keywords/cumulative_upkeep.rs`) is a triggered
  ability of its controller's upkeep. `Effect::CumulativeUpkeep` adds an age
  counter, then asks once for the cost times the counters: mana
  (`Purpose::UnlessPays`) or life (`Purpose::UnlessPaysLife`). The rollout pays
  life only while more than 5 would be left.
- Delve links the cards it exiled to the spell, so a later effect can count
  them, and `Measure::CardTypes(n)` is an exile cost counted by the union of
  card types of the cards exiled (CR 205.2b), offered bottom-up only while the
  picks can still reach n. It gates on `Capability::PaysWithObjects`.
- `Rewrite::EntersUnless` makes a permanent enter only if a cost is paid (Mox
  Diamond's discard); the question is asked as the card moves, or by
  `Pending::EnterPaying` for a played land. While an effect has permanents enter
  as copies, a played land asks nothing of its own beforehand: the move asks, in
  a run paused as `Pending::PlayingLand`.

**Casting inside a resolution** (CR 608.2g). An effect can offer a cast from a
set of cards during its resolution (`Effect::MayCast`), and need not be the last
instruction. The casting steps (`casting/steps.rs`) take each answer from an
answer source: at priority it is `Pending::Casting`, one committed step an
answer, so a rollout's decisions do not change; inside a resolution it is the
resolution's own record, so the whole cast is part of the transaction (§7.3) and
replays with it. The cast and its costs commit when the enclosing resolution
finishes. Its cast event can make triggers wait, and the next instruction runs
before anyone gets priority. A payment during that cast uses the mana solver and
can pause for a payment plan or for a choice made by a mana ability. Cascade is
effect data on this path (`Ability::cascade`). A cast event carries the zone the
card was cast from, which "cast from a hand" triggers read.

**Ways to cast.** A face lists its alternative costs as `CastingOption`s
(`vellum_card/src/cost/casting.rs`), and each offered way is a separate
candidate that carries its `CastingKind`: evoke, dash, warp, impending, escape
and the others. `Condition::Paid(CastingKind)` reads which kind the spell or
permanent was cast with. A printed escape is offered for a card in its owner's
graveyard and exiles other cards of that graveyard as a counted pick; the spell
and the permanent it becomes have escaped (CR 702.138c). Dash and warp each
supply a delayed ability through `CastingOption::resolution_trigger`: as the
spell becomes a permanent, the scheduler (gated by a game capability) creates
the delayed trigger, naming the option and the new permanent. Dash gives haste
and returns the permanent to its owner's hand at the next end step; warp exiles
it then and permits its owner to cast it from exile on a later turn.

**Costs.** A cost part is mana, life, a tap, or a chosen part picked by the same
machine for every kind (`casting/parts.rs`). `CostAction::ReturnToHand` returns
a permanent to its owner's hand as a cost, one candidate for each class of
interchangeable permanents the filter accepts (Daze). `CostPart::PayCounters`
pays counters from the player, such as energy, and is payable only while the
player has that many. An optional payment as an effect resolves ("you may pay
[cost]. If you do") is `Effect::MayPay` with a `Cost` of mana, life, mana and
life, or counters, followed by `Effect::If` or `Effect::Reflexive`. A payment of
any amount of counters, as "you may pay any amount of {E}", is
`Effect::MayPayAnyCounters`: the player picks a number from 0 to the counters
they have (`Purpose::PayAnyCounters`, asked only when they have some), and the
next instruction reads the number paid as `Amount::ThatMany`. "You may pay one
or more {E}. If you do" is the same payment (`may_pay_positive_counters`)
followed by an `Effect::If` on `Condition::Did`, which paying 0 does not meet.

**Modal spells** (CR 700.2). `Ability::modal` holds a `Modal`: how many modes to
choose, whether one may be chosen more than once, and the modes, each with its
own effect and targets. Modes are chosen as the spell is cast, before targets
(CR 601.2b), with `Purpose::Modes`: one pick for each mode, offering only modes
that still have legal targets and, without repeat, modes not yet chosen. Targets
are then chosen for each chosen mode in printed order. The picks are a
`Memo::Modes` of the spell, a `u16` packed in the memo store, so `State` has no
field for them and a copy of the spell has the same modes (CR 707.10).
Resolution runs the chosen modes in printed order. A mode whose targets are all
illegal does nothing, and the others still happen.

**Divided damage.** `Recipients::Divided { spec, total }` deals `total` damage
among up to that many targets, with at least one point for each (CR 601.2d). The
shares are announced as the spell is cast or the ability goes on the stack
(`Purpose::DivideDamage`, one number for each target, none when there is one
target) and stored in `stack_damage`. A target that is illegal on resolution
loses its share (CR 608.2b), and a copy keeps the allocation.

A search of a player's own library can offer a cast of each card a permission
lets them cast while searching (Panglacial Wurm, `actions/search.rs`). The
search reads the library again after each cast, and finding the first card ends
the window.

## 8. Events, replacement effects, triggers, state-based actions (D10)

### 8.1 The event

`Event` is one small `Copy` enum covering only the kinds some cube card can
replace, prevent or trigger on, about thirty: zone change (with its reason:
destroy, sacrifice, discard, mill, exile, bounce, cast, play, die), damage,
draw, life gain and loss, counter placement and removal, tap and untap, token
creation, cast, activate, attack, block, combat damage, target chosen, gain
control, transform, phase out, step and phase boundaries, win, lose. Where the
rules treat happenings as simultaneous, one event carries a set: a Wrath is one
`ZoneChange` with a bitboard of victims, a Wheel of Fortune one `Draw` of seven
per player. That keeps "whenever one or more" and simultaneous-death rules
exact. Flag writes and cache updates never go through events.

An event does not say what made it happen. A recording sink keeps a `Tag` beside
each event it keeps, whose `Cause` does:

- `Rules`: a turn-based or state-based action, or a step of starting the game.
- `Player`: a player's own action, a special action or any step of casting a
  spell, activating an ability or putting a triggered ability on the stack, with
  the spell or ability it casts or pays for. A cost's taps and sacrifices so
  name what they pay for.
- `Effect`: the effect of the spell or ability that is resolving, down to its
  leaving the stack.
- `Object`: the effect of an ability that never was on the stack, a mana ability
  or a static ability's replacement, with its source and the spell or ability
  whose payment the mana ability was activated in.

A cause names a spell or ability by its place on the stack (`StackIx`), since
`State` gives its stack's entries no identity of their own: a field there is
copied in every rollout. A reader follows the stack through two events only a
recording sink ever keeps: `StackArrival` puts an entry on top, and
`StackDeparture` takes the one at its place out, the last event of a resolution
for the spell or ability resolving, which keeps its place until then though the
state has taken it off its stack. The tag is no part of the event, so trigger
matching never reads one.

The tag also says which events are one event of the rules, a group: the
permanents one instruction destroys whoever owns them (CR 608.2f), the actions
of one state-based check (CR 704.3), all the combat damage of a step (CR 510.2),
the permanents of the untap step (CR 502.3), the attackers' taps with their
declaration (CR 508.1f), the taps and mana of one payment (CR 601.2h), and a
permanent leaving with what it had exiled until then returning (CR 610.3). Cards
drawn are not one (CR 121.2). The rules open a group around what they do at
once, and one opened inside another is part of it. A tag has no group number,
only `together`: the event is of the group of the event kept before it. A
resolution that runs again from its start (§7.3) so keeps the same tags as its
run before, which the session relies on to tell the repeats, and `Tag::groups`
numbers a list's groups for a reader. A block declared (CR 509.1) is an event
only a recording sink keeps, `Block`, one for each blocker, together.

### 8.2 The pipeline

For each event a primitive builds:

1. **Proposal** (**R6**). Each replaceable happening builds a typed value before
   it changes the state: a move with how a permanent enters
   (`replacement::Move`), one card drawn, damage (`replacement::Damage`, with
   whether it can be prevented), a destruction, token creation and counter
   placement. Replacement effects rewrite that value; there is no general hook
   on events. A per-kind mask (`Replaces`, at three levels: the game's cards,
   the battlefield now, one face) names who could replace it, so with none the
   proposal is returned as built. The sources are static abilities of objects in
   a zone where they work, entries of the Effects store (prevention and
   regeneration shields) and the entering object's own. A draw is also replaced
   as a whole: `Replaced::DrawOfAny` with `Rewrite::Plus(1)` ("you draw that
   many cards plus one instead") is applied once to a draw instruction before
   its cards are drawn one at a time, and each card's own replacements then
   apply as usual. `ReplacementKind::DrawCount` is in the `Replaces` mask, so a
   game with none pays one test. Two such effects each apply once (CR 614.5).
   `Rewrite::SplitOpponentDraw` ("instead you and that player each draw a card")
   also adds a player who draws, so `replacement::draw_plan` rewrites every
   instruction into one share of cards for each player before any card is drawn.
2. **Ordering** (CR 616.1). Self-replacement effects apply first. Within a
   class, effects whose rewrites are the same data are one candidate; if more
   than one is left, the affected player or the affected object's controller
   chooses (a decision of purpose `Replace`). Each applies at most once to the
   event (CR 614.5, the sink's `applied` list), and the loop collects again
   after each rewrite (CR 616.1f). Prevention is the same loop for damage
   (`replacement::damage`): protection is a layer-6 result, shields are Effects
   entries with what is left of them, and a multiplier against a shield of an
   amount is the one question. An entering permanent's replacements are found
   against the permanent as it would exist on the battlefield (§9). An Aura that
   enters without being cast chooses what it enchants as part of its entry (CR
   303.4f).
3. **Look-back trigger matching** for zone changes off the battlefield,
   capturing LKI (§5).
4. **Execution** of the final event: the actual mutation of `State`.
5. **Trigger matching** for everything else through the same kind of index, then
   enqueueing with the event payload.
6. **Sink.** If a `Scratch` event buffer is attached, the executed event is
   appended for the UI or a replay, with its tag. Search attaches none.

The tag is written from a register in the sink, not at the sites that emit
events. The rules open a scope around what they do (a player's action, a
resolution, a mana ability's effect) and close it on the way out; scopes nest,
as a mana ability activated to pay a cost an effect asks for sits inside that
payment, inside the resolution; and with none open the cause is the rules.
Search pays nothing per event for this and one branch to open or close a scope
or a group: a sink that is off never builds a cause, and the code that records
sits out of line. A resolution run that is discarded (§7.3) drops its tags with
its events.

### 8.3 Triggers

Pending triggers go on the stack the next time a player would receive priority,
in APNAP order, each controller ordering their own non-equivalent ones.
Intervening-if conditions are checked when the ability triggers and again on
resolution. Reflexive triggers ("when you do") are enqueued by the effect that
created the condition. Delayed triggers carry their duration and fire from
step-boundary events, or wait for their source to leave
(`delayed_triggers::fire_on_leaving`).

- **What a card listens to** is `Listens`, a typed set of up to 64 `EventKind`s,
  at the same three levels as `Replaces` (§8.2), so a game with no card of a
  kind pays one AND for it.
- **Abilities outside the battlefield** (CR 113.6). An ability says where it
  works (`Ability::zones`), defaulting from its kind. The game table keeps the
  triggered abilities that work in a graveyard, in exile or on the stack
  (`listener::AWAY`) apart, and matching walks the objects in those zones whose
  card works there; the state keeps no set of them. A library or a hand is
  refused, since a card there may be dealt anew among hidden cards.
- **State triggers** (CR 603.8, Dark Depths) are matched at each state-based
  check. Whether one already waits or is on the stack is found by looking there
  for the same source and ability, so nothing is stored.
- **Look-back** (CR 603.10) reads each leaving permanent's layer results before
  any of the batch moves, so a creature sees the others die with it (§5).
- **Events that name a relation.** `Subject::AttachedTo` makes an Aura's or
  Equipment's ability about the permanent it is attached to, and looks back when
  that permanent leaves (CR 603.10a). `TriggerEvent::Blocks` triggers once for a
  creature however many attackers it blocks (CR 509.1i).
  `DealsCombatDamageToPlayer` says what was damaged (a player, or a player or
  planeswalker) and triggers once for each damage event, and a combat damage
  trigger can refer to the player damaged. `Trigger::draws` can
  `except_first_in_draw_step`, and a draw of three cards triggers three times
  (CR 121.2).

**Events added for the Legacy keystones.**

- `TriggerEvent::PlaysLand` matches the enter event whose reason is
  `Reason::Play`, never a land put onto the battlefield (CR 305.1).
- `TriggerEvent::Miracle` has no listener: `keywords/miracle.rs` queues it from
  `zones/drawing.rs` as the first card of a turn is drawn. Its body is an
  ordinary `Effect::MayCast` of the card, which offers only the miracle cost
  (`Purpose::Miracle`, a yes-or-no about the card).
- `TriggerEvent::PutIntoGraveyard` and `LeavesGraveyard` fire for a card
  arriving in or leaving a graveyard. The second looks back in time (CR 603.10a,
  `stack/trigger/look_back.rs`, `Capability::LooksBackOnLeaving`), so it is
  matched before the card moves.
- `TriggerEvent::CombatDamageBatch` fires once for one or more creatures that
  dealt combat damage together (the initiative's "one or more creatures");
  `Draws` can name the nth draw of a turn (`stack/trigger/draw.rs`) and `Casts`
  the nth cast (`stack/trigger/cast_number.rs`), both reading a count made
  before the trigger is matched.
- `TriggerEvent::Room` carries the room whose ability a venture fired (§4.5,
  `player_marks`). It is about dungeons: the doors of a Room card have
  `TriggerEvent::UnlocksDoor` and `FullyUnlocksRoom`, both matched against
  `Event::DoorChanged` (`objects/room.rs`).
- A delayed triggered ability matches any event, not only a step's beginning or
  its source leaving, and may last for a duration kept in its card data, so an
  entry stores no expiry.

**Triggers granted to every creature.** A granted ability that triggers on a
step (The Tabernacle at Pendrell Vale gives each creature an upkeep payment) is
matched by `stack/trigger/other_zones.rs` `match_granted`, once for each
creature at its controller's upkeep. With k different creatures that would be k
ordering questions and a priority pass after each, so a seat whose profile has
`passes_identical_triggers` (search and rollout seats; never a human's) takes
two shortcuts in `stack/trigger/waiting.rs`: triggers of one grant row with the
same controller and no targets go on the stack in battlefield order without a
question, and two entries of one grant row count as the same trigger when the
seat passes between them. A human orders them as Arena's "Order Triggers" does,
and still answers each payment.

**Library, hand and graveyard effects.** `Effect::Surveil` (CR 701.42) looks at
the top cards, then asks any number for the graveyard and the order of the rest
(`Purpose::Surveil`, shape `Split`); a card surveilled into a graveyard was
neither milled nor discarded. `Effect::Dig` can send the rest of the look to the
graveyard (`LibraryRest::Graveyard`) and can take one card of each type
(`Taken::OneOfEachType`: each picked card stands for one of its own types, and a
card is offered only while the picks can still be given distinct types;
`Purpose::TakeByType`). `Taken::OneOfEachCastNoncreatureType` counts only the
types of the noncreature spells the player cast this turn
(`Purpose::TakeByCastType`). A search can put its card into the graveyard or on
top after a shuffle (`Found::IntoGraveyard`, `Found::OnTopAfterShuffle`), and
`Effect::Shuffle` is a shuffle with nothing moved. A discard is a chosen card
(`Effect::DiscardCards`), up to a number (`Effect::DiscardUpTo`) or at random
(`Effect::DiscardAtRandom`, one event group, no decision), and each triggers
what a discard triggers (CR 701.9). Amass (CR 701.47, `phrases::amass`) creates
the Army token when you control none, asks which Army when two differ, puts the
counters on it and adds the subtype with no end; the token enters as a 0/0
before the counters.

**Events added for the second keystones.** Each new `EventKind` is classified in
`listener/classify.rs`, and an event that did not exist before is built only
behind `t.listens_any().hears(kind)`, so a game with no listener never builds
it.

- `TriggerEvent::BecomesBlocked` and `BlocksOrBecomesBlocked` read the new
  `Event::Blocked`, raised once for each blocking pair. Without a filter the
  first matches once for an attacker however many creatures block it (CR
  509.3c); with one it matches once for each blocker that passes it (CR 509.3d).
- `TriggerEvent::LastCounterRemoved` reads `EventKind::CountersRemoved` in any
  zone, so a suspended card in exile and a vanishing permanent are found through
  `listens_away`.
- `IsDealtDamage` reads the recipient side of `Event::Damage`, for an object, a
  player or either, and for combat damage only or any damage. `Dread`'s "a
  creature deals damage to you" is the same event.
- `BecomesTapped`, `BecomesUntapped`, `GainsLife`, `Sacrifices` (a zone change
  with `Reason::Sacrifice`) and `CountersPut` (optionally of one kind) read
  events that already existed, through new kinds.
- `Cycles` reads `Event::Cycled`, raised as any cycling ability is activated
  (typecycling and landcycling included) with the X paid. `CommitsCrime` reads
  `Event::Crime`, once for a spell or ability that targets an opponent, a
  permanent they control or a card in their graveyard. `CastsOrCopies` reads
  `Event::SpellCopied` and, for the cast half, the cast event. `Transforms` and
  `EntersOrTransformsInto` read `Event::Transformed`. `RingTempts` and
  `ChoosesRingBearer` read `Event::RingTempted`, the second only when a creature
  was chosen.
- `AttacksAlone` is matched from the declaration of attackers and has no kind of
  its own.

**Events added for the Phase bridge keystones.** Three more `EventKind`s (36 to
38\) have no `Event` variant, because their triggers are matched where the act
happens, as `stack/trigger/life_lost` is. Each raise site is out of line and
runs only behind `t.listens_any().hears(kind)`, and `granted_kind` accepts all
three, so a granted ability can listen to them.

- `Acted` is raised at each act of a player: scry, surveil, searching one's own
  library, crewing, saddling, a permanent becoming crewed or saddled, day and
  night changing, and expending. `TriggerEvent::Acts(Acts)` names which acts it
  matches, and `ManaEvent::Expends(n)` is the same kind with a threshold, read
  from the turn tally of mana spent on spells.
- `TappedForMana` is raised where a {T} mana ability of a permanent resolves and
  produces mana. `ManaEvent::TappedForMana` carries whose tapping and which
  permanents (`trigger/mana.rs`), so "enchanted Forest" and "a player taps a
  land" are one entry. A triggered mana ability resolves at once (CR 605.4a).
- `DiscardBatch` is raised once for each discarding player for each instruction,
  cost payment or cleanup step, so "whenever you discard one or more cards"
  triggers once however many cards went (CR 701.9).

Other triggers of that epic read events that already existed. "For the first
time each turn" (`Limit::FirstTimeEachTurn`, valiant) and "do this only once
each turn" (`Limit::DoOnceEachTurn`) are limits kept in
`Memo::AbilityUsedThisTurn` on the source: the first is checked when the trigger
fires, the second at trigger time and at resolution (CR 603.2h). Paired events
such as "enters or attacks" are one trigger with two event kinds.

### 8.4 State-based actions

One routine, run whenever a player would receive priority and repeated until
nothing changes, bounded at 32 iterations: zero or negative life, ten poison,
drawing from an empty library, lethal damage and deathtouch, zero toughness, the
legend rule (a choice), zero loyalty, annihilating +1/+1 against -1/-1 counters,
illegally attached auras and equipment, tokens and spell copies outside their
zones, a saga with enough lore counters, Dark Depths with no ice counters. All
simultaneous actions are one event batch.

## 9. Derived characteristics: the layers (D5)

Base characteristics live in `Object` and `CardTable`. The result of applying
continuous effects lives in `derived`, indexed by battlefield position:

```rust
pub struct Derived {
    pub power: i8, pub toughness: i8,
    pub types: Types, pub supertypes: Supertypes, pub colors: Colors,
    pub controller: Seat,                // the layer-2 controller, which State::controller reads
    pub protection: Colors,
    pub keywords: Keywords,              // flying, first strike, banding, landwalks, intrinsic mana, ...
    pub subtypes: GameSubtypes,          // 128 bits by the GameTable's numbers of the subtypes its cards name
    pub granted: AbilityMask,            // the rows of the table of grants that grant it an ability
    pub lost: AbilityMask,               // the face's abilities this permanent has lost: 16 bits in Small
}
```

- **Grants.** The recompute also writes `State::grants`, one row
  `GrantRow { card, grant, source }` for each effect in effect that grants an
  ability, in the order the layer 6 changes apply: 16 rows in `Small`, 128 in
  `Large` (the width of its `u128` mask), and one past that stalls the game. Two
  permanents that each grant the same ability are two rows. A permanent's
  `granted` has bit `k` for each row `k` that grants it the ability, and its
  `k`th granted ability (`ObjectAbility::Granted(k)`) is that of its `k`th set
  bit. Two rows of one card's same grant are two instances of the ability (CR
  113.2c), offered for activation once.

- **Granted and lent abilities.** Granted mana abilities participate in payment,
  and granted battlefield triggers participate in trigger matching. A grant can
  lend activated abilities from cards in a graveyard or linked exile to a
  filtered permanent; the borrowed ability retains its identity on the stack.
  Filters can depend on counters, and a resolving ability can create a reflexive
  trigger.

- **Widths.** Power, toughness, counters, damage, mana and life use
  layout-dependent widths. When a value exceeds `Small`, the operation stalls
  for replay in `Large` rather than silently truncating it. Layout widths do not
  by themselves guarantee that every intermediate calculation is checked.

- Any mutation that can change a layer result sets `derived_dirty`: a permanent
  entering or leaving, a counter, a floating effect starting or ending, a
  control change, a transform, a chosen color. A static ability may also read
  what no layer writes, as Tarmogoyf reads the graveyards: each face declares
  such inputs (`static_ability::Inputs`), and the zone move marks the cache
  stale for a graveyard only while a permanent on the battlefield reads one.

- The next query recomputes every battlefield object from base, **one layer at a
  time**, because what an effect applies to depends on the layers before it
  (**R5**): copy (1), control (2), types (4), colors (5), abilities (6), then
  characteristic-defining P/T, set P/T, modify P/T and counters, switch (7a to
  7d), then the rules static abilities change for players (CR 613.11). Within a
  layer, effects apply in timestamp order. An effect that affects the permanents
  a filter accepts finds its set against the results so far, and a set is locked
  in when the effect has a part in a later layer (CR 611.2c, CR 613.6), so
  Humility with Opalescence and Oko's Elk come out as the rules say.

- When no continuous effect is active, which is most of a game, `derived` is a
  straight copy of base: one branch.

- **Keyword counters** (CR 122.1b). In layer 6 a permanent's flying, deathtouch
  and the other keyword counters the engine has add their `Keywords` bits, each
  at the timestamp stored on the counter's row, so a later effect can remove the
  keyword and a counter added afterwards wins again.
  `Capability::KeywordCounters` is set when a card of the game can put such a
  counter; without it the layer reads no counters.

- **Ability removal.** `State::has_ability` is the one question every rules
  reader asks about printed abilities: trigger matching, activation, the static
  scan, the replacement lookups, the rule changes and the mana solver. With no
  removal in effect it is one test of a flag the recompute stores. An effect
  that removes abilities also clears the keywords and grants applied before it.
  A removal past the mask's width stalls the game into `Large`.

- **Dependencies** (CR 613.8). In a layer with two or more effects, A depends on
  B when applying B changes whether A exists, what it applies to or what it
  does. Each layer change declares what it writes and each effect what it reads,
  so a layer whose effects cannot affect one another is never searched, and a WU
  mirror game runs no trial. For a pair that might depend, B is applied to a
  scratch copy of the results and A is compared, never looked up in a table of
  card pairs. The effect applied next is the earliest by timestamp that depends
  on nothing still waiting; with every one waiting, the earliest in a loop (CR
  613.8b).

- **Control from a static ability.** Control Magic's "You control enchanted
  creature" names its permanent's controller as layer 2 has it so far, so
  whoever controls the Aura controls the creature. Such a change shows only in
  the layer results, so in a game with such a card (`Capability::StaticControl`)
  each state-based action check compares every permanent's controller with the
  one the check before saw (a memo), and marks one that changed as not
  continuously controlled since its controller's turn began (CR 302.6). The
  check comes before any player can act (CR 704.3).

- **A granted static ability.** An ability granted in layer 6 whose effect
  belongs to an earlier layer is found only after that layer has run, so the
  recompute runs the layers again with the abilities the run before found
  granted, at most three runs, in a game with such a card
  (`Capability::GrantsLayerEffect`).

- **Land types.** A land has the intrinsic mana ability of each basic land type
  it has (CR 305.6), held as keyword bits (`Keywords::PLAINS_MANA` to
  `FOREST_MANA`); setting a land's types (Blood Moon) replaces them and removes
  its other abilities (CR 305.7). `State::intrinsic_mana` is what the mana
  readers ask.

- **Characteristics off the battlefield** (**R8**). An object elsewhere is
  computed when read: its copiable values, its characteristic-defining power and
  toughness, and the continuous effects that reach other zones, kept as a list
  of at most four parts beside the layer results. A game with none pays a length
  test, and there are no per-slot layer results outside the battlefield.

- **Text changes** (CR 612, **R9**). A color word, basic land type or creature
  type inside an ability is a value of a private type (`vellum_card::words`),
  read only through the word changes of the object the ability is printed on
  (`State::words_of`), so a missed reader is a compile error. Layer 3 is no pass
  of its own: words are read through the changes wherever they are read, and a
  permanent whose type line reads otherwise is rewritten before layer 4. An
  ability on the stack keeps the words its source had then, in one of four
  captured sets.

- **As it would exist** (CR 614.12). The replacement pipeline asks how an
  entering object would exist on the battlefield by moving it onto a copy of the
  state and running the recompute there, only for an object whose entry can be
  replaced and only when an effect could change the answer.

- Reads never recompute. Legality checks and state-based actions read arrays.

- Copy effects (layer 1) use copiable values (**R7**): a definition, its face
  and up to three copy exceptions in `Small`. Copying an object copies its
  exceptions and appends the copier's, so a copy of a copy never walks a chain
  (CR 707.9). `Object::card` holds the definition the object has the values of,
  and the card it really is, where that differs, is a memo. A copy of a
  face-down permanent is a face-up token of `FACE_DOWN_COPY`, a nameless 2/2
  every game table holds (CR 707.2, 708.2).

The research found every engine's layer bugs in incremental apply-and-unapply
schemes. Recomputing from base over compact arrays is simpler and, for a game
with at most a handful of active effects, faster.

## 10. Mana (D7)

The engine owns a payment solver. Inputs: the cost after modifiers (generic,
colored, hybrid, Phyrexian, X), the floating pool with its restrictions, delve
and improvise sources, and every untapped mana ability with its produce set, its
own cost and side effects (Lotus Petal, Black Lotus and Lion's Eye Diamond are
consumed; Mana Confluence and the Talismans cost life and Ancient Tomb deals
damage; Mox Opal needs metalcraft; Gaea's Cradle and Tolarian Academy count;
Lion's Eye Diamond's timing restriction stops it paying for a spell being cast).
A color-count prefilter answers "payable at all" for every card in hand on each
priority, and an exact matching runs only for candidates that pass.

Mana products can contain several terms, and an activation can have a mana price
or tap or sacrifice another permanent. The capability-gated rich solver plans a
legal order of activations, paying each price before producing its mana. An
outlet that consumes another permanent is offered as a separate pick, with the
permanent and any color chosen before payment resumes. Outlets are not available
during attack costs, face-up costs, or payment of another mana ability's
priority activation price. Effects can add mana when a qualifying ability
produces mana or multiply its product; a query of what a source could produce
does not include triggered additions.

`Kinds::ColorsOfExiledWithThis` is mana of a color of a card the permanent
exiled with a linked ability (Chrome Mox's imprint). With no such card, or only
colorless ones, the ability makes no mana (CR 106.5). The source reads state, so
it takes the same slow path as `Kinds::CouldProduce`, and a card entering or
leaving that exile marks the mana changed. The player chooses the color.

Convoke taps creatures to pay generic or matching colored symbols; improvise
taps artifacts to pay generic mana. Their picks and ordinary mana sources are
checked together against the remaining cost. The tapped creatures are recorded
for effects that refer to them. `KeepMostPayable` compares plans while
preserving later options, `Greedy` selects a legal inexpensive plan, and
`Manual` offers individual activations and spending choices.

A cost holds its hybrid symbols in `ManaCost::hybrid`, one word whose two top
bits say what the other thirty count, since no printed cost has symbols of two
kinds: two-color symbols (three bits for each of the ten pairs), Phyrexian
symbols or monocolored symbols such as `{2/W}`. The prefilter and the matching
treat a two-color symbol as one that mana of either of its colors pays, and each
hybrid path sits behind one check that the cost has no hybrid symbol, so a game
with no hybrid cost pays nothing for them.

**Monocolored hybrid symbols** (CR 107.4e) are one mana of a color or two of any
type. `Monocolored` counts them by color. The choice of halves stays open until
the mana is paid, so it also keeps the generic mana that a reduction took off
the symbols that will be paid as `{2}`, and the least mana that a minimum
leaves. `Monocolored::ways` lists the costs that the symbols can be paid as, at
most eight for three symbols. A cost can be paid when one of those can
(`mana/monocolored.rs`). A payment asks nothing: `mana::plans_matching` takes
the one whose plan uses the fewest sources, then the one that leaves the most
colors untapped. Each symbol counts two in the mana value, so
`ManaCost::mana_value` is not `ManaCost::total`, the least mana that pays.

**Phyrexian symbols** (CR 107.4f) are held without growing `ManaCost`, which the
state holds by value (`size_of::<ManaCost>() == 12` is asserted). `{B/P}` is
stored as an ordinary symbol of its color, and how many of the symbols are
Phyrexian (up to three, all of one color) is a count in `Hybrid`'s word
(`ManaCost::phyrexian`, `phyrexian_color`, `paying_life`). A cost with Phyrexian
symbols of two colors, a hybrid Phyrexian symbol or more than three of them is
refused when the card table is built. Because `Hybrid::is_empty` is false for
such a cost, it takes the hybrid paths, which find no pair. For each Phyrexian
symbol the player chooses mana or 2 life (`Purpose::PhyrexianCost`, one number
per symbol), in `casting/phyrexian.rs`, and only in a game with
`Capability::Phyrexian`. The rollout pays life only for a symbol it cannot pay
with mana, and only while more than 5 life remains. `Memo::ColorsSpent` records
the colors of the mana spent on a spell, a bit per color, for
`PaidAmount::ColorsSpent` (converge, and Prismatic Ending's mana-value limit).
It is written only in a game with `Capability::ColorsSpent`, and a copy of the
spell has none. An activated ability that reads the colors or the sources of the
mana spent on it (`PaidAmount::ActivationColorsSpent`,
`Condition::ActivationSpentFrom`) keeps them on its stack entry in the place of
its X, which it may not have.

What becomes a decision:

- Among plans that differ only in which lands or rocks are tapped, the solver
  picks one and offers nothing. It picks by one of two heuristics, the only ones
  inside the exact surface, named as such (**D7**):
  - **Wherever search or a player pays**, at tree nodes, in rollouts and in the
    exact profile alike, the plan that leaves the largest set of still-payable
    costs. That is a search over distinct plans. On a mid-game cube mana base,
    say five lands, a Mox and Sol Ring, a three-mana spell has 10 to 20, and
    testing the other costs against each is an estimated 0.5 to 1.5 µs per cast,
    growing combinatorially with Moxen, Signets, Talismans and dual lands.
  - **Under `Payment::Greedy`**, greedily. Each mana source carries a
    flexibility rank in the per-game table (§6.4): fewest colors first, then no
    other ability, then no restriction. Payment taps the least flexible sources
    that cover the colors, in tens of nanoseconds. It always pays legally and
    occasionally taps a source wanted later in the turn. No profile selects it,
    rollouts included: only tests and the reference check run it.
- **Large floating mana pools** (`mana/big_pool.rs`): when a player's floating
  mana pool holds more than 64 total mana in `Large`, the solver pays exact
  colored, colorless, and hybrid symbols from matching floating mana first and
  draws generic cost from unreserved surplus in `O(colors)` instead of
  enumerating `0..=held` across each color.
- **The human's payment** (`Profile::taps_mana`) offers the same plans, but
  picks each one's taps by looking ahead over the rest of their turn: the most
  mana of later costs payable together (two copies of a card count twice), only
  instant-speed costs once no main phase is left before their untap step, the
  land they may still play, and creatures tapped last. Search clears the seat
  below the root, so rollouts never pay for it.
- A decision is offered when plans differ in consumed resources: permanents
  sacrificed, life paid, cards exiled for delve, counters removed, restricted
  mana spent, floating mana left over.
- Standalone mana-ability activations are offered only when timing-restricted
  (Lion's Eye Diamond in response to one's own spell) or when the ability has
  effects beyond mana; otherwise pre-tapping is dominated by paying during the
  cast.
- The profile's `taps_mana` seat, the human, is offered every untapped source's
  mana at priority, one candidate per kind of mana for each set of
  interchangeable objects, so a click taps the land clicked and floats its mana,
  as on Arena. These candidates come last in the list and stop at its capacity,
  and a priority offering nothing else still passes silently. Search clears the
  seat below the root. A plan that taps a source only to leave mana floating
  that source could make again is dominated, so floating mana is spent first.
- A `manual_mana` profile flag turns every tap into an offered choice for a
  human who wants it.

Mana abilities that target are not mana abilities (CR 605.1a): Deathrite
Shaman's first ability uses the stack.

**Mana that remembers.** A mana ability may restrict its mana (the spells it can
pay for, "of the chosen type") and give it a rider, such as "that spell can't be
countered". A player's pool holds up to four entries of such mana in `Small`,
each with its kind, restriction, the chosen type captured as the mana is made
and the source's card. Only a spell's payment reads restrictions. A source of
restricted mana is a class of its own in the solver, and a plan that spends mana
with a rider differs in outcome from one that does not, so both are offered
(**D7**). Spent on a spell, the rider becomes a rule change on that spell.
`Capability::RemembersMana` keeps all of it out of every other game. Mana that a
card counts by what made it ("for each mana from a Cave spent to cast it") stays
in the pool's counts, beside a marker entry that says how much of each color is
marked (`vellum_kernel`'s `mana_memory::marks`, `Capability::MarksMana`).

**Mana abilities that do more than add mana.** `Ability::mana_then` gives a mana
ability a body of its mana and one more effect (Ancient Tomb's 2 damage to its
controller), which is dealt as the ability resolves and can be prevented. A
source whose body does something else is flagged `CLASS_COSTLY` in the solver,
and plans order such sources after the others, so a payment uses one only when
the rest cannot pay. A plan that would take its payer to 0 life is offered last.
A mana ability may also be activated from a hand when its whole cost is exiling
its card (`mana::hand`, `Capability::HandMana`, `Ability::in_hand`): such a card
in the payer's hand is a source of its own class (`CLASS_HAND`), consumed after
every free source, counted by `Funds` and the lookahead, and never a source for
its own cast (`pays_without_itself`).

**Mana for a number of counters.** Some mana abilities remove as many counters
from their source as their controller says, and count them: "{T}, Remove any
number of storage counters from this land: Add {W} for each storage counter
removed this way" (`table::counted_removal`, `mana::counted`). The planner gives
such an ability one activation for each number of counters. Whether a cost is
payable reads only the largest number, because more mana never makes a cost
unpayable. A payment leaves out the numbers that make more mana than the cost
and every price together, refuses a plan that leaves unspent what one counter
fewer would not have made, and of two plans with one outcome takes the one that
removes fewer counters. At priority the player says how many, with the prompt
that X asks (`Purpose::X`). An ability without {T} is an extra source of its
own, activated once.

**Restricted mana in any amount.** Each unit of restricted mana is its own entry
and an unspent unit floats with its restriction. A restriction may also let the
mana pay for abilities (`ManaRestriction::abilities`, a filter checked against
the ability's source while it is on the battlefield), for which `Paying` carries
a bit for each such restriction whose filter accepts the source; the table
numbers those restrictions first and allows at most 32 in a game.
`Filter::Colorless` and `Filter::Colored` read colors after devoid and color
effects. Mana spent as any color to activate an ability does not count
restricted mana.

**The total cost** (CR 601.2f) is computed in one place, in the order the rule
gives: the mana cost or an alternative cost, then additional costs and
increases, then reductions, then an effect that sets a floor
(`casting::costs::spell_cost`). A static cost change is a rule change asked of
the permanents that make it, since its condition ("as long as this artifact is
untapped") is the ability's; in a game whose cards make none, the check is one
test of the table's set. Delve pays generic mana of the locked-in total, after
any floor.

## 11. Combat (D8)

Combat is factored into single picks with legality-aware candidates:

- **Attackers**, one at a time: a creature, then its defender only when a
  planeswalker makes that a real choice, then "done". "Done" is withheld while a
  legal completion would satisfy more requirements, and restrictions are checked
  on each pick. Attack costs are paid during declaration. `Opt::AttackAll`
  selects all interchangeable attackers when the profile permits it, except when
  a defending planeswalker or a combat rule makes grouping unsafe.
- **Blockers**, one at a time: a blocker, then the attacker it blocks. Evasion
  (flying and reach, shadow, menace, landwalk, Questing Beast's restriction)
  prunes the candidates. Requirements are maximized among legal completions,
  including restrictions and menace, so each offered pick preserves a
  completion.
- **Damage.** Current rules have no damage assignment order: a blocked
  attacker's controller divides damage among blockers freely, and trample needs
  lethal assigned to every blocker before any reaches the player. A lone blocker
  without trample is automatic. Otherwise the engine enumerates the distinct
  outcomes, which blockers die and how much reaches the player, and offers
  those. Deathtouch makes one damage lethal. First-strike and regular damage
  steps exist only when a first or double striker is in combat. The first damage
  step records which creatures began it with first strike or double strike, and
  the second step reads that record and who has double strike now (CR 702.4b).
- **Who assigns.** `combat::assigner` answers who assigns a creature's combat
  damage: its controller, except where banding moves the choice (CR 702.22j, CR
  702.22k). A blocker that blocks several attackers divides its damage after the
  attackers have assigned theirs, and each lethal pick belongs to its source, so
  a creature can take damage from several sources.
- **Bands** (CR 702.22), behind `Capability::Banding`. An attack option can
  start a band or join one with the same attack target; each member has a combat
  memo naming its band, and at most one member can join without banding. A
  defender who can block one member blocks the whole band. When banding gives
  the other player the assignment, the damage step offers exact shares for each
  creature and deals them together. "Bands with other [quality]" is a static
  ability holding the quality as a filter (`Ability::bands_with_other`), so
  losing all abilities removes it.
- **Blocking restrictions.** `Governed::BlockedBy` says which creatures may
  block some attackers and how many: never the creatures a filter accepts
  ("can't be blocked by Walls"), only those it accepts ("except by creatures
  with flying"), N or more, at most N, or none with greater power (`BlockedBy`).
  `Governed::BlocksOnly` limits what a blocker can block (CR 509.1b). The
  per-blocker forms are tested where one creature may block another; the counts
  join menace's minimum in the blocker search, whose requirement count (CR
  509.1c) obeys the maximum. Both are tested in the legality of a declaration of
  blockers and set `Capability::CombatRequirements`.
- **Damage assignment.** `Governed::AssignsCombatDamage` makes creatures assign
  combat damage equal to their toughness (Doran, the Siege Tower), none
  (Ophidian), or, if their controller chooses, as though they weren't blocked
  (Rhox) (`Assigns`, CR 510.1a). `combat::assigned` reads the amount everywhere
  combat damage is assigned and in the rollout's combat estimates. The question
  for a blocked creature (`Purpose::AssignAsUnblocked`) is asked in each damage
  step it assigns damage in, of whoever assigns its damage (the defending player
  when a creature with banding blocks it), so those steps run where they may
  pause. A yes is kept as an assignment of the creature to itself in the
  division's lethal picks, so no state is added.
- **Deathtouch** (CR 702.2, CR 704.5h). A creature dealt more than zero damage
  by a source with deathtouch is destroyed by state-based actions, in combat or
  not, reading the source's last-known keywords when it has left. Behind
  `Capability::Deathtouch`, set when a face, token or grant of the game has the
  keyword.
- **Shroud** (CR 702.18). A permanent or player with shroud cannot be targeted
  by any spell or ability, whoever controls it, when it is put on the stack and
  when it resolves. It is tested where protection is (`casting/targets.rs`).
- **Protection from a quality** (CR 702.16a). `Protection` names colors, or a
  filter over the source (`Filter::is_source_quality`): a card type, a subtype,
  "multicolored", a mana value, "spells", or whose object it is, which is
  protection from a player (CR 702.16k). `replacement/protection.rs` tests it
  for damage, attachment, blocks and targets, under
  `Capability::ClassProtection` for anything but a color. The colors and four
  card types have bits in the layer results (`vellum_kernel::protection`). Any
  other quality is read from the face that always gives it to its own permanent,
  or else from a row of the table of grants that names the effect which gives it
  (`State::protection_rows`), so a static ability, a resolving effect and a
  level can each give it, and losing all abilities removes it in order. An
  emblem can give only what has a bit.
- **Special actions.** Ninjutsu (CR 702.49) is an activated ability from the
  hand whose cost returns an unblocked attacker, offered to the attacking player
  in the declare blockers step while an unblocked attacker exists. As the cost
  is paid, `Memo::CostAttackedPlayer` or `CostAttackedPlaneswalker` remembers
  what the returned creature was attacking, so the card enters attacking the
  same one (the planeswalker is held by link, so one that has left is attacked
  by nothing). The memo is written only in a game with `Capability::Ninjutsu`.
  Crew taps creatures one pick at a time until the power requirement is met.
  Unlocking a door (CR 116.2m) is `Opt::Unlock` at sorcery timing, paid through
  the same questions as turning a permanent face up (`objects/room.rs`).
  Exalted, attack triggers (Adeline, Ragavan), combat-damage triggers (Coveted
  Jewel, Etali's poison) and planeswalker damage fall out of the event pipeline.

## 12. Turn structure, budgets and outcomes (D11)

### 12.1 Turns

The turn is a small program of steps: untap, upkeep, draw, main, beginning of
combat, declare attackers, declare blockers, combat damage (twice with first
strike), end of combat, main, end, cleanup. Extra turns queue. Priority passes
in succession with an empty stack advance the step; with a non-empty stack they
resolve the top object. Cleanup discards to hand size, removes damage and ends
until-end-of-turn effects, and repeats if that caused a trigger.

- **The turn as a plan.** A game whose cards cannot change the turn keeps the
  direct step transitions. When one can (`Capability::TurnStructure`), each turn
  begins with a plan of its steps (`vellum_kernel/src/turn/plan.rs`), a 24-entry
  queue in `Small`, filled from `TurnStep::ALL`. An additional step or phase is
  an insertion at the place the rules give (CR 500.8, CR 500.9), and insertions
  after a common anchor play newest first. A skipped step or phase is a removal.
  A step is identified within its turn by its ordinal as played, so a second
  upkeep and a second combat are distinct to the stops, the limits and the
  script; a pass to a scheduled stop uses the entry's identity, which insertions
  ahead of it do not change. An insertion past the queue's capacity is `Full`,
  and the game goes on in `Large`.
- **Ending the turn** (CR 725.1, `turn/end.rs`). Abilities that triggered and
  are not yet on the stack cease to exist, every object on the stack is exiled
  including the one resolving, state-based actions are checked with no priority,
  combat ends and the plan is cut to cleanup. The resolution's transaction
  commits without running its later instructions (`Stop::EndTurn`).
- **Actions from an opening hand** (CR 103.6, `game/opening_hand.rs`). After the
  mulligans and before the first turn, the starting player, then each other
  player in turn order, picks from their hand the cards whose abilities say they
  may be taken from an opening hand (`OfKind::OpeningHand`, an ability that is
  an ordinary effect with an optional condition), and takes them in the order
  picked (`Purpose::OpeningHand`, with a pick of no more cards ending it). A
  card that begins the game on the battlefield or is revealed this way stays so;
  a revealed card is not hidden again as the first turn begins (CR 103.6b). The
  step runs only in a game with `Capability::OpeningHand`, and the rollout takes
  every action offered.
- **Skipping a turn** replaces the start of a scheduled turn, a replacement
  choice that pauses as a step's does (§7.3). Effects that wait for the next
  turn a player actually takes keep waiting. A continuous rule that skips a step
  of the beginning phase removes it just before it would begin.
- **Restarting** (CR 728, `game/restart.rs`). `State::restart` builds a new
  state as `State::deal` does, from the physical cards in the game, including
  cards admitted from a sideboard; the resolving ability's controller starts.
  Carried cards stay in exile through the mulligans and enter together before
  the first untap. Effects, memos, trackers and counters begin empty, and the
  turn limit starts again.
- **Subgames** (CR 730, `vellum_kernel/src/subgame.rs`, `game/subgame.rs`). Only
  `State<Large>` has `outer`: starting a subgame boxes the main game there and
  deals a fresh state from each player's library over the same slots. In `Small`
  the resolution returns `Full`, which widens the game. When the subgame ends,
  the engine takes the main game back, shuffles each main-game library and gives
  the result to the paused resolution as an entry in its record. The state hash,
  layout conversion, cloning and determinization cover the suspended games, and
  the turn limit counts turns across all of them (`State::elapsed_turns`).

The game starts with the London mulligan: keep or mulligan, then the cards to
bottom one pick at a time. A companion is declared before it (§4.3).

### 12.2 Outcomes

```rust
pub enum Outcome { Win(u8), Draw, Stalled(StallReason) }
```

`Draw` is a rules draw: both players lose at once, or a loop of mandatory
actions (CR 104.4b, **R13**). The engine counts resolutions in a row in which no
player chose among several answers; past eight it compares a canonical hash of
the state (`vellum_kernel::repeats`, which reads incarnations and timestamps as
ranks) with one it stores at each power of two, and a match is a draw. `Stalled`
is the engine giving up, with a named reason, and it is distinct so that logs,
tests and search statistics never confuse the two.

### 12.3 Budgets

Defaults, overridable per profile: 500 decisions and 2,000 trigger resolutions
per turn, 200 turns per game, 32 state-based iterations per check, and the
capacities of §4.2. Running out is `Stalled`. Search scores it as 0.5 unless an
evaluation says otherwise; every test treats a stall as a failure; benchmarks
report stall rates. A player game that runs out of a capacity of `Small` goes on
in `Large` instead (§4.1). In debug builds the `Full` that stalls a game records
the line that made it (`Full::here`, and `Fixed::push` reports its caller), and
`Scratch::capacity_stall` returns it, so a test that fails on a stall names the
capacity that ran out. A player game also lifts the decision and turn budgets to
their counters' maximum (`Limits::PLAYER`), since a human can always concede;
search below it plays under the defaults again, or that much room past where the
game stands once it has gone past one (`Limits::search`). The session checks the
default budgets of a player game itself after each step the engine plays: the
first time the game passes one, it journals the budget and the turn and records
them in the replay's optional `stalls` field (`Game::stalls`), once per game and
budget, and the game goes on. The state-based iterations budget, which a player
game keeps, still ends it, and is reported the same way.

The cube has long loops: Underworld Breach recasts Lion's Eye Diamond and Brain
Freeze from the graveyard until a library is empty, one cast at a time. Under
per-decision budgets a search undervalues such lines. The fix is a later profile
meta-action that proposes a loop and a count as one decision in the spirit of
the rules on shortcuts, executed as that many real activations. It remains
future work and is not part of Milestone 1. The human-side shortcut for known
combos is built (§20, "Known-combo shortcuts").

### 12.4 The format and other modes

`GameTable::format` gives the rules the shape of a game, a `Format`
(`vellum_kernel/src/format.rs`, **P10**): the seats and teams, starting life and
opening hand, the mulligan, who skips the first draw, the turn's steps, land
plays, the hand limit, which zones each player has, the roles of a player's
decklists and the losses. Constructed is built in. A mode supplies a checked
`FormatRules` value through `Format::new`. It specifies the seat range, starting
life for all players or by seat, zones, mulligan, deck roles and size limits,
the commander damage and poison limits, who starts, and the teams. The opening
hand size, hand limit, turn steps and land plays remain constants. `zones()`
distinguishes per-player zones from a shared library and graveyard. `decks()`
says which lists to expect, including commanders and companions. What a rollout
needs of the format is copied into the state at the deal: whether the zones are
shared is `Zones::mask` (§4.3), and no hot path reads the format. The rules read
the starting life, opening hand, mulligan, first draw, hand limit, land plays,
losses and seats. Nothing reads the turn's steps (the plan fills from
`TurnStep::ALL`).

`Teams::Of` names the team of each seat and turns on each option of the team
rules by itself, so teams may differ in size and need not sit together.
`vellum_module_testing::teams` states each team format of the Comprehensive
Rules with these options. The rules read who is on whose team, and a team wins,
loses and leaves together as its options say (`sba::losses`): a player who loses
takes with them everyone `State::lose_together` names, the game ends when the
players left are all on one team (`State::outcome_after_loss`), and
`Outcome::Win` names one player who stands for the team (`State::winners`). The
rules also play the turn structure, the priority and the combined attack and
block of shared turns. Casting, step triggers and combat damage in a shared
turn, who starts and handing creatures to a teammate are stored but not yet
played.

Where a team shares its totals, the record of each of its players holds the
team's life total and poison counters, and the kernel's mutators write every
change to all of them, so whoever reads a player's life reads the team's (CR
810.9a). The events and the counts of this turn still name the one player it
happened to. `State::check_invariants` holds that the records agree. What the
players of a team lose in one event is compared together with the total before
it (`Sink::teammates_lose`), as by Worship and Enduring Angel.

With shared turns `Turn::active` is still one seat, the primary player of the
active team. Rules code asks `State::is_active` whether it is a player's turn,
and loops over `State::active_players` for what each of them does
(`vellum_kernel/src/turn/shared.rs`). `State::next_player` and
`players_in_turn_order` go team by team, also when an effect has reversed the
turn order. What waits for a turn of a player (an extra turn, a skipped step or
turn, control of the turn) is stored for the primary player, and passes to the
next one when that player leaves. These choices settle what the rules leave
open:

- A team's primary player is its first member in seat order who is still in the
  game (`State::primary`), so `Format::new` refuses a team that takes its turn
  together across the last seat and the first.
- Two teammates sit next to each other when nobody still in the game sits
  between them (`State::sees_hand_of`).
- A player who can't lose the game stays in it when the leader of their team
  loses or concedes, because an effect that says "can't" takes precedence (CR
  101.2). An effect that replaces a loss, such as Exquisite Archangel's, also
  keeps them in it when the leader loses, but not when the leader concedes,
  since a concession is made outside of any resolution or check.
- Where one player proliferates onto several players of a team that shares its
  poison counters, the first of them in seat order gets the one poison counter
  that the team gets (CR 701.34b).
- Where totals are shared, a team has one loss. If several members have an
  effect that would replace it, the first of them in turn order does so.
- The player `Outcome::Win` names is the first in seat order of those still in
  the game, and takes the ante.
- Where teammates may act in any order, they act in seat order from the primary
  player: they draw, choose what untaps and discard so, and a team that has
  priority is asked so, also after a teammate has acted
  (`State::give_priority`).
- They declare attackers so too, as parts of one declaration
  (`vellum_rules/src/combat/shared_attack.rs`, CR 805.10b). The requirements and
  restrictions are checked over the creatures of the whole team. A player may
  finish while a teammate who is still to declare can make the attack legal, so
  the first of them can leave the second with a creature that has to attack.
  Then the attackers tap, each player pays for their own in seat order, and the
  attack is announced once. An attacker whose cost its controller can no longer
  pay, because a teammate's payment used what it needed, doesn't attack.
- A limit that one player's attack has is one on the attack of their team, and a
  band is of creatures that one player declares.
- Each player of a defending team declares blockers for their own creatures, in
  the same order, as parts of one declaration (`vellum_rules`'
  `combat::block_team`). A player may finish when the teammates who still have
  to declare can complete a legal block, which may then leave those no choice.
  Costs to block are paid once the last of them has declared, and a player who
  refuses to pay takes back the whole team's blocks.

The shared-deck format follows the rules Wizards of the Coast published with the
Secret Lair Dandân deck (magic.wizards.com, 2026-03-15): 20 life, seven-card
hands, a library and graveyard that "your" means for both players, the caster as
the owner of a spell or permanent, simultaneous draws dealt one at a time from
the active player, and a free mulligan for a hand with fewer than two land cards
or fewer than two nonland cards, until the player's first regular mulligan. Its
game has no sideboard and its deck is `decks::FORGETFUL_FISH`. The sections
below say how the engine carries it.

- **Storage and membership** are in §4.3. A shared game's cards take slots
  `0..n` in order, so `GameTable::deck(P0)` is the shared list and `deck(P1)` is
  empty, and a slot's range says nothing about an owner. A restarted game and a
  subgame of a shared game are shared games. Every place that walks each
  player's library walks the shared one once: the deal, `restart`,
  `deal_subgame`, `chance::settle_all` and `chance::adopt_unknown`.
- **Ownership.** A card at rest in a shared zone has no owner. `Object::owner`
  returns `None` and `State::has_owner` is false. The stored base controller is
  `Seat::P0`, so equal positions hash equal. `State::base_controller_at` reads
  only battlefield positions, which always have a controller.
  `State::controller_or_owner` returns the controller of a permanent or spell,
  the owner of another card, or `None` for an unclaimed shared card.
  `State::claim(slot, player)` gives a card to the player who is about to take
  it, `State::disown` undoes a claim for a move that did not happen, and
  `State::draw` claims what it draws. `State::move_object` resets both fields as
  a card enters a shared zone, after everything that depends on the old owner.
  Code that needs the player a card came from reads it before the move: the
  "whenever a player discards a card" trigger (`TriggerEvent::Discards`) takes
  the discarder from the event, not from the card.
- **The taker.** The player who takes a card out of a shared zone is the
  *taker*: the player an instruction names as doing it, otherwise the controller
  of the spell or ability; the payer for a cost; the caster or player for a cast
  or land play. The zone-change pipeline (`move_ordered` in
  `vellum_rules/src/replacement/event.rs`, in a `SHARED` instance that only a
  shared game runs) claims each card for `Entry::controller`, or else for
  `Sink::taker`, before it prepares the move, so everything that reads
  `entry.controller.unwrap_or(owner)` reads the taker. A card whose move a
  replacement prevents is disowned again. `zones::move_to_by` and `move_all_by`
  set `Sink::taker`; a batch that takes a card from a shared zone with no taker
  panics in a debug build and goes to the active player in a release build. "Its
  owner" of a card in a shared zone is the player who performs the instruction.
- **A shared zone is each player's zone.** `State::holds(player, slot)` answers
  whether a card is in a zone of that player's, from the membership sets, in
  both formats; rules ask it, never `owner() == player`.
  `State::zone_owners(zone)` gives the seats that hold distinct zones of a kind,
  `Seat::P0` alone for a shared library or graveyard, so a shared library is
  shuffled once and a shared graveyard is counted once. Either player may use an
  activated ability or a permission to cast that works from a shared graveyard,
  and is its "you". A triggered ability that works there (`trigger::away`) is
  matched once for each player. `Filter::Owned` matches a card in a shared zone
  for every player, and the active player arranges the cards of a merged
  permanent that go to a shared zone together.
- **The free mulligan** is a third candidate of the keep-or-mulligan decision,
  offered only when `may_free_mulligan` (`vellum_rules/src/game/start.rs`) holds
  for the hand. It draws seven again and puts nothing on the bottom.
- **What a test-deck game pays.** The masked list reads and the one test of the
  mask in each zone move cost it between 0.01% and 0.03% of its instruction
  count, and `size_of::<State<Small>>()` is unchanged. A compile-time parameter
  of `Layout` would have compiled the rules and the search twice more to save
  that, so the zone rule is a byte of the state. A rule that only a shared game
  needs sits behind the mask or in a `#[cold]` function.

**Commander** (CR 903) seats two to six players, each with a 100-card deck led
by a commander, at 40 life. The format's `seats()` is a `SeatRange` (2 to 6 for
constructed and Commander, exactly 2 for the shared deck), and
`GameTable::for_seats` builds a table of that many seats; a table that seats
more than two, or has commanders, only fits `Large` (`Misfit::TooManySeats`,
`Misfit::Commanders`). A game of two in `Small` is unchanged: every hash, and
`size_of::<State<Small>>()`, are as before seats grew. The product plays two to
four seats (humans and AI seats, or all AI); five and six run but get no AI or
layout tuning.

- **Seats and turn order.** A `Seat` is `P0` to `P5` (`Seat::MAX`).
  `State::players()` is everyone still in the game, `State::seated()` everyone
  dealt in. `next_player` and `players_in_turn_order` walk ascending seats,
  wrap, and skip a player who has left. Rules ask for `opponents_of` and
  `defending_players`; the `two-player` check refuses the old shortcuts.
- **The command zone.** `Zone::Command` holds a commander that is not on the
  stack or the battlefield. A commander starts in a slot of its owner's deck
  past the library's (the `deck_len + i`th), so no shuffle or redeal moves it,
  and is in the command zone as the game begins. A player's color identity is
  fixed in the table before the game (`GameTable::commander_identity`, CR
  903.4a).
- **Two commanders.** A seat may have two commanders that a partner ability
  pairs, such as "Choose a Background" (CR 702.124). `validate_commander` in
  `engine/crates/vellum_card_names/src/commander.rs` checks the pair and the
  other 98 cards. The table holds the pair's combined color identity, and the
  casts and damage are counted for each commander alone.
- **Casting and the tax.** A commander is cast from the command zone like a
  spell cast under a permission from exile, and costs {2} more for each earlier
  cast from there (`vellum_rules/src/casting/commander.rs`, CR 903.8). The casts
  are counted per commander in the `Command` store.
- **Returning.** A commander put into a graveyard or exile may be put into the
  command zone as a state-based action, and one that would be put into a hand or
  library may go there instead, as a replacement effect (CR 903.9a, 903.9b,
  `vellum_rules/src/zones/command.rs`). Both ask the owner one yes-or-no
  question.
- **Commander damage.** Combat damage dealt to a player by a commander is
  counted by commander and by player; 21 from one commander is a loss
  (`LossCause::CommanderDamage`, CR 903.10a, 704.6c). The format's `Losses`
  carries the 21, and `None` in other formats.
- **Combat among several players.** The attack declaration names a defending
  player or planeswalker for each attacker (`Opt::AttackPlayer`, CR 506.2a,
  802.2), each defending player declares blockers (802.3), and damage is dealt
  to each defender. The decision-per-turn limit of a game scales with its seats.
- **Leaving.** A player loses or concedes, and in a game that goes on they leave
  it (`vellum_rules/src/game/leave.rs`, CR 800.4): the objects they own go to
  `Zone::Nowhere`, effects that give them control end, what is left under their
  control is exiled, their triggered abilities are never put on the stack, and
  priority and decisions pass to the next player in turn order. A designation
  such as the monarch passes on first. Everything this reads sits behind
  `State::has_departures`, which is false in `Small`, and the leaving code is
  `#[cold]`. A game of two ends instead.
- **The cost.** A game that does not use Commander or leaving pays only the
  layout types of §4.1; the count gate measures it.

**Ante** (CR 407) is a table option rather than a `Format` value, turned on by
`GameTable::play_for_ante` (`vellum_kernel/src/table/ante.rs`). A deck or
sideboard containing an ante card cannot be dealt unless the option is set
(`Misfit::NeedsAnte`, CR 407.3). Only `Large` deals a game for ante
(`Misfit::Ante`), and the shared-deck format refuses it (`Misfit::AnteShared`).
Before the opening hands are dealt, `ante` in `vellum_rules/src/game/start.rs`
moves the top card of each player's already shuffled library into `Zone::Ante`
in turn order (CR 407.2). `State::set_card_owner` changes a card's owner for
good without changing a permanent's or spell's controller, and marks the slot in
`AnteZone::given` so invariants know a deck slot may belong to another player
once a card has changed owner. A shuffle moves each card's first owner
(`State::first_owner`) with its identity; restarts keep first owners
(`State::keep_first_owners`, CR 728.2) and ending subgames transfer changed
owners back to the outer game (`State::keep_subgame_owners`). When a game ends,
`State::settlement` returns `Vec<CardTransfer<L::Card>>` listing every card
whose owner changed, including ante cards transferred to the winner (none on a
draw), and excluding tokens and copies. The game only reports that change;
nothing in the engine keeps it.

What each other mode would still need ("value" means a value an existing getter
of `Format` would return). The modes not built yet are to be modules, whose
hooks and side piles take the place of new kernel code where they can
([Vellum modules](modules.md)):

| Mode             | Values of `Format`             | Still to build                                                                                                             |
| ---------------- | ------------------------------ | -------------------------------------------------------------------------------------------------------------------------- |
| Commander        | `modules/commander`            | Nothing: built, as described above                                                                                         |
| Two-Headed Giant | Teams of two (`TeamRules`)     | Casting, triggers, attacks and blocks in a shared turn                                                                     |
| Planechase       | None                           | A planar `DeckRole` variant; the planar die as a special action; plane and phenomenon cards as objects in the command zone |
| Archenemy        | One against many (`TeamRules`) | Casting, triggers and attacks in a shared turn; a `DeckRole` variant for a scheme deck; scheme cards                       |
| DanDân           | `modules/dandan`               | Nothing: built, as described above                                                                                         |

A subgame and a restart each take one starting player and carry no seat count,
and the sideboard is per seat, keyed by `DeckRole::Sideboard`.

## 13. Hidden information (D9, D19)

**Decklists are public.** Both players know both decklists, so hidden
information is only where the known cards are: in hands, in library order and
face down in exile.

Slots are public handles. Both players see that the object in slot 17 moved from
a hand to the top of a library; what is hidden is which card sits behind the
slot.

- `knowledge[p]` is a bitboard: player p knows the identity in slot s. It is
  updated only at chokepoints: draw, look at, reveal, cast, play, face-down
  exile, and the search and tutor primitives. Thoughtseize sets the caster's
  bits for a whole hand; Jace, the Mind Sculptor's +2 sets its controller's for
  a library's top card; Gitaxian Probe and Elite Spellbinder look at a hand,
  Collective Brutality reveals one, and all three set bits the same way.
- **Shuffling rebinds identities among the shuffled slots** and clears their
  knowledge bits, in addition to reordering. Without the rebinding, the owner of
  a Brainstormed-back Ponder would know where it went.
- **A card's identity is settled as a player first learns it.** Every chokepoint
  above calls `chance::settle` first, while no player knows the card yet. Live
  play keeps what the deal and the shuffles put there and records it; a replay
  swaps in the recorded card from another slot of the same owner and zone that
  no player knows, the move a shuffle's rebinding makes (§14).
- Face-down exile (Memory Jar, Shelldock Isle) is a known-to-owner slot in
  exile; cards exiled face up are known to both. A face-down permanent (a
  manifested card) is a known-to-controller slot on the battlefield whose face
  is `FaceIx::DOWN`, a 2/2 with no text; it is revealed as it leaves.
- **Observation** is a borrowed view of the state for one viewer.
  `Observation<'a>` wraps `&State` and the viewer, and its accessors mask on
  read: a slot the viewer does not know reads as `card = UNKNOWN`, with the
  fields that could betray it hidden. Agents and rollout policies receive views
  only, at about one bit test per masked read. A masked copy would cost about
  170 ns per decision, over 10% of the decision budget, and a third 20 KiB
  buffer in the 64 KiB L1 of a Performance core. The UI receives an owned masked
  copy built from the view, so the webview never holds a `State`.
- **Determinization** takes an Observation and an RNG and deals the unknown
  remainder of each decklist into that player's unknown slots, keeping
  everything the viewer knows. With public decklists the candidate multiset per
  hidden group is exact, so no belief model over the cube is needed. In a shared
  game seat 0's list is the one shared list and seat 1's is empty, so the same
  loop deals the shared list, minus the cards the viewer knows, into every slot
  the viewer does not know, across the shared library and the opponent's hand in
  one pass. Knowledge stays a bitboard for each player: a player who put a card
  on top of the shared library knows it there, and still knows it in the
  opponent's hand after they draw it. A `chance::Random::Reveal` names the taker
  as `owner` when a card is revealed by leaving the library (it is claimed
  first), and `Seat::P0` when it is revealed in place, as a look or a scry is.
- **Hidden picks** (CR 101.4a, **R12**). When each player picks a card from a
  zone the other cannot see, as Show and Tell asks, the question is asked of
  every player and never answered silently, since which cards pass the filter is
  hidden too. The answer is recorded as the slot picked, and determinization for
  the other player deals that slot a card the filter accepts.
- **Face-down spells** (CR 708). A card cast face down (morph, or any creature
  card through Illusionary Mask) is a nameless 2/2 spell at `FaceIx::DOWN` that
  only its controller may look at, and enters face down. It is revealed when it
  leaves the stack or the battlefield and when the game ends. The hidden search
  deals an opponent's face-down card from what its cast showed: a morph has
  morph, and a card cast through the Mask is a creature card.
- **Suspended games** (§12.1). A determinization samples hidden cards in the
  active and suspended games alike, keeping each game's recorded knowledge.
- **The information-independence test** runs in CI: the same agent must make
  identical decisions from the full state and from a re-determinized one over
  many games, which catches a leaking accessor.

Leak checklist carried over from the research: the RNG seed, ID allocation
order, true library order, and any accessor that returns an opponent's hidden
zone.

## 14. Determinism, randomness and hashing

- `Rng` is two SplitMix64 streams inside `State`: one for shuffles and deck slot
  assignment, one for everything else (coin flips, random discards, random
  bottom orders). Separate streams keep shuffle outcomes stable across replays
  whose other random events differ. Search gives each copy a derived seed so
  sibling rollouts diverge.
- **A save records what chance produced, not the seed** (save format 3). The
  session lends the engine a `chance::Chance` through the sink of the calls that
  play its game on; search never does, and pays one branch per chokepoint. It
  records chance outcomes after the log entry they followed: each card a player
  first learns (§13), each coin flip's winner, each random pick's owner and
  card, and each thrown card's release, whether a person or an agent threw it.
  It stores the play-first flip's winner in the file header. As each entry plays
  out, replay deals the recorded first-seen card, uses the recorded flip result,
  lands the recorded release, and picks a candidate that matches the recorded
  card. A random discard samples the affected hand without replacement, moves
  the cards together and reports their moves in pick order. Search samples from
  its determinized hand and learns each discarded card when it changes zones. A
  shuffled library's order never matters until one of its cards is revealed, and
  a random bottom order settles the same way. An outcome chance cannot
  reproduce, one the game makes that the record lacks, or one the record has
  that never happens stops the replay at its turn and step. Slot numbers are
  random too (the deal and each shuffle choose them), so no tie the engine or
  session breaks for a player may depend on them: a save must replay the same
  under another seed.
- No `std::collections::HashMap` with `RandomState`, no wall clock, no statics
  with interior mutability, no thread-locals. A test greps the engine crates for
  the banned types, as Arcana does.
- A replay is `(decklists, seed, choices, chance)`. Replaying one on the same
  build reproduces the game bit for bit, and a scenario can be cut from a
  replay. Since save format 2, each choice is recorded by what it does (who
  decided, the turn and step, the kind of decision, and the candidate by rules
  terms: cast this card, attack with that creature, target that player, in the
  position the question is asked in), with its old index kept only to break
  ties. Since format 5 an object also names its owner where another player
  controls it, and whether the other player knows a card in a hand or library; a
  version 4 answer's objects are marked as named before that, and match either
  way. Since format 6 a permanent also names whether it is a token or summoning
  sick, its counters, damage and place in combat, a trigger which of its
  source's triggered abilities it is, and an answer among alike permanents its
  place in battlefield (or graveyard) order, which a later answer may depend on;
  version 5 answers match either way. A later build replays it though candidates
  moved, and goes on where record and game part only if the rules leave nothing
  to choose: one candidate, a priority passed unasked, or a pass no priority
  asks. Anything else stops the replay at the turn and step.
- **A save records the board as each turn begins** (save format 4,
  `vellum_session::checkpoint`), taken as the upkeep begins: each zone's cards
  by name (the library as a count and the cards someone knows in it), life,
  tapped, summoning sickness, counters, damage, attachments, exile links, faces
  and who knows each hidden card. A replay compares each turn's board with the
  record's; a difference is divergence, reported with the turn and the first
  difference. Interchangeable things are not differences: like permanents in
  another order, a graveyard's order and a noncreature's summoning sickness,
  which slot-order ties can move. Where a replay stops (an answer no candidate
  does, a reveal it cannot deal, a board that differs), the game is rebuilt from
  the latest board the replay reached at or before that turn:
  `State::begin_before_turn` puts the board as it stood once the turn before
  ended, and the engine begins the turn again. The rebuilt save records that
  board (`from`) and logs from there. What lasts past a turn's beginning off the
  board (an effect, a delayed trigger, a permission to cast) is not recorded:
  `State::off_board` names it in the checkpoint, and that turn refuses to
  rebuild rather than rebuild wrong.
- **Console changes are replay entries** (save format 19). `Entry::Edit` records
  a direct kernel edit and its `with_rules` flag. An `EditObject` identifies the
  original object by owner, zone, position in that zone's deterministic order
  and printed card name. Replay resolves that address and verifies the owner and
  name before applying the edit. `vellum_kernel::edit::apply` performs the
  mutation outside the rules. `Game::edit` accepts it at a human decision or
  while stopped, rebuilds derived state, checks invariants and replaces the open
  decision. By default it skips triggers and state-based actions. With
  `with_rules`, it runs state-based actions where applicable and resumes normal
  play.
- **Rewind cuts the log at a human answer or turn checkpoint.** `--reroll`
  appends an `Entry::Reseed { seat, seed }` for each agent to reset its search
  RNG. `--reshuffle` appends `Entry::ChanceReset { seed }` to reseed game chance
  and shuffle unseen library cards while preserving known positions. Replay
  applies these entries at the rewind point. A direct edit, reseed or chance
  reset marks the save `edited`. Older saves default to `false`.
- **Save recovery keeps prior copies.** The session writer keeps three rolling
  generations (`<name>.json`, `<name>.1.json`, `<name>.2.json`). Resume tries
  older generations when a newer one cannot be restored and moves unreadable
  generations aside. A console rewind keeps a separate copy of the previous save
  as `<name>.before-<n>.json`.
- **Old saves are migrated** (`vellum_session::migrate`). A save names its
  format version, and loading runs it up a chain of migrations, one per version,
  each on the file's JSON, to the format the build writes. Versions 1 and 2 lack
  what later formats record, so their migrations replay the file on the build
  and record it again; they fail where it no longer replays. A change that
  breaks a save adds a migration or, for a save of the frozen corpus that no
  migration can carry, an entry in `data/save-breaks.json` naming where it stops
  matching and why, in the same commit.
- **A save states the rules it is played by** (`vellum_session::replay`). The
  rules of Constructed, Dandân and Commander have a frozen name each. Since save
  format 24, any other rules are an object with every field of `FormatRules`, so
  a mode needs no name of its own to be saved. A new field of `FormatRules`
  needs a new save format, whose migration adds it to such objects. A file is
  refused when its rules have a field this build doesn't know, lack one, or
  contradict each other (`Format::checked`), and the message names the reason.
- **A frozen corpus of saves stays playable** (`vellum_session::corpus`,
  `vellum_session_tests/tests/saves/`): gzipped saves of every age, only ever
  added, which `tests/corpus.rs` holds to three levels without rebuilding
  (`Game::replay_exactly`): each replays to its end, matches every board it
  recorded, and ends with the same winner on the same turn (`endings.json`). A
  save on the breaks list is held to its listed entry. `just freeze-saves`, run
  weekly or so, plays seeded games of the cheap agents and freezes a small set
  covering every implemented cube card played, cast or activated and every kind
  of decision, printing what it reached; `--replay FILE` freezes one game.
- **Perturbations prove a save depends on none of the engine's internals**
  (`vellum_session::perturb`, test-only hooks on one thread that reach only
  replay and game setup): the seed derived another way, each decision's
  candidates reversed or shuffled before matching, and each deck dealt into its
  slots last first (`State::reverse_deck_slots`). The corpus replays at all
  three levels under each, from the format that made it so (3 for the seed, 6
  for the rest: older answers name too little to tell some objects apart). Each
  hook breaks a save of indices (version 1), so none passes by doing nothing.
  Batches of objects move in battlefield, then library, then name order, not
  slot order, so cards put into a graveyard together lie in an order no seed
  decides.
- `State` implements `Hash` over its fields, computed on demand for tests,
  divergence checks and the first transposition tables. The mutation chokepoints
  are placed so an incremental Zobrist hash can be added without touching card
  definitions if transposition tables earn it.

## 15. Restriction profiles

A `Profile` restricts which decisions are offered and sets budgets. The exact
profile offers everything §7.2 describes. Search profiles, used at tree nodes
and in rollouts, shrink it:

- **Smart stops** (**D18**). A player gets priority only at a stop: their own
  main phases, after attackers and after blockers are declared, the opponent's
  end step, and whenever the stack is non-empty. Elsewhere both players pass
  silently. A turn has 8 to 10 steps in which both players get priority, and a
  player holding a fetchland or an instant turns most of those 16 to 20 passes
  into decisions; smart stops bring a turn from about 20 to 25 decisions to
  about 8. Lines that need another stop, such as a Brainstorm in the upkeep
  before a draw, are lost unless the stop set adds them.
- The default damage division, all triggers ordered by rule, X capped, and
  attacks on the player only.
- Per-seat `group_picks` groups interchangeable attackers;
  `passes_identical_triggers` passes priority between identical triggers. Search
  enables both; a human seat does not.
- In rollouts only, mid-resolution choices answered inline by the rollout policy
  (§7.3).

Every profile is sound in the sense that any line it produces is a legal line of
the real game; it may miss options, which is a search-quality question, not a
correctness one. A profile that restricts the opponent's options makes the
searcher optimistic, which is tuned, not fixed.

## 16. Crate map (D12)

| Crate                   | Holds                                                                                                                                                                                                                                                                                                                                                                                                                                                                             | Depends on                                                                                             |
| ----------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| `vellum_card`           | The card vocabulary: `CardDef` and the definition types, filters, costs, and effect data (`Effect`, `Objects`, `Players`, `Amount`, `Condition`) with its `const fn` builders and the facts the AI derives from effect data (`facts.rs`)                                                                                                                                                                                                                                          | nothing in the workspace                                                                               |
| `vellum_card_text`      | The renderer that turns a definition back into rules text, for tools and the UI. Cards, the kernel and the rules do not depend on it, so an edit to its wording compiles none of them                                                                                                                                                                                                                                                                                             | `vellum_card`                                                                                          |
| `vellum_card_mutants`   | Each neighbour of a card definition (one node replaced), which `vellum_cards::mutation` plays a card's scenarios with. It is compiled without optimization                                                                                                                                                                                                                                                                                                                        |                                                                                                        |
| `vellum_kernel`         | `State` and its layouts, slots, bitboards and fixed queues, the zone-move and chance chokepoints, invariants, decisions, events and their sink, `GameTable`, the Observation view and determinization; its `lib.rs` is the contract for how other crates read and write the state                                                                                                                                                                                                 | `vellum_card`                                                                                          |
| `vellum_rules`          | Events' pipeline, layers, mana, combat, turn structure, casting, the rules library (free functions over `Game` and `Resolution`, in modules named for the Comprehensive Rules), the interpreter of effect data and the `CustomBody` escape hatch, with their tests (in `vellum_rules_*` packages); it re-exports the card vocabulary (`card`) and the kernel's layouts, profiles and events through `layout`, `profile` and `replacement::event`, and no other part of the kernel | `vellum_card`, `vellum_kernel`                                                                         |
| `vellum_engine`         | The facade other crates import until the last caller has moved: one `lib.rs` that re-exports `vellum_rules` and the kernel's modules at the paths they had as one crate, and calls them for the `Small` layout, so that this crate holds the compiled rules for it                                                                                                                                                                                                                | `vellum_engine_large`, `vellum_kernel`, `vellum_rules`                                                 |
| `vellum_engine_large`   | The compiled rules for the `Large` layout, which `vellum_engine` re-exports as `large`. The layouts have a crate each so that two cores compile them side by side                                                                                                                                                                                                                                                                                                                 | `vellum_kernel`, `vellum_rules`                                                                        |
| `cards/<set group>`     | One file per card, `<set>/<card>.rs`, by first printing: a crate per group of `data/set-groups.json` that has a card file or a card complete from the store (`cards_1993`, `cards_2024_h1`, ...; `just card crates` writes them). Its build script writes its module tree, `CARDS`, `SCENARIOS`, `STORE_CARDS` (keyword-only creatures defined from their store records, with no file) and the `names` its files use                                                              | `vellum_card`, `vellum_card_shared`, `vellum_scenario_types`                                           |
| `vellum_card_shared`    | What card files share: tokens several cards create, the scenarios' prop cards                                                                                                                                                                                                                                                                                                                                                                                                     | `vellum_card`                                                                                          |
| `vellum_card_build`     | What those build scripts run: lists card files and set crates, finds each file's card in the card store, writes the generated sources and printed faces                                                                                                                                                                                                                                                                                                                           | `vellum_card_store`                                                                                    |
| `vellum_card_library`   | The rules library's hand-written scenarios (`vellum_cards/src/library`), compiled apart from `vellum_card_checks` at `opt-level = 0` so library edits do not rebuild the generator and edits to `vellum_card_checks`, `vellum_card_text`, `vellum_card_mutants` or `vellum_kernel` do not recompile or optimize 159,000 lines of static scenario data                                                                                                                             | `vellum_card`, `vellum_card_names`, `vellum_card_shared`, `vellum_engine`, `vellum_scenario`           |
| `vellum_card_checks`    | The scenario generator and the checks that play them, which `vellum_cards` re-exports and supplies with the cards as the program runs (along with `vellum_card_library::library`). Its sources are in `vellum_cards/src` (root `checks.rs`). No set crate is below it, so a card edit does not compile it                                                                                                                                                                         | `vellum_card_library`, `vellum_card_mutants`, `vellum_card_shared`, `vellum_engine`, `vellum_scenario` |
| `vellum_cards`          | The generated registry over every set crate (`CARDS`, `scenarios()`, crate by crate, then set, then file), `names` and the decklists (re-exported from `vellum_card_names`), fuzz decks, `vellum_scenario dump`. It compiles again for every card file edited, so it stays small                                                                                                                                                                                                  | the set crates, `vellum_card_checks`, `vellum_card_names`, `vellum_card_shared`, `vellum_engine`       |
| `vellum_exhaust`        | The bounded exhaustive search from a scenario's end position, in its own crate so that builds that only play scenarios do not compile it                                                                                                                                                                                                                                                                                                                                          |                                                                                                        |
| `vellum_scenario`       | The strict runner, the JSON serialization; re-exports the value types                                                                                                                                                                                                                                                                                                                                                                                                             |                                                                                                        |
| `vellum_scenario_types` | Scenario value types, naming `vellum_card` alone, so a card crate with its scenarios rebuilds only with the vocabulary                                                                                                                                                                                                                                                                                                                                                            |                                                                                                        |
| `vellum_search`         | The `Agent` trait, `RandomAgent`, the greedy agent that is also the rollout policy, the expert system, MCTS, evaluation, card values derived from definitions (`values.rs`, `estimate.rs`) and the per-deck overlay of hand-tuned values (`overlay/`)                                                                                                                                                                                                                             | `vellum_card_names`, `vellum_engine`                                                                   |
| `vellum_card_store`     | The card store embedded from `data/card-store.tsv`: a record for every card in the pool and every token, looked up by name without a scan                                                                                                                                                                                                                                                                                                                                         | nothing in the workspace                                                                               |
| `vellum_save`           | What a saved game records: each answer by what it does, the board as each turn begins, and the perturbed deals that replays test. The session re-exports its modules, and the champion benchmark links it without the session                                                                                                                                                                                                                                                     | `vellum_card`, `vellum_engine`, `vellum_protocol`                                                      |
| `vellum_session`        | `Sessions` and their threads, the projection to `PlayerView` and animation scripts, rendered rules text for abilities a card does not print, replay files                                                                                                                                                                                                                                                                                                                         | `vellum_card`, `vellum_card_store`, `vellum_cards`, `vellum_engine`, `vellum_search`                   |
| `vellum_cli`            | Headless games between agents, tournaments, the ladder, transcripts, UI fixtures recorded from sessions of seeded games or of scripted boards                                                                                                                                                                                                                                                                                                                                     | `vellum_cards`, `vellum_scenario`, `vellum_search`, `vellum_session`                                   |
| `vellum_bench`          | Benchmark support and the `_counts`, `_abba` and `_timing` targets of the example and of the champion decision benchmark                                                                                                                                                                                                                                                                                                                                                          | `vellum_cards`, `vellum_engine`, `vellum_save`, `vellum_search`                                        |
| `vellum_shell`          | Desktop data, logs and named profiles                                                                                                                                                                                                                                                                                                                                                                                                                                             | `vellum_session`                                                                                       |

The engine knows no card and no card knows the engine's internals: a card is
effect data in `vellum_card`'s vocabulary, and `vellum_cards` takes from the
engine only the table types, the decklists and, for scenarios, what a scenario
names. A set crate depends on the vocabulary alone, so a rules edit rebuilds no
card and one card edit recompiles its set crate and `vellum_cards`, not the
engine's tests. Nothing may read meaning into the order of `CARDS`: a game
numbers its cards from its decklists, and everything else looks a card up by
name. Exporters that turn dumped scenarios into XMage and Forge inputs are
Python in `tools/`, per AGENTS.md.

A new duel in every app plays the adaptive opponent (`vellum_search::ADAPTIVE`,
`adaptive-v1`), the first agent `vellum_session::agents()` offers. It searches
with the ladder champion's family (`APP_OPPONENT`), and the start screen's
effort slider sets its work `W`: 2M to 40M engine steps, 30M by default. It
plans the first main phase of its own turn with all of `W`, and answers
responses within a per-turn credit of work and time (`docs/ai-plan.md` §3.1).
The original opponent (`vellum_search::CHAMPION`, `pimc72-hidden-30m-anchor`),
which searches every decision with all of `W`, stays in the registry, and a
request that names it plays it. A game of more than two players gives each AI
seat a time limit instead, so a request for the default there plays the original
opponent (`vellum_session::ai::opponent`). A game at any work but 30M records
its opponent with the work, as `adaptive-v1@20M` or in the ladder's form
(`family@20M`), so its replay reproduces it.

### 16.1 Modules by rule

Each kernel and rules module declares the Comprehensive Rules it implements in
one line of its `//!` header, which the citation tool reads (**P8**):

```rust
//! Implements: CR 601, CR 602.2, CR 118.8
```

A section or numbered rule claims its subrules; `only` after a number claims the
rule's own text and none of its subrules, for a rule whose exceptions belong to
other modules (the kernel's zone move declares `CR 400.7 only, CR 400.7a`, and
the interpreter CR 400.7j). A module that implements no rule says why
(`//! Implements: none. Holds scratch buffers.`). The `rule-ownership` check
fails when a file cites a rule outside what it or an enclosing module declares,
unless the citation is a cross-reference written with `see`; when two modules
declare the same rule; and when a module declares a rule it never cites. Its
allowlist is empty. Test files and card files are outside the check.
`just citations coverage` lists every rule of the pinned release that no module
owns, by section: 762 of 3,331 rule entries were owned on 2026-11-25, 651 by
`vellum_rules` and 111 by the kernel, and 1,332 of the unowned ones are keyword
abilities and actions in the 700s.

The kernel groups its code by what it stores and declares a rule where its
operations enforce it directly (the timestamp clock owns CR 613.7). The rules'
directories are `game/`, `turn/`, `casting/`, `mana/`, `stack/`, `continuous/`
(with `continuous/layers/`), `replacement/`, `combat/`, `zones/`, `objects/`,
`actions/`, `keywords/`, `engine/` and `interpret/`, and
`vellum_rules/src/lib.rs` lists what each owns. The 800-line target stays
(**K17**); a file that outgrows it is split along a rule boundary. A rule no
module implements yet starts from this table. A type or characteristic belongs
to the card vocabulary, its stored value to the kernel, and its game procedure
to the rules module that performs it.

| Comprehensive Rules | Home in the engine                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| ------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 100–104             | Game format, setup and outcomes in `game/` and the kernel's game table and initial state. The interpreter handles APNAP choices (CR 101.4).                                                                                                                                                                                                                                                                                                                                                                                            |
| 105–114, 200–213    | Characteristics in `vellum_card`, with queries in the kernel and derived characteristics in `continuous/layers/`. Mana goes to `mana/`, spells and abilities to `stack/`, and permanents, tokens and emblems to `zones/`. Printed illustrations and other information below the text box are printing metadata.                                                                                                                                                                                                                        |
| 115–118             | Target and cost choices in `casting/`. The engine offers priority and routes special actions to their implementation, such as land play or turning a permanent face up.                                                                                                                                                                                                                                                                                                                                                                |
| 119–123             | Life in `game/life.rs`, damage in `combat/damage.rs`, draws and counters in `zones/`, and stickers in `zones/stickers.rs`, `game/stickers.rs` and the kernel's `effects/stickers.rs` and `query/sticker_names.rs`.                                                                                                                                                                                                                                                                                                                     |
| 300–315             | Type and subtype vocabulary in `vellum_card`. Spell timing and loyalty activation go to `casting/`. Attachments go to `actions/attach.rs` and `replacement/enchant.rs`. Attacking and protecting battles go to `combat/`. The state and procedures for dungeons and variant objects go to `zones/`, and the corresponding game procedures to `game/`.                                                                                                                                                                                  |
| 400–408             | Zone identity in the kernel and zone-specific behavior in `zones/`. Stack order is in `stack/`. A rule that carries information across a move belongs to the procedure using it, such as a trigger or casting permission.                                                                                                                                                                                                                                                                                                              |
| 500–514             | Turn structure in `turn/`. Combat owns its steps (CR 506–511), phasing at untap stays in `objects/phasing.rs`, and the kernel queues extra turns.                                                                                                                                                                                                                                                                                                                                                                                      |
| 600–616             | Casting and loyalty activation in `casting/`, triggered abilities and resolution in `stack/`, and mana abilities in `mana/`. Static abilities and continuous effects go to `continuous/`, linked abilities and one-shot object changes to `objects/`, and replacement and prevention to `replacement/`. Effect execution, choices and last-known information go to `interpret/`.                                                                                                                                                       |
| 700–706             | General effect choices in `interpret/`, keyword actions in `actions/`, keyword abilities beside the procedures they change or in `keywords/`, turn-based actions in the owning step, state-based actions in `sba.rs`, and coin flips and die rolls in `actions/` using the kernel's chance API.                                                                                                                                                                                                                                        |
| 707–723             | Card shapes in `vellum_card` and characteristics in the kernel. Copies, face-down objects, flip and meld go to `objects/`, with individual keyword actions under `actions/`. Spell-side choices for split, Adventure, prototype and Omen belong in `casting/`. Sagas, Classes, Cases, levelers and Station use the turn, activation, trigger, layer, counter and state-based procedures each rule modifies. Substitute cards are printing and deck data. Attractions use a supplementary deck in `game/` and a step action in `turn/`. |
| 724–734             | Player control, shortcut decisions and illegal-action recovery in the engine. Ending a turn goes to `turn/`, restart and subgames to `game/`, and merging to `objects/`. The monarch, initiative and day and night use game state, with their changes applied by `actions/` or the relevant turn step. Rad counters use `zones/counters.rs` and the precombat main step.                                                                                                                                                               |
| 800–811, 900–905    | Variant setup and participation in `game/` and the kernel's format. Variant changes to turn order, combat, zone movement or priority belong to the module that performs each procedure.                                                                                                                                                                                                                                                                                                                                                |

Rules functions are free functions in the module that owns the rule, generic
over `L: Layout`, and the engine's entry points stay generic; methods on `Game`
and concrete entry points per layout were measured and not adopted (third
appendix, "Measurements behind Part II").

## 17. Testing and verification (D13)

### 17.1 Scenarios

A card file that has hand-written scenarios declares `SCENARIOS: &[Scenario]` in
an inline `scenarios` module behind its crate's `scenarios` feature, which
`vellum_cards`' feature of the same name passes on, and which tests and tools
turn on and the app never does. They are built with a typed builder and
serializable with serde. A scenario names its own card, that card's tokens,
basic lands and the designated props (`vellum_cards::props`); one about two
particular cards says so with `Scenario::interaction`, so one card's change
cannot break another card's tests. A prop is named by its role (`Prop::Flier`,
`Prop::Vanilla`), and its `Contract` lists everything a scenario may rely on
about it: cost, types, subtypes, power and toughness or loyalty, keywords and a
summary of its text. A test checks each contract against the card, so a scenario
never needs to say which card a prop is.

- **Setup:** cards by `names::` constant in any zone for either player, life,
  counters, tapped, attachments, the top cards of a library in order, the turn
  and step, the active player.
- **Steps:** cast with targets, modes and X; activate; play a land; attack;
  block; advance to a step; answer a named decision.
- **Assertions:** life, zone contents and counts, power and toughness, counters,
  controller, tapped, the stack, the outcome.

The runner drives Vellum through the public decision API only. It is strict:
every decision the engine offers must be scripted or marked auto, and an
unexpected decision fails the test. That is the opposite of XMage's lenient
default, and it keeps the decision surface itself under test. Every card's
scenarios, written, rules-library and generated, play in both state layouts in
lockstep (`plays_alike_in_both_layouts`): at every decision the widened `Small`
state must equal the `Large` one and the decisions must match. The `Large` game
there gives each token a slot of its own, so each scenario also plays in `Large`
as real games do, with identical tokens sharing a slot
(`plays_alike_with_batches`), and must end with the same permanents. A scenario
of a card that can start a subgame or record mana spent on X, or that has
assist, starts in `Large`.

A rules test that only drives decisions and reads the result is a scenario in
disguise, and belongs in the rules library on a real card, where the oracles
also play it. Tests of engine internals (payment profiles, candidate order,
replay state) stay in `vellum_rules_tests/tests/all/`, and opening decisions
stay in whole-game tests, since scenarios start with the opening hands kept.

### 17.2 Oracles

`vellum_scenario dump` writes every scenario as JSON, with a trace of where each
action began as Vellum played it: the turn, step, open decision and stack, the
coin flips and taps on the way, and the answers to questions with one answer,
which `Stops::Forced` stops at so the trace sees them. Oracles script by turn
and step rather than by decision, so the exporters place each action from the
trace. Oracle commands request `--mana-pools` so XMage can reconstruct payments
from the nonempty mana pools before each action. `--checkpoints` also includes
these pools. Python exporters in `tools/` generate:

- **XMage**, the primary oracle. A JUnit class per card in the XMage checkout's
  `Mage.Tests`, on `CardTestPlayerBase` through Vellum's `VellumScenarioTest`
  helpers: `addCard`, `castSpell`, `attack`, `addTarget`, `setChoice`,
  `setStrictChooseMode(true)`, the `assert*` family. Where XMage asks a card's
  questions differently from Vellum, rules in `card_facts.py` translate them,
  reading the dump's description of each card a scenario names (its abilities'
  costs, mana, casting options and effects), never its name; a new card's
  scenario that fails on XMage usually needs a rule there for what it does. The
  exporter counts scripted and forced hand exiles when a spell reduces its cost
  that way, and sends the chosen exiles and sacrifices through XMage's choice
  queue. The harness sets explicit starting counter totals after XMage places
  the permanents and applies their entry effects.
- **Forge**, the secondary oracle. Each scenario becomes a
  `forge.game.GameState` text setup (`p0life`, `p0hand`, `p0battlefield` with
  `|Tapped` and `|Counters:LOYALTY=3`) and a list of steps that Vellum's own
  scripted harness, `tools/oracles/VellumForgeHarness.java`, plays. It picks an
  ability or casting option from the same card descriptions (`card_facts.py`): a
  loyalty change, a keyword, or the first words of the ability's effect in its
  Oracle text. A scenario outside that vocabulary is reported as unsupported
  with the reason.

XMage's own tests are a second use of it. `just card xmage-tests <folder>`
parses the tests of a folder of `Mage.Tests`, plays them in Vellum
(`vellum_scenario timed`), prints a count for each outcome and the tests that
need reading, and exits 1 while the folder's ledger
(`data/xmage-tests/<folder>.json`) lacks a current entry for a test. `--add`
writes the entries that need no reading, and `--test <method>` prints one test's
record, report and scenario source. What XMage expects is a claim to check: the
Comprehensive Rules and the card's rulings decide.

For effects that let a player choose one or more colors, the exporters collect
the trace's picks through Done or the fifth color. Forge takes one set. XMage
takes the first color, then a yes and a color for each additional pick, and a no
if the player stopped before choosing all five.

A scenario can start with a card exiled with a particular permanent (CR 607.2a).
The exporters keep that link by object identity, including when the game starts
with multiple copies of either card. XMage moves the aliased exile cards into
the permanent's exile zone and seeds its imprint list. Forge sets GameState's
exile links and imprint records by ID.

`just oracle-setup` installs Maven with Homebrew if it is missing,
shallow-clones XMage and Forge at pinned commits into `$VELLUM_CACHE/oracles`
and builds them once with JDK 21; agents run it unattended.
`just oracle [cards]` exports the scenarios and runs them on both, in under a
minute once built, and writes its full report to `oracles/logs/oracle.json`
there. The nightly runs that full sweep on staging; `just ci`'s `oracle` lane
plays the cards changed since master and a sample fixed by the commit, or every
card when the exporters or harnesses changed (`oracle_selection.py`).

- The dump ends each scenario that ends at a quiet position (priority over an
  empty stack) with its snapshot: assertions of the whole public position, life,
  zone sizes, the public cards of each zone, each permanent's control, colors,
  card types, subtypes, keywords, power and toughness, counters, damage and
  attachment, each mana pool, and the spells and abilities on a nonempty stack,
  so an oracle compares more than the author asserted. Which mana sources paid
  and which cards a shuffle dealt are left out: the oracles choose and shuffle
  their own way.
- With `dump --checkpoints`, the first priority decision with a newly cast spell
  on top of the stack also records the spells' colors, types, subtypes, mana
  value (including the chosen X) and creature power and toughness. A cast that
  never reaches such a decision has no checkpoint. Each checkpoint and the final
  snapshot include face-up permanents' mana values. Permanents with the same
  name and controller are numbered in battlefield order, including each token in
  a stack of tokens. The monstrous assertion can address only the first
  permanent of a name and controller. It checks a creature with monstrosity when
  no face-down card that player controls shares its scripted name. Both oracles
  check spell characteristics on the stack, including the face used to cast an
  Adventure. The default dump stays unchanged.
- Of a card's generated scenarios (`vellum_cards::derive`), the dump exports
  only its witnesses (`vellum_cards::mutation::witnesses`): a greedy cover of
  the mutants they kill that its hand-written scenarios don't, as the oracles
  see a kill, and one scenario for each ability or casting option no other
  exported scenario exercises. Every hand-written scenario is exported. A
  generated scenario that adds neither tells an oracle little about the card's
  definition, and each one exported costs a run in both engines.
- The dump adds 100 generated scenarios (`vellum_cards::generate`, filed under
  "Generated"): a seeded turn 3 main phase of random lands, permanents and cards
  in hand from the cube, where player 0 takes one to three actions, either
  player may respond, and some go to combat, each choice random. A `Live` runner
  plays each action as it is chosen, so the script replays as written. The
  generator avoids what the oracles' harnesses would read another way, rather
  than rules: cards that trigger before the main phase, two cards of one name an
  action could mean, tap abilities of mana sources an oracle may have tapped to
  pay, and a second spell cast by one player, whose mana an oracle may have
  taken from the source the first one's payment left for it.
- `vellum_scenario dump --pairs N --seed S` tries N consecutive seeds starting
  at S. It files each `Pair <seed>` under "Generated". One card tests a
  characteristic of another, such as the color of a spell. The generator checks
  each printed face separately and asks for a partner that misses one test every
  fourth seed. The first action casts the selected face or casts or activates
  the card that tests it. The same runner plays the rest of the turn. Seeds
  without a legal opening or a replayable script are skipped.
- `vellum_scenario dump --windows N --seed S` tries N consecutive pool games
  starting at S. Each `Window <seed>` under "Generated" starts from a quiet main
  phase on turns 3 through 8, as in `just exhaust --pool`. All engines start
  again on turn 3 with the active player in seat 0, the top ten cards of each
  library and at most one kind of counter per permanent. Auras, copies,
  permanents that trigger before the main phase, attachments, damage, links and
  temporary effects are left out. The dump keeps positions with a nonland
  permanent and a replayable script of three to six actions.
- The Rust outcome tests try 50 generated seeds by default. They replay the same
  script with the seats swapped, with a sideboard card that enables an unused
  table capability, or with each starting hand reversed. They compare final
  public facts, including the winner, without depending on the order in which
  the snapshot emits facts. Games that use chance are skipped, as are games
  whose cards can read the sideboard for the sideboard comparison. Each
  comparison needs at least 20 of the 50 seeds. `just fuzz` runs longer batches
  of the same tests.
- A generated scenario an oracle fails for a gap in its exporter, not a rules
  difference, is listed with the gap in `data/oracle-exporter-gaps.json` and
  reported as unsupported; an entry whose scenario no longer fails fails the
  run. Neither oracle can play a subgame, a band, exact damage shares, a cast
  while searching, a sideboard or a companion, so those scenarios are reported
  as unsupported with the reason, and the rulings ledger is their outside check.
- A card an oracle does not implement, or a scenario outside its harness's
  vocabulary, is reported as unsupported, not failed.
- `oracle-generated` divides each exploration batch evenly among generated
  positions, pairs, windows and exported scenarios from randomly chosen cards.
  Each batch reserves a fresh seed range on the machine. The three seeded
  sources skip seeds that produce no script. The card source chooses one
  scenario per sampled card that exports a scenario. Every source dumps with
  `--checkpoints`. The check names are `oracle-generated:<seed>/<engine>`,
  `oracle-generated:pair-<seed>/<engine>`,
  `oracle-generated:window-<seed>/<engine>`, and
  `oracle-generated:card-<card>/<scenario>/<engine>`. Card and scenario names
  are URL-encoded. Each name can be replayed individually.
- The `oracle-generated` exploration checks classify the first failure in
  playback order. A failed assertion about the game state is a disagreement, a
  command the oracle could not carry out is a script fault, and a panic in
  Vellum or the harness is a crash. A disagreement says whether the other oracle
  agreed with Vellum, also disagreed, or had no verdict for that scenario. Each
  disagreement and crash is reported separately. Within a batch, the first
  script fault with a given message after removing names, quoted text and
  numbers fails, and the rest pass as unsupported with the name of the check
  that failed.
- `just oracle-shrink <check>` replays an `oracle-generated` disagreement in the
  oracle named by the check. It tries shorter action prefixes first, then
  removes starting permanents, hand cards and graveyard cards. The dump replays
  each edit in Vellum and rebuilds its trace, checkpoints and final assertions.
  Each of up to 12 rounds sends the playable candidates to the oracle together.
  An edit survives only if the first failure is still a disagreement with the
  same normalized message. The command prints the smaller scenario as Rust
  source and writes the oracle's disagreement to standard error.
- A disagreement is a bug to investigate, and the Comprehensive Rules decide it.
  When the oracle's own rules or card code makes a game go wrong, the scenario
  joins the list of its rules bugs, each with its CR citation and the code at
  fault (`data/oracle-divergences.json`). Only a different game outcome belongs
  there: a question an oracle asks that Vellum does not is the exporter's to
  answer. A disagreement that leaves the game the same, whose code nobody has
  found or whose rule is open to doubt is in `data/oracle-unconfirmed.json`.

### 17.3 The bar for a supported card

A card is supported when every one of its abilities is exercised by at least one
scenario, its scenarios pass on Vellum and, where exportable, on XMage and Forge
or appear on the divergence allowlist, and fuzz play including the card raises
no invariant. dirac's lockstep bar is the model.

**The landing rule.** A card lands when nothing shows that it is wrong and
something independent supports it. What is only not fully proven does not keep
it out. That is written as the card's debts on a `// Provisional` line in its
own file (`tools/src/vellum_tools/provisional.py`), and settled later. The rule
is the same for a card file that the Phase drafter wrote, which
`just card ingest` takes through all the steps below, and for one that an agent
wrote, which `just set check` takes through steps 1, 2, 5, 6 and 7.
`set_drafts.debt` in `tools/src/vellum_tools/set_drafts.py` is the one list of
what is a debt.

| Step                          | Keeps the card out                                                      | Becomes a debt                                                                                                                |
| ----------------------------- | ----------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| 1 `build`                     | The file does not compile.                                              |                                                                                                                               |
| 2 `render`                    | Its rendered rules text differs from the Oracle text.                   |                                                                                                                               |
| 3 `disagrees`                 | An ability differs from an audited card's ability with the same text.   |                                                                                                                               |
| 4 `unmutated`                 |                                                                         | `proof`: a node that a game can read has no mutant.                                                                           |
| 5 `no-scenarios`, `generated` | It has no generated scenario, or one crashes, fails or can't be played. | `proof`: a mutant survives.                                                                                                   |
| 6 `oracle`                    | A scenario fails or crashes in XMage or Forge.                          | `oracle-gap`: neither can play some scenario.                                                                                 |
| 6 `unconfirmed`               | No scenario passed in either oracle.                                    | `no-oracle`, for a card that an agent wrote.                                                                                  |
| 7 `script`, `layout`          | A moment does not play from both seats, or a control can't be reached.  | `ui`: a fault in how a moment looks or moves (`LOOKS` in `set_drafts.py`), which nearly always comes from shared client code. |
| 8 `fuzz`, `fuzz-interaction`  | Random games that include the card break an invariant.                  |                                                                                                                               |

Nobody has read a card that ingest lands, so it is held to more in two places.
Its text must equal the Oracle text exactly, where an agent's card may use other
phrasing unless no oracle confirmed it. And it stays out when no oracle
confirmed it, because nothing independent supports it then. An agent's card
lands in that case only after a fresh reader compared it with its Oracle text.
Every card that ingest lands also owes `unread`, `rulings` (a ruling may have no
ledger entry) and `ui` (nobody has looked at its moments). `unread` carries a
hash of the text below the line, so that an edited draft is found.
`just set read` removes the word once someone has compared the card with its
Oracle text and rulings, and until then the card is not audited: no draft
borrows from it or is compared with it.

A card that is kept out is not written, and the report in `$VELLUM_CACHE/phase/`
names its outcome and bucket. Adding an entry to an allowlist never helps a card
pass. A landed card's `card-scenarios` check accepts unproven parts when it owes
`proof` and still fails on wrong ones. The interface corpus does not read the
line: it guards the cards that `data/client/corpus.txt` names and samples the
rest. A card that had passed the whole check can't become provisional.

`vellum_engine::coverage`, kept in every build with debug assertions, records
each ability that resolves, mana ability that makes mana, static ability whose
effect applies or rule bites, replacement that modifies an event, and casting
option a spell is cast with. A `vellum_cards` test fails on any no scenario
exercises, and `just fuzz` reports those random play never reaches.

**Where scenarios come from** (**K3**, **P2**). Hand-written scenarios belong to
vocabulary entries, written once in the rules library
(`vellum_cards/src/library/`, a tree that mirrors `vellum_rules`), and to cards
with rulings the generator cannot reach. A card's other scenarios are generated
from its definition (`vellum_cards/src/derive/`): player 0 acts at the first
main-phase priority, in an attack and through turn 4, from hand-picked witnesses
(position fragments under which a field's value changes the outcome), from a
recipe that makes each event a trigger listens to or a replacement replaces
happen, and from a position with a permanent that passes the card's filter and
one that does not. `UNREACHED` lists the abilities no generated scenario
reaches, and it may only shrink.

**The mutation check** (`vellum_cards/src/mutation/`) changes one node of a
definition to a neighbouring value (an effect, a target's optionality, a static
modification and its affected set, a replacement's event and rewrite, a mana
product, a trigger, a rule change, an activation or casting cost, a face
keyword) and requires some scenario to tell the mutant from the card, at a
scripted position or in the final snapshot. `EQUIVALENT` lists the mutants that
always do the same as the card, with why.

**The generated bar.** `just card check` reports the mutants that generated
scenarios alone kill. A card whose generated scenarios kill them all, pass in at
least one oracle and have no unexpected oracle failure needs no `scenarios`
module. A kill counts only where the oracles could see it: a mutant that differs
only at a scripted position (which land paid, what a mana ability added before
the pool emptied) would let a wrong definition pass every oracle too. Those
kills are listed in `ORACLE_BLIND` (`vellum_cards/src/mutation.rs`), which may
only shrink and which `just card check` reports as "unconfirmed by oracles"; 6
were left on 3 cards on 2026-11-25. A card with a surviving mutant gets a
hand-written scenario for that mutant only, or a witness when the mutant is of a
vocabulary entry many cards share. Specs and Playground use generated and
rules-library scenarios when a card file supplies none. On 2026-11-25, 41 of the
189 card files had no `scenarios` module. The condition held fully for one new
card in eight in the pilot (third appendix): most new cards still need some
hand-written scenario.

**The rulings ledger** (**P6**). `data/rulings-ledger.json` records, for each
card listed, each Scryfall ruling by its date and a hash of its text with one
of: the scenarios that show it, the vocabulary entry or rules-library scenario
that covers it for every card, or why no scenario can. The `rulings` check fails
on a ruling with no entry, an entry naming a missing scenario, or an entry whose
hash matches no ruling. Every keystone card is listed; any other card is listed
when its writer chooses, so the ledger never blocks a simple card.

**A card file cites the rules** only where the card relies on something no
vocabulary entry says, such as a ruling about an unusual interaction (**P3**).
Rules code and vocabulary entries keep their citations.

### 17.4 Other checks

- **Invariants:** debug builds of `next` and `apply` check every state they
  return or are handed, so every test that plays the engine fuzzes it: zone
  bitboards agree with object zones, every stack reference names a live
  incarnation, no object is in two zones, `derived` is clean when read, counters
  and life are in range. Search plays its simulated games on a
  `Scratch::unchecked`, which skips them.
- **Fuzzing:** random-agent games in debug builds, checked as above. Each
  keystone family has a test whose games deal both decks from that family's
  cards (`KEYSTONE_FAMILIES`, `fuzz_deck_from`) so that its cards meet, and
  another deals both from the pool of every keystone and partner
  (`decks::keystone_pool`), so that cards of different families meet. One game
  in sixteen compares both layouts at every decision until it outgrows `Small`.
  Ignite plays these on idle cores as exploration checks
  (`fuzz:<target>/<first seed>+<games>`) and files a ticket for a failure.
- **Shrinking:** a fuzz game is also a seed and a vector of choice indices that
  proptest generates (`vellum_search/tests/all/shrink.rs`). A failing game
  shrinks to the fewest choices that still fail and prints as a scenario, its
  setup at the first priority, to paste into a card's file.
- **Exhaustive search:** from each card scenario's end position, every sequence
  of decisions to a fixed depth, each branch on its own copy of the state, with
  the invariants and references at every position and no panic allowed
  (`vellum_exhaust`, `vellum_cards/tests/exhaust.rs`). Chance is not enumerated,
  positions seen with as much depth left are skipped by state hash, and a cap on
  decisions per scenario names the scenarios it cuts short. A scenario whose
  search fills a store of `Small` is searched again in `Large`, where a game
  would go on (§4.1). The fast check searches to depth 3;
  `just exhaust [card] --depth N` goes deeper. A failure prints as the scenario
  with the failing sequence after its actions. `just exhaust --pool` (Ignite's
  `exhaust:pool/<first seed>+<games>`) plays keystone-pool games in `Small` to a
  quiet priority of turns three to eight and searches from there in `Large`; a
  failure prints the seed and every choice, and
  `VELLUM_POOL_GAME=<seed>:<choices>` prints that game as a scenario.
- **References:** slow reference implementations of the fast paths, checked at
  every fuzz decision and scenario position, and at every 32nd checked step of
  any debug game: the layer results, listeners and knowledge against a recompute
  from scratch, and the prefilter, funds and solver against payability matched
  symbol by symbol from mana abilities read off the cards.
- **Slot numberings:** every card's scenarios run under three numberings of the
  decks' slots and must trace the same, as slot numbers say nothing (§13).
- **Determinism:** the same decks, seed and choices reproduce the same state
  hash at every decision.
- **Inline and replayed answers agree:** a rollout's inline answers, replayed
  through `Replay`, give the same state hash at every decision (§7.3), including
  a step's transaction and a cast inside a resolution.
- **Information independence** (§13).
- **No allocation:** a counting allocator in tests asserts zero heap allocations
  across a random game.
- **Perf counters:** deterministic logical-operation counts per random game
  (state copies, layer recomputes, solver runs, events) with upper limits, in
  the style of phase.rs, as the stable signal CI can gate on.

## 18. Performance discipline (D16, D22)

Every target in §1 gets a `_counts` Gungraun benchmark and a `_timing` Criterion
baseline in Milestone 1, following `docs/benchmarking.md`: deterministic inputs
pinned by a test, instruction counts first, ABBA timing to confirm under the
machine's normal load, single-threaded on a Super core. Milestone 1 gates only
what is deterministic: the size assertion, zero hot-path allocations, the stall
rate and the perf-counter bands. The time targets are reported from counts and
confirmed with ABBA ratios and their intervals, which an unattended run can take
at any time; no time target is a gate, because load moves absolute times.

**The champion decision benchmark** is the workload the targets are measured on:
a pinned corpus of decisions from every pairing of the eight Legacy decks and
from Dandân, each made by the app's champion on one thread at a small step
budget ([benchmarking.md](benchmarking.md#the-champion-decision-benchmark)). It
counts instructions, reports instructions per step for each deck, and its
`profile` subjects measure the rollouts, the engine and the rollout policy
apart.

**Builds.** A `search` Cargo profile builds the benchmark and headless research
binaries: fat LTO, `panic = "abort"` and `codegen-units = 1`, with
`-C target-cpu=apple-m4` passed by the recipes that build it, since a Cargo
profile cannot set the CPU; `apple-m4` is what `native` resolves to here under
rustc 1.98. Profile-guided optimization, trained on the champion benchmark, is
not used yet. It needs `llvm-tools` in `rust-toolchain.toml`, and BOLT, the
usual next step on Linux, does not support macOS binaries.

- Estimated gains for a branchy engine: PGO 5 to 15%, fat LTO and abort a few
  percent together, the CPU target 0 to 2%.
- Code changes are compared without PGO, by counts and ABBA; PGO applies only to
  the build behind the headline numbers.
- The app keeps the release profile until a measured gain argues for moving it
  over. Fat LTO and abort are whole-binary settings.

Rules for the hot path:

- `u8` indices and bitboards; no `Vec`, no maps, no `Box<dyn>`, no `Rc`.
- One `memcpy` per copy; no `Clone` impls that do work. A rollout copies once,
  at its start; nothing copies per decision.
- Fast paths for the common emptiness: no active replacement effects, no dirty
  derived data, no pending triggers, no stop for either player (§15).
- Per-kind bitmask indexes for replacement effects and triggers, rebuilt when
  the battlefield changes, so matching touches only listeners.
- `#[inline]` on primitives, `#[cold]` on stall paths, no formatting or logging
  in the engine crate.
- Everything static precomputed: into `CardTable` at startup (per-card bitmasks
  of event kinds listened to, keyword sets, mana produce sets) and into
  `GameTable` at game start (§6.4).

## 19. Boundaries

### 19.1 Search

Milestone 1 ships five agents behind one trait, named in
`vellum_search::AGENTS`: `random`, `greedy` (the rollout policy), `expert`
(**D15**), and a basic MCTS as `mcts-omniscient` and `mcts-hidden`. A sixth,
`expert-frozen`, is a fixed copy of the expert, a yardstick of `docs/ai-plan.md`
§3. The engine already provides what search needs: cheap copies, factored
decisions inside the state, the `Observation` view and determinization,
profiles, budgets, the state hash, per-thread `Scratch`, inline answers, and the
inlined rollout loop.

```rust
pub trait Agent {
    fn choose(&mut self, obs: Observation<'_>, d: &Decision) -> Choice;
}
```

**The expert system** is the scripted baseline: a prioritized rule set with
card-specific knowledge (when to hold a counterspell, when to cast a wheel,
which land to Strip Mine), using engine copies only for combat math, lethal
checks and comparing payment plans. At the tournament budget of 300 iterations
and 4 trees it beats both MCTS agents about 88% of the time: the search is
starved, at 75 full-game rollouts a tree. It ships beside a `RandomAgent` used
for fuzzing, and its games and the greedy agent's supply the positions of the
champion benchmark (§18).

**The rollout policy** (**D21**) is separate from the expert system, and
cheaper. Wrapped as an `Agent`, it is also the greedy opponent:

- It reads per-card scores that the search crate precomputes per game, indexed
  by game-table index (§6.4), plus simple combat rules: attack when no untapped
  blocker can kill the attacker, and chump only to prevent lethal.
- It makes no copies and no lookahead. Its budget is about 300 ns per decision,
  20% of the engine's, tracked by the champion benchmark's `policy` subject.
- It reads the same `Observation` view as agents and answers mid-resolution
  choices inline (§7.3).
- Where the default (yes to every yes-or-no, the first option of a pick) would
  wreck a game it has a case of its own, each keyed on the prompt's `Purpose`:
  life for an untapped land (`PayLife`) and a repeated process (`Repeat`, Ad
  Nauseam) only from above 10 life; life for an "unless" (`UnlessPaysLife`) only
  while more than 5 would be left; a Phyrexian symbol paid with life only where
  mana cannot pay and more than 5 life remains; a card revealed for miracle only
  when its miracle cost could be paid; every action of an opening hand taken; a
  card name chosen from what the player has seen of the opponent's hand
  (`CardNameOfKind`) and cards for an exile cost taken from the least valuable.
- With the family option `goals`, it plays toward the table's win goals. It
  never casts a spell that empties its caster's library, such as Doomsday, whose
  pile it cannot plan. When a search reaches beyond the library, it picks the
  cards most relevant to a win (`GameTable::relevance`). It counts a spell that
  wins or empties its caster's library as worth countering. The search's root
  still scores such a cast, and the win prover's plan still casts it.

Lookahead would cost about 10 µs a decision for five candidates (a copy, an
`apply` and an evaluation each), seven times the engine. Cheap is also better:
Cowling et al. found rollouts driven by a weaker, reduced-rules player beat the
expert player's by about 10 percentage points.

The intended search, from the research: ensemble determinized MCTS at the root,
many shallow determinizations rather than few deep ones, each factored decision
a node, rollouts under the rollout policy, common random numbers across
candidates, and root parallelization across determinizations on all 18 cores
with no shared mutable state. Then a learned value function at the leaves, and
EPIMC-style deferred evaluation for bluff-sensitive spots. ISMCTS is an
experiment, not the default.

**Milestone 1's MCTS** is the basic form of that search:

- UCT over the engine's factored decisions, with full-game rollouts under the
  rollout policy. A stall scores 0.5.
- Nodes store choices only, and each iteration copies the root and replays its
  path.
- Budgets are iteration counts, and each search is seeded from the agent's seed
  and the decision's index, so a seed reproduces a move and an agent rebuilt
  midway through a game plays on as the one it replaces.
- Independent trees run root-parallel on threads, and their root visit counts
  are summed in a fixed order. They grow in rounds and stop once no spending of
  the iterations left could change the candidate visited most.
- Priority with the player's own spell or ability on top of the stack passes
  unsearched.
- A decision asked straight after the one before, with no card but the chosen
  one changing zones and nothing hidden learned, as the steps of casting a spell
  follow one another, keeps the trees and searches on from the chosen child.
- The hidden-information variant samples K determinizations from the searcher's
  Observation, one tree each. The omniscient variant runs the same search on the
  true state and is labeled as cheating wherever a human meets it.

**Game structure in search.** A search measures time in turns started across the
playthrough (`State::elapsed_turns`), since a turn's number starts again in a
restarted game and in a subgame. A rollout is never cut off inside a subgame: it
plays the subgame out and stops at the first decision back in the main game, so
no search compares a subgame's position with a main game's. A card's value
combines its faces by its shape (`values::by_shape`): an Adventure or a prepared
card is worth both faces, a transforming or flipping card the mean of its two,
and a split, modal or prototype card its best face. The engine offers one cast
option for each face and set of casting options of each card that is not
interchangeable with another, and a search keys each option by its face and
options. When a search iteration or rollout stalls on `Small` capacity, search
replays it in `Large` (`wide.rs`, `mcts/tree.rs`).

**More than two players.** Search keeps one value per seat (max-n,
`vellum_search/src/eval.rs`): each player is assumed to play for their own
chance of winning, so a tree node adds the reward of the player who moves there,
and a finished game scores each seat by the same rule. The evaluation gives each
player still in the game a linear score of eight features and takes the softmax;
for two players that is the logistic of the difference of scores, as fitted.
Attacks and harmful effects are aimed by *threat*
(`vellum_search/src/threat.rs`): the opponent the agent can kill, or else the
one with the highest sum of their permanents' card values, half a point a card
in hand and a tenth of a point a life point, plus 5 if one of their commanders
has dealt the agent 15 or more commander damage. With one opponent that opponent
is the answer, read without weighing anything. A rollout in a game of more than
two stops at its tree's share of the work, or 1,000 steps where that is less,
and evaluates the position there, since a rollout to the end of a four-player
game of 100-card decks took thousands of steps. A step budget makes a seed
reproduce a move; a *deadline* (`stop::while_timed`, `Effort::Deadline`) makes
the search stop after a time limit and play the best candidate found, falling
back to the rollout policy's choice if no candidate has a completed iteration.
Only the AI seats of an interactive game of more than two players get one
(§19.2), since with three AI seats searching in turn a step budget would make
the human wait for each. A deadline makes the move depend on the machine's
speed, so tournaments, fixtures and tests never set one, and a replay records
the moves a deadline chose.

**Node storage** beyond replay from the root is a later decision. At about
10,000 new nodes per second per thread, a 20 KiB state in every node would be
3.6 GB/s across 18 threads, or 36 GB for a 10-second search, and restoring one
from DRAM takes about 630 ns. Search can replay choices from the root, or keep
states only in nodes visited at least twice; a state is a pure function of the
root and the choices (§2), so either is exact.

**The win prover** (`vellum_search/src/prove/`) finds a line of one player's own
decisions that wins the game while every other player passes, such as a Doomsday
pile cracked this turn or next, a line the search's budget would never reach by
sampling. It plays the real engine on copies of one world, so it needs no
card-specific rules: everything it knows about cards comes from the engine and
from facts derived from card data. The agent runs it only with `Options::prove`,
which no champion has turned on: a challenger with it scored below the bar over
292 paired games, so `DEEP_SEARCHER.options` is unchanged.

- **Search.** Iterative deepening on the prover's own decisions, up to a maximum
  depth. A decision with one candidate is applied without counting. Any other
  player's decision is answered with a pass, a no, a finish or a keep where one
  is offered, else its first candidate. A win for the prover's player proves the
  line. A draw, a win for someone else or a turn past the settings' `turns`
  fails it. A state shown not to win within some depth is not searched again at
  that depth or less.
- **Knowledge rule.** The prover never uses what its player could not know. Its
  caller deals the world with `Observation::determinize`, as the combo trials
  do, and before each transition the prover lists the player's library cards the
  player does not know. If some but not all of them are known after the
  transition, the line has learned part of the library's order, such as by
  drawing a card or looking at unknown ones, and it is cut. Learning the whole
  library, as a search of it does, is allowed, because the decklist already says
  what is in it.
- **Top-first piles.** A choice of library cards for a search or a Doomsday is a
  pile pick, and the order in which the picks go on top is answered in pick
  order, first pick on top. The first `free` picks of a resolution are tried
  freely and each later pick takes the most relevant candidate, since a filler
  card the line never draws does not change its outcome. `free` grows from 0 to
  the most picks a resolution has made. Two proofs with different piles are
  different plans, so a proof records its pile. Of several copies of a card in
  the library, only the first is tried.
- **Win goals.** `GameTable::has_win_goal` says whether a player holds a way to
  win other than damage: a card face that can win the game, whatever its
  condition, or a combo entry that wins. A player with no win goal runs the
  prover only while an opponent's life is at most `LETHAL_WATCH` (10), and is
  never checked for an opponent's proven win. A game whose table has no win goal
  and no low life therefore costs nothing for the prover, which the count gate
  measures.
- **Planning points.** The agent plans at its own priority in a main phase of
  its own turn with an empty stack, when it holds no plan already. It asks for
  up to four proofs that differ in their first answer or their pile, through its
  next turn (`turns` is 2 in a two-player game) in at most 40 of its own
  decisions. It then plays each proof and the search's own answer in paired
  worlds against the rollout policy, since a proven line assumed the opponent
  passed and may lose to a response the opponent really has. The proof that wins
  most becomes the plan if it wins at least as often as the search's answer. The
  plan's answers are given while each decision looks like the one the answer was
  planned at (the same kind, with as many opposing spells and abilities on the
  stack) and the answer is among its candidates. A planning point at which no
  win was found is not tried again in the same turn unless the agent's own
  resources changed or it has more steps to spend.
- **Threat check.** At the agent's priority, when an opponent who has a win goal
  controls the topmost spell or ability that the agent does not control, or it
  is that opponent's end step, the prover looks for a win for the opponent
  instead. It deals four worlds from the agent's observation, in each of which
  the agent passes and every decision but the opponent's is answered with a pass
  until the opponent has a choice. If two worlds prove a win for the opponent,
  the agent tries up to eight of its own casts and activations, best first by
  the root policy's scores, and plays the first after which the prover finds no
  win for the opponent. A search stopped by its budget or by the world's
  capacity is no answer, because it did not show that no win exists.
- **Steps.** All the prover's work is counted in engine steps, in the asking
  search's `Scratch::counts`, as a combo's trial run is, and is paid from the
  deciding search's own step budget, so a seed gives the same moves on any
  machine and the work per decision does not grow. A planning point spends half
  of an eighth of the decision's work on proofs and the rest of that eighth on
  the paired games, or half of a thirty-second and the rest of it where only low
  life makes the prover run. The threat check spends a sixteenth, half for its
  worlds and half for its answers. The search gets the decision's work less what
  the prover spent. No limit anywhere is a clock.

### 19.2 Sessions and the client (D14)

`vellum_session` owns `Sessions`, which numbers games, starts each on a
dedicated thread running the step/apply loop and refuses commands for a replaced
one. The native app and fixture recorder use that API. The recorder can start a
board from a prepared position (`Sessions::start_prepared`) and run a script for
both seats. The session emits a `PlayerView` as the game starts, as each step
begins (`next_in_step`, which pauses `next` at a new step), before each agent
decision, at each of the human's and at the end: a reduced, owned view built
from the human's Observation (§13), holding only what the UI draws, rather than
the 17 KiB masked state, and naming players relative to the viewer. Its status
is the open Decision, with its candidates described by public slot, the opponent
thinking, a step playing on, a stop, or the outcome; the engine events since the
last view, for animation, also pass through the Observation, so each event is in
exactly one view. Under the smart stops the session also halts the human at the
start of their precombat main phase when the engine would pass their priority
for them: a priority decision whose only candidate is to pass, which neither the
engine's profile nor the agent sees, and which the replay records. The
opponent's turn plays on to the human's unhalted. The session also answers four
kinds of the human's decisions for them under the smart stops, and the replay
records each answer: it passes their priority while their own spell or ability
is on top and only their own entries came onto the stack or left it since their
last answer in the step (or its start), and in combat with an empty stack after
their own attack or a declaration of no blockers, as Arena stops a player only
after the opponent's attack and after blocks; it orders their simultaneous
triggers so that plain effects resolve first, then triggers with targets, then
those that ask a question as they resolve; it searches their library where they
may (Trinket Mage's "you may search") when they know no card in it, as declining
then saves only a shuffle and the search may still find nothing; and it pays a
waterbend cost with mana whenever mana can pay it. The exact stops ask all four.
At the human's decision the session waits for one `choose(decision, index)`
command, naming the decision id it received; the session's record of the open
decision is the one place an answer is checked. AI decisions run on the session
thread, and a search may use a pool. The client renders the owned views it
receives over the session channel. Every session records seed, decklists, the
choice log, what chance produced and each turn's board as a replay file (§14),
rewritten at each decision of the human's, and the app resumes the newest
unfinished one on launch, from the latest turn's beginning where this build can
no longer replay it to its end. `vellum_protocol` owns the shared Rust types
used by the client and recorder. See
[Vellum 3D architecture](vellum-3d-architecture.md) for the client code map.

**Seats.** A game has two to six seats (`StartGame::seats`). Any number of them
may be humans (`StartGame::humans`: distinct seats, the local player's first;
empty plays all seats as agents, viewed from `P0`), and each other seat has its
own agent with its own decision counter, seeded from `SplitMix64(seed)` in seat
order, so a game of two keeps the seeds it had. The protocol names players by
`Side`, a seat's position in turn order as the viewer sees it, with the viewer
first (`Players::seats`; a game of two still serializes as `{you, opponent}`, so
old recordings load). A `PlayerView` adds what a larger table needs: each
player's `left` (why they left), hand size, command zone, commander tax and
commander damage, and the `LeftGame` event. A human who has left a game that
goes on gets no more decisions and keeps receiving views, so they can watch;
conceding twice ends the session. A game of more than two gives each AI seat a
time limit instead of a step budget (`vellum_session/src/ai.rs`, `effort`):
`DEFAULT_DEADLINE`, 1 second, at the default effort, and 0.25 to 4 seconds along
the start screen's effort slider. Replays record the format, every deck and
sideboard, every human seat and each agent.

**Best-of-three matches.** Two-player Constructed offers Best of 3 in Single
Player and hosted rooms. Best of 1 remains the default for new and legacy
requests, and ante is an independent opt-in. `Sessions::start` resolves a
`StartRequest` and applies Fair deal to the opening seed when requested.
`sessions::deck_choice::start_match` resolves deck choices, including random and
mirror, into a single `StartGame`. Given an already resolved opening,
`Sessions::start_game` starts a single game and `Sessions::start_match` starts a
best-of-three match. Game one uses the registered main decks and sideboards.

The coordinator in `vellum_session/src/sessions/matches.rs` keeps a stable
`MatchId` and allocates a fresh `SessionId` for each game. It accepts a result
once for the active game. A win, including one by concession, gives the winner
one point. A draw gives neither seat a point. A stall, error, disconnect or app
exit leaves the score alone. Abandoning the match is separate from conceding a
game. The second win ends the match without another editor.

**From a loss to the next deal.** The coordinator consumes the finished game's
`State::settlement` before opening the editor. It uses absolute seats and card
identities, including explicit transfers on a draw and cards brought in from
outside the game. Against the last committed split it removes all outgoing
copies first, taking indistinguishable copies from the main deck before the
sideboard. It then adds every incoming copy to the recipient's sideboard. This
preserves multiplicity even when the seats trade copies of the same card.
Temporary changes of control and zone do not change the owned pool. The final
result also records and shows ownership transfers.

Players can move copies between their two piles and submit an unchanged split if
it is legal. Done sends `SubmitSideboardRequest` with the match and completed
game, proposed main counts and basic additions. The host derives the seat from
the caller and the sideboard from that seat's authoritative pool. It checks the
exact pool, a main of at least 60, a sideboard of at most 15 and a dealable
table. Copies earned through ante stay in the pool even above the normal
registration copy limit. When the **entire owned pool** is below 60, the seat
must add exactly `60 - pool size` cards in any mix of Plains, Island, Swamp,
Mountain and Forest. A short main deck with at least 60 owned cards calls for
moving cards into the main. Authorized basics are recorded in the match and can
themselves be anted. Transfers and additions never alter saved decks.

The registered lists follow the public decklist policy (D19). The
viewer-relative `MatchView` shares the score, result, transfers and readiness.
Only the viewer's own opening split and lock are included during the break. The
AI starts from a legal fallback, using the public opposing registration and its
own pool to make deterministic, castable swaps while preserving usable mana and
companion eligibility where feasible. The fallback moves only the copies needed
to bring the split within the deal limits, in stable name order. For a shortage
it scores the colored mana requirements of the registered main and breaks ties
in Plains, Island, Swamp, Mountain, Forest order. At the end of the online 2
minute 20 second clock, the host commits the fallback for any unready seat. Solo
editing is untimed.

Once both splits are accepted, a fresh game deals from them with the same seats,
agent settings and ante option. The seed is the opening seed plus the zero-based
game ordinal, wrapping at 64 bits. Later games skip the Fair deal search. Under
CR 103.1 the previous loser takes the existing Play or Draw decision before
opening hands. After a draw the previous chooser chooses again. Only game one
uses the normal coin flip. Each deal rebuilds the game state, including wish
availability and companion eligibility, and the client drops the old game's
inputs, animations and undo history. A failed deal leaves the break recoverable
with previously accepted locks intact.

**Match recovery.** The host checkpoints accepted transitions before publishing
them. The match record beside the per-game replays keeps the resolved
registration, settings, game identities and seeds, chooser, score, settled
pools, locks, phase, remaining online clock and active replay reference.
`Sessions::resume_latest` and `Sessions::resume_save` restore the match through
one Continue target. Recovery reconciles the final replay by game identity so a
result and its transfers apply once, and preserves per-game replay and ledger
accounting. A locked seat returns to waiting while an unsubmitted draft may
reset. Rejoining preserves the remaining clock. Finished and abandoned matches
leave no Continue target. A rematch starts from registration, and old
single-game saves still load.

**Focused checks.** `ignite test 'rust:*best_of_three*'` covers score, chooser,
ownership, the exact shortage, AI swaps, wishes, companions and recovery. The
installed `TestApp` tests enter through `vellum_client_new`, the live feed and
`build_connected`. Run
`ignite test 'client-test:*best_of_three_installed_solo*' 'client-test:*best_of_three*relay*'`
for the
[solo ante match](../client/crates/vellum_client/tests/all/ffi/solo_play.rs)
that resumes the editor and finishes 2–1, and the
[relay match](../client/crates/vellum_client/tests/all/ffi/relay_play.rs) that
restores a locked guest after both apps quit, deals game two once, finishes 2–0
and starts a fresh match from registration.

**Several humans.** The session behavior described above is for the first human
seat, the local player's, whose views go to the callback given to
`Sessions::new`. The views of every other human seat go to
`Sessions::set_seat_views`, as `(Seat, GameUpdate)`. Each is drawn for that seat
from its own Observation (`Game::view_for`), so a seat never receives what it
may not see, and each engine event is in exactly one of a seat's views. Each
command has an `_as` form that acts for a named seat (`choose_as`, `click_as`,
`cancel_as`, `undo_as`, `pass_on_as`, `delegate_as`, `set_stops_as`,
`concede_as`, `propose_as`, `respond_shortcut_as`, `cancel_proposal_as`, in
`vellum_session/src/sessions/seats.rs`); the form without a seat acts for the
first human seat. A decision another seat answers is refused with
`SessionError::NotYourDecision`. A seat can be handed to the champion agent
(`Game::hand_to_agent`, recorded as `Entry::HandToAgent`) and given back to its
human at their next decision (`take_back`, `Entry::TakeBack`). Handing a seat
over drops its pass-on and undo points, since what the agent answers is not the
human's to take back.

**Multiplayer between apps.** The host's app runs the only engine. A guest's app
starts no `Sessions` and saves no replay: it shows the `GameUpdate`s the host
sends for its own seat and sends that seat's commands as numbered `SeatCommand`
messages (`vellum_protocol::multiplayer`), each answered by a `SeatReply`. The
host trusts nothing a guest sends. A command acts only for the seat the sending
key holds, through the `_as` forms. A frame over the wire's limits (8 MiB
compressed, 32 MiB of JSON), one that does not decode, or a message only a host
sends closes that guest's link with a journal line, and never panics the host. A
guest's identity is the endpoint key its transport authenticates. While the
players gather, the host keeps a room of seats (`Open`, `Host`, `Guest` or
`Agent`), in which each guest picks a deck and says it is ready. Once the game
starts, the host may hand the seat of a guest whose link dropped to the agent
(Let AI play), and the guest takes it back when the same key connects again; any
other key is refused with `Refusal::Started`.

**Connecting.** An app has one iroh endpoint for each key it uses
(`vellum_link_iroh::Endpoints`), and hosting, joining and the search for open
games share it. A relay delivers the traffic for a key only to the endpoint that
registered with that key last, so a second endpoint takes the room's or the
join's traffic and the other player's dial times out. A direct path between the
two apps hides this, which is why it shows only when packets must cross a relay.

`Join` and `Rejoin` reply at once and dial in the background, so that the player
sees `Connecting…`, can cancel (`CancelJoin`, or leaving the page) and the
session still answers other commands. A thread for each join dials every
`Timing::retry` until the host's `Welcome` arrives or `Timing::first` has
passed. The outcome arrives as `Input::Joining`, whose failures tell a bad
invite, an app that reached no relay and a host that did not answer apart;
success is the `Input::Room`.

The search for open games dials past peers (`peers.json`) while the player
watches for them (`SessionCommand::WatchLobbies`). It never runs while the app
hosts a room, is joining or has joined a game, whatever the screen asks, and
doing either cancels the probes in flight, so that a probe never competes with a
game for the relay. A hosted room has no close command, so it keeps the search
off until the session ends. A peer that does not answer is tried again after
twice the wait, up to a minute (`multiplayer/discover.rs`).

**Recovering a hosted game.** A hosted game survives a quit or a crash of any
app, both apps included. The host keeps `<data>/multiplayer/room.json` (`Room`:
the seats, the guests' keys, the endpoint's key file, the game's save, `over`
and `updated`), rewritten on every change of the room. A guest keeps
`<data>/multiplayer/last.json` (`Last`: the invite, the host's name, `over` and
`updated`). The main menu's Continue (`Continuable`) goes back to whichever the
player left last: the newest unfinished single-player save, the hosted room
while it can be resumed (in its lobby, or with an unfinished save that still
replays), or the joined game while it is not over. For the room it sends
`ResumeRoom`, which reopens the room on the same key, so the old invite still
works, and resumes its save; for the joined game it sends `Rejoin`, which dials
the invite in `last.json`. A host launched after a crash whose newest save is
the room's resumes the room by itself. A guest whose link drops redials every
`Timing::retry` for `Timing::window`, then shows that the host is lost and
redials every `Timing::slow` until the player leaves the game. Every path that
replaces the host's session (the console's `rewind`, a resume after the engine
panicked, recovery mode's `resume`) hands the new session to the room
(`Hosting::started`), which sends each guest its seat's latest view again; a
guest's console refuses to rewind or resume. The save records Let AI play, so a
resumed game keeps a guest's seat with the agent until that guest reconnects and
takes it back. A guest whose install lost its key (a new device) takes a seat
the host reopened (`ReopenSeat`, the waiting prompt's Open seat): the next key
the room does not know takes it under the old name, with its latest view. Once
the game is over Continue offers neither side's game. Until Play again, a guest
that reconnects through the Multiplayer page's Rejoin is shown the game's end
again, but a crash of the host's app ends the room. The test
`vellum_client/tests/all/recovery.rs` crashes the host's app, the guest's and
both at each stage of a game (the lobby, the mulligan, a spell on the stack, a
seat with the agent, between games, after a rewind) and checks that each seat
sees what it saw before.

The human plays under the smart stops of §15 by default. A setting switches to
the exact profile, which offers every priority. Milestone 1 offers a game
against any one agent.

**The deck choice.** A `StartRequest` names a mode and a deck by key.
Constructed accepts a random deck and defaults to a mirror match. Other modes
supply their deck lists and seat assignments. In Dandân, `decks[0]` holds the
80-card shared list and the session leaves `decks[1]` and both sideboards empty;
a fair deal, which compares two opening hands, is not offered for it. In a
shared game `PlayerView::shared` holds the two shared piles (`library` and
`graveyard`, bottom first) and both players' own `library` and `graveyard` are
empty; the client never reads the owner or side of an object in a shared pile,
and a locator that names a side (a shuffle, a scry) names the player who acted.
`script::Table::shared` holds the same piles for a script. The AI champion plays
a deck the overlay tunes no card of (`overlay::tunes`, which ignores basic
lands) with the derived values of `Knowledge::Estimate` at every tier and no
override, so it needs no entry for the shared deck.

**Objects kept between views.** A step changes few objects, so a view draws
again only those that may have changed and keeps the rest from the seat's view
before (`Drawn` in `vellum_view/src/protocol/build/drawn.rs`). The session keeps
the position each seat's latest view was drawn from, and an object is kept when
its record, layer results and knowledge are as they were there and the stores
have not changed (`State::object_unchanged`), and a permanent only while every
permanent is unchanged, since others name, restrict and count it. An object
whose view reads more than that, such as a cost that other cards change, is
always drawn again: a field of `ObjectView` that comes to read more of the game
needs a case in `Drawing::reads_more_than_itself`. An `ObjectView` is a shared
`ObjectRecord`, so the tables and scripts made from a view share its objects as
well. A debug build compares every view of one game in 16 with a view drawn in
full.

**Printings.** An `ObjectView` carries `printing`, an index into the printing
records of `vellum_card_records` built from `data/deck-printings.csv`, or `None`
for a card's ordinary printing. The engine cannot say which physical copy a card
is, because a shuffle deals identities anew among slots, so the session assigns
them (`vellum_session/src/printings.rs`). At the start of a game it makes, for
each card name with more than one printing, a queue of that name's printings,
each repeated by its copies, in an order drawn from a stream seeded by the
game's seed and apart from the game's own. A slot takes the next printing once
some player knows its identity, and gives it back to the end of the queue once
no player does, which is when a shuffle or a random order dealt the slot anew.
Both players' views show the same printing for a slot, a replay and an undo
assign the same ones, and no more copies of an art are visible than the deck
has. The AI never sees a printing, so two copies of a card stay interchangeable
to it.

As a practice tool, the human may take back their answers one at a time, from
any decision of theirs, across the agent's decisions and turns. The session
keeps a copy of the state at each of their last 500 decisions (`UNDO_POINTS`, 20
KiB each, more than a whole game's answers), random streams included, so going
back takes a play back without dealing the luck again: shuffles fall as they
did, and the cards drawn since come out again in the same order, which the human
now knows. An agent seeded by decision index goes back with it (`Agent::rewind`)
and decides again as play goes on. The choice log keeps everything taken back
and an `Undo` entry, so a replay goes back too. The engine is untouched.

## 20. Open questions

- **Hidden decklists.** An opponent's 75 might not be shown, but the metagame
  narrows it to a few lists. Whether the AI keeps D19's public decklists or
  deals each world's list from the metagame is open.
- **Rollout horizon and node storage beyond Milestone 1** (§19.1): whether a few
  turns and an evaluation beat full games, and whether states in nodes visited
  twice beat replay from the root.
- **Per-matchup builds** (§6.4): the experiment, once the champion benchmark
  exists, adopted at 10% or more.
- **To measure once the engine runs:** how often layers recompute with equipment
  attached all game (§9), and what declaring combat one creature at a time costs
  a rollout against declaring a whole attack at once (§11).

### Known-combo shortcuts (built)

A loop that a player repeats by hand, such as casting Acererak the Archlich
again and again for free, can be proposed as one action, following the shortcut
rules. CR 733.2a: "the player with priority may suggest a shortcut by describing
a sequence of game choices, for all players", which must include the number of
iterations. CR 733.2b: each other player, in turn order starting after the
proposer, "may either accept the proposed sequence, or shorten it by naming a
place where they will make a game choice that's different than what's been
proposed." The shortcut lives in the session
(`vellum_session/src/game/shortcut.rs`), like Undo and pass-on, so it adds no
engine decision and the oracle harnesses need nothing.

- **Where entries live.** A shortcut is data: one file per shortcut in
  `vellum_cards/src/shortcuts/`, holding `pub static SHORTCUT: ShortcutDef`. It
  names the pieces and their zones, one iteration of casts, activations and
  passes, fixed answers to the decisions the loop raises, options whose
  alternatives the proposer picks for the whole run, and its outcome (`Win`, or
  a `Times` count the player chooses, with a `Finish` that says how the agents
  learn whether the loop wins this turn). Card names appear only in these files.
  At game start the session keeps the entries whose every piece card is in some
  decklist, main or sideboard, and a game with none pays nothing.
- **The trial run.** At each human seat's priority decisions, for each kept
  entry whose pieces are in place, the session runs the shortcut on a copy of
  the state with every option at its default and the other players passing. A
  `Win` entry is offered if the proposer wins within 10,000 iterations, and a
  `Times` entry if two iterations complete. Each other alternative is tried
  alone, which sets whether the offer shows it as working. Where the shortcut
  targets an opponent and the proposer has more than one, the offer lists them
  in turn order, the next one the default; once the chosen one has left the
  game, the loop turns to the others. Offers reach the client in
  `DecisionView::shortcuts`, and the client proposes one with the
  `propose_shortcut` command.
- **Real rules.** Running a shortcut plays real casts, activations, triggers and
  resolutions, so Platinum Angel or a completed Tomb of Annihilation changes the
  result as it would by hand. If an iteration fails, the run stops after the
  last whole iteration, the proposer gets the decision the game is at, and
  nothing is undone.
- **Proposals and answers.** The human proposes with `propose_shortcut`: a
  shortcut, the count, the picks for its options and the opponent. The session
  tries the proposal again with those, and refuses it if the trial fails. Each
  other player then answers in turn order after the proposer (CR 733.2b):
  `Accept`, or `RespondAt(n)` to decide for themselves in iteration `n`. An
  agent that had nothing but passes and mana abilities at its priorities in the
  trial's first iteration accepts, and one that had more responds at iteration 1
  (`vellum_search::shortcut::respond`). Every other human is asked in turn, even
  one who could only pass, and nothing runs until they answer
  (`vellum_session/src/game/proposals.rs`): they see `Status::Proposed` with a
  `ProposalView` and answer with the `respond_shortcut` command, the client's
  responder modal with "Accept" and "Respond at" and a stepper from 1 to the
  count (`Until they win` for a loop that runs until the game ends; the stepper
  is then capped at 1,000,000). The proposer sees `Status::AwaitingResponses`, a
  bar reading "Waiting for opponents", and may withdraw the proposal with
  `cancel_proposal`, which gives them back the same priority (CR 733.2a: a
  player may suggest a shortcut "before any other player acts"). A guest's
  answer and withdrawal travel as `SeatCommand::Respond` and
  `SeatCommand::CancelProposal`. The game log says "will respond at iteration n"
  for each player who named one.
- **Agent proposals.** In a game with a human seat, at an agent's priority, the
  session asks `vellum_search::shortcut::propose` before the agent decides, at
  most once a turn for each agent. A proposal it returns goes to the other
  players as a human's does, through the same answers.
- **The live iteration.** With `n` the earliest `RespondAt`, the iterations
  before `n` and after it run with the session passing for the other players and
  no search. In iteration `n` they choose at each of their priorities. If one
  takes any action other than passing, the run stops there and the game goes on
  normally. If every player accepts, no iteration is live.
- **The save entry.** A run is one `ShortcutEntry`
  (`vellum_save/src/save/shortcut.rs`) in the choice log: the proposer's seat,
  the shortcut's card and pieces, the count, the picks, the opponent, each other
  player's answer and how many iterations ran. The live iteration's answers
  follow it as ordinary entries. Replay finds the shortcut again among the kept
  ones and re-runs it from the same state with the same seed and the recorded
  answers, and one Undo takes back the whole run.
- **Script and log.** The first iteration animates as normal. The later ones
  produce one script segment showing the net change, and the game log gets one
  line for the loop and its count.

Loops that no entry describes are played by hand.

- **The agents' trials.** `vellum_search::shortcut` plays the same entries on a
  copy of the game. A `Win` entry counts as won where its trial wins. A `Times`
  entry with `Finish::AttackWithAll`, such as Kiki-Jiki copying Pestermite,
  starts only at its player's precombat main phase priority with the stack
  empty. Its trial plays the iterations, then the turn's combat: every creature
  that can attack does, at the opponent with the least life, and the opponents
  block as the rollout policy would. `propose` names the smallest count of 1, 2,
  4 and so on, up to the entry's `max` capped at 256, after which that attack
  wins (CR 733.2a). The rollout rule, the prover and the rollouts value these
  loops through the same trial, and `GameTable::has_win_goal` counts such an
  entry as a way to win.

### Designed, not built

- **A third seat.** §12.4 says what breaks.
- **A card from outside the game in a subgame.** The subgame's table holds no
  sideboard.
- **Omen cards** and votes. Omens follow the Adventure pattern; votes are a new
  store entry.

## Appendix: decisions

| ID  | Decision                                                                                                                                                      | Why                                                                                                                                                                                                                    |
| --- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| D1  | Typed Rust data for abilities, interface and behavior alike (**K1**); transactional replay for pauses at tree nodes and in the UI, inline answers in rollouts | Dispatch costs about 0.02% of a rollout; the engine and its tools must inspect abilities; resolutions must pause without callbacks or step enums; rollouts never need to pause, and replaying there would cost 2 to 3% |
| D2  | One exact engine; speed from representation plus restriction profiles                                                                                         | dirac shows exact and fast coexist; two implementations double the card work; search exploits approximations                                                                                                           |
| D3  | Flat `Copy` state, fixed capacities, no heap                                                                                                                  | One-`memcpy` copies and zero allocations are the proven pattern; copy-make suits determinized root-parallel search                                                                                                     |
| D4  | u8 slots, 256 objects, decks to 100, generous queues, about 17 to 20 KiB; copies 170 ns or less                                                               | Fits L1 on both core types; token and storm decks do not stall; emblems as a bitmask; a 20 KiB copy measured 167 ns and rollouts copy once, so a leaner layout buys little                                             |
| D5  | Base plus derived arrays, full recompute when dirty, pairwise 613.8 test                                                                                      | Reads are array loads; the cube has few active effects; incremental schemes are where layer bugs live                                                                                                                  |
| D6  | Offer only distinct consequences                                                                                                                              | One surface for the UI and search, which search profiles only restrict; branching never multiplies by outcome-neutral factors                                                                                          |
| D7  | Mana solver picks taps (keeping the most costs payable, in rollouts too; the human's payments look ahead), offers resource trade-offs, `manual_mana` flag     | Payability needs a solver anyway; sacrifices and life are real decisions; tap choice rarely is; searching tap plans costs about 1 µs a cast                                                                            |
| D8  | Sequential combat picks with legality-aware candidates; division by distinct outcomes                                                                         | Whole-declaration decisions are combinatorial; defenders and divisions are real decisions                                                                                                                              |
| D9  | Engine-tracked knowledge over public slots; shuffles rebind identities; Observation as a borrowed view                                                        | The chokepoints are in the engine; every engine that tracked knowledge elsewhere leaked; a masked copy per decision would cost over 10% of the budget                                                                  |
| D10 | Typed `Event` enum for about 30 kinds, per-kind indexes, set-carrying events                                                                                  | One replacement and trigger protocol; everything-is-an-event is slow; per-primitive hooks drift                                                                                                                        |
| D11 | Distinct `Stalled(reason)` terminal scored as a draw                                                                                                          | Budgets are unavoidable; a stall must be distinguishable from a rules draw in tests and statistics                                                                                                                     |
| D12 | Crates: card vocabulary, kernel, rules, set crates and their registry, scenario, search, session, cli, bench, app (§16)                                       | The engine knows no card; card edits do not rebuild rules tests; the AI cannot reach engine internals                                                                                                                  |
| D13 | Scenarios as Rust-built serde values, strict runner, exported to XMage and Forge                                                                              | Typo-safe authoring with the compiler's help; one scenario, three engines                                                                                                                                              |
| D14 | Rust `GameSession` on its own thread, seat views over a channel and replay files                                                                              | AI thinking can run while the client renders, and the view contains only what its seat can see                                                                                                                         |
| D15 | A scripted expert system behind an `Agent` trait over Observations                                                                                            | Plays sanely in Milestone 1 and supplies the benchmark's positions; no API change for MCTS                                                                                                                             |
| D16 | Per-core budgets measured on rollouts as MCTS runs them; metrics first-class                                                                                  | The per-decision budget drives the layout; random games undercount the decisions search pays for; machine-wide numbers reward degenerate games                                                                         |
| D17 | This document at `docs/engine-architecture.md`, engine plus boundaries                                                                                        | Reference material every session reads; the interfaces the UI and AI consume are written down                                                                                                                          |
| D18 | Search profiles give priority only at smart stops                                                                                                             | A held fetchland or instant makes most of a turn's 16 to 20 priority passes into decisions; smart stops cut decisions 2.5 to 3 times, which no codegen recovers                                                        |
| D19 | Registered decklists are public. Each seat's sideboard edits are private (§19.2).                                                                             | The AI is built for open decklists; determinization deals each list's unknown remainder, so no belief model is needed                                                                                                  |
| D20 | A dense per-game table over the game's known cards; per-matchup builds only on a measured gain of 10% or more                                                 | Decision cost is generic machinery whose work depends on the board; the table gets most of specialization's gain                                                                                                       |
| D21 | A table-driven rollout policy with no copies or lookahead, about 300 ns per decision                                                                          | Policy cost multiplies every rollout decision; lookahead costs seven times the engine; weaker rollout players gave better estimates in Cowling et al.                                                                  |
| D22 | A `search` build with fat LTO, abort and the M4 CPU target, then PGO trained on the champion benchmark                                                        | An estimated 5 to 20% for a build profile; the app follows only once the gain is measured                                                                                                                              |

## Appendix: structure decisions

The decisions of the rebuild for 50,000 cards (2026-11-10), as shipped. Numbers
missing from the list were about how the rebuild was run.

| ID  | Decision                                                                                                                                                                                                                                                                                        | Why                                                                                                                                                                                          |
| --- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| K1  | A card's behavior is typed effect data run by one interpreter; a `CustomBody` is the escape hatch (§6). The count gate holds with no bump; a change that cannot hold it after three attempts lands if it adds under 1% (raising the bar by that much) and otherwise stops for a human decision. | Opaque bodies force hand-kept metadata on every card. Abilities resolve 10 to 20 times a game, so dispatch is about 0.02% of a rollout. K3, K9 and K13 all read the data.                    |
| K2  | Printed characteristics come from Scryfall, for the whole pool, through the card store. A card gets a Rust file, under a generated header, only when it gets written abilities (§6.2).                                                                                                          | Nobody types a cost or a type line, and keyword-only creatures need no authoring. About 30,000 stub files would be rebuilt by every vocabulary edit and rewritten by every Scryfall refresh. |
| K3  | The bar for a card is tiered: rules-library effects carry hand-written scenarios, and a card built only from them gets generated scenarios (§17).                                                                                                                                               | Hand-written scenarios for every card would be about 5.8 million lines and hours of oracle time.                                                                                             |
| K4  | Struct fields hold only what the Comprehensive Rules give that thing. What a card creates lives in three stores: Effects, Memos and Trackers (§4.5).                                                                                                                                            | Each one-card flag hand-rolled its own duration, expiry, layout conversion, save description and observation.                                                                                |
| K5  | The rules library is free functions over `Game` and `Resolution`, in modules named for the Comprehensive Rules (`actions::scry`, `tokens`).                                                                                                                                                     | An agent reading "Scry 2" or a rule number finds the file by name, and each file stays small.                                                                                                |
| K6  | `vellum_kernel` owns the state. Its fields are private; other crates use typed mutators, queries and order-free sets (its `lib.rs` is the contract).                                                                                                                                            | Ten of the first 17 logged bugs needed a chokepoint nothing enforced. A crate boundary enforces it at compile time.                                                                          |
| K7  | Card data says what the card says ("each opponent", "defending player"). The kernel's API reaches players through sets and orders, never a two-player shortcut; multiplayer rules ask the same API (§12.4).                                                                                     | Card data cannot be re-audited cheaply.                                                                                                                                                      |
| K8  | Card files are grouped by first-printing set, in a crate per release year (halves or quarters of a year past 1,200 cards), with every registry generated at build time (§6.2).                                                                                                                  | A set is how work is batched, a one-card edit rebuilds one crate, and parallel agents never edit a shared list. A one-card rebuild depends on the crate's size (measurements below).         |
| K9  | Generic agents derive card knowledge from definitions (`values.rs`, `estimate.rs`). Hand-tuned numbers survive only as a per-deck overlay (`vellum_search/src/overlay/`).                                                                                                                       | A table keyed by card name cannot cover the pool. The overlay keeps the WU mirror's strength.                                                                                                |
| K10 | A prompt is one of about ten shapes plus a purpose from a closed list (§7.1).                                                                                                                                                                                                                   | Half the old prompt kinds served one card. A shape is built once, so a new card needs no protocol or UI change.                                                                              |
| K12 | The kernel, rules and card crates have no runtime dependencies. Tests use `proptest` and `insta`; tools use mature crates freely.                                                                                                                                                               | The hot path needs exact layout control. Fuzz failures need shrinking.                                                                                                                       |
| K13 | A definition renders back to Oracle-style text (`vellum_card_text`), compared with Scryfall's.                                                                                                                                                                                                  | A cheap model's typical error is a plausible definition that differs from the card, and rendering makes it mechanical to find.                                                               |
| K16 | Vellum stays Apache-2.0 and takes no card data, vocabulary or design from Forge. Forge is a test oracle and, in `just census`, a count of mechanics. A card brief cites Oracle text, rulings and the MIT-licensed XMage class.                                                                  | A translator from Forge's scripts would be a second vocabulary of about 1,600 hand-mapped script entries for 83% of its cards (measurements below), at the cost of a permanent GPL.          |
| K17 | Source files are written under 800 lines; the `file-length` check refuses one over 860 (with a shrinking allowlist).                                                                                                                                                                            | Appending to a big file is an agent's path of least resistance.                                                                                                                              |
| K18 | Every run of every check is logged, and each failure gets an inferred verdict: flaky, stale test, caught a bug or selection miss (`verdicts.py`). `just ci-report --prune` lists the checks a fixed pruning rule deletes or moves on that record (`prune.py`).                                  | A verdict an agent must write costs tokens and drifts toward "caught a bug"; the fix's diff already says which it was.                                                                       |
| K19 | Ignite selects native interface checks by their declared inputs and recorded results.                                                                                                                                                                                                           | `Board.tsx` changed in a quarter of all commits, so choosing by file would choose everything.                                                                                                |
| K20 | A UI fix adds the broken state to what the generic audits run over. A scripted check is the exception and says in a comment why no audit can express it.                                                                                                                                        | Audits found most of the real UI bugs, and scripted checks caused nearly all the stale and racy failures. Only audits scale to generated specs for every card.                               |
| K21 | A failed check reruns once; one that passes is flaky, fails nothing, and a second flake switches it off with a ticket. A tip failure names its culprit landing before its regression ticket is filed.                                                                                           | A racy test should not charge an unrelated change.                                                                                                                                           |
| K22 | MTG Arena is the reference for flow, motion, timing, table layout and wording; Vellum keeps its own skin. Vellum differs only by a numbered exception in [ui-conventions.md](ui-conventions.md).                                                                                                | Prose rules were read differently each time; a recording can be measured.                                                                                                                    |
| K23 | For each update the session builds, per seat, a script of steps of a closed list of motion verbs covering every visible change, arrows, combat lines and marks included (`vellum_view/src/script`). Engine events carry their cause and group (§8.1). The UI plays scripts and infers nothing.  | The UI rebuilt a timeline from snapshots and guessed causes the engine knew.                                                                                                                 |
| K24 | Scripts are held to invariants: replaying a script on the previous view gives the next view, and no arrow points at an object that is moving or gone. Text snapshots exist only where a person wrote the expectation.                                                                           | Invariants scale to the pool; a snapshot per card is a change detector that one verb change rewrites everywhere.                                                                             |
| K25 | The retained native scene plays scripts on a clock the replay tools can step. A step ends when its animation ends.                                                                                                                                                                              | Fixed waits and several animation systems sharing a screen were the seams that flickered.                                                                                                    |
| K26 | A prompt's state lives in the session. Each click is a command; the answer is marks from a closed list and the state of each button.                                                                                                                                                            | A prompt interaction becomes a Rust test, and the phone behaves identically.                                                                                                                 |
| K27 | Each verb's motion values are Vellum's own data. Replay checks measure the motion and `just b3d motion-film` films it beside available Arena samples.                                                                                                                                           | Asking only whether something moved passed fixes the user reported again.                                                                                                                    |
| K28 | The design language is data (`data/ui-conventions.json`): each verb, each mark, the numbered exceptions and the cases Arena does not show. `docs/ui-conventions.md` is generated from it.                                                                                                       | Nothing forced the code and the prose to agree.                                                                                                                                              |
| K29 | What the recordings do not show is composed from existing verbs and shapes and listed. The phone shares the stage and keeps its own layout.                                                                                                                                                     | 50,000 cards cannot each need a decision, and the recordings are desktop only.                                                                                                               |

### Measurements behind the structure

Taken 2026-11-10 to 2026-11-12 on the development machine (M5 Max), under load
from other sessions.

**Compile scaling** (K1, K8). 10,000 generated cards shaped like Counterspell,
75 lines each, against the engine before the rebuild:

| Layout                             | `cargo check` | Release build | One-card edit | Peak compiler memory |
| ---------------------------------- | ------------- | ------------- | ------------- | -------------------- |
| One crate, Rust bodies             | 30 s          | 89 s          | 13 s          | 4.1 GiB              |
| 16 crates, Rust bodies             | 6.5 s         | 7 to 12 s     | 0.9 s         | 1.5 GiB              |
| One crate, no function bodies      | 34 s          | 34 s          | 7.5 s         | 3.5 GiB              |
| One crate, no bodies, no scenarios | 9 s           | 8 s           | 4.8 s         | 1.4 GiB              |

Scenarios are three quarters of the compile cost, so they build only for tests
and tools (`scenarios` feature).

**Scale rehearsal.** `just scale --assert --edits 8` clones the implemented card
files into 50,000 definitions in 66 set crates of 387 to 1,212 cards, sized like
the real groups, and builds them with the real build scripts. It records the
logical size of Cargo's `target` directory in bytes after the release build and
again after all the edits. Both sizes appear in the build table and in
`$VELLUM_CACHE/scale/build-report.txt`. They have no budget. On 2026-11-12, at a
load of 11 to 15:

| Measure                                 | Result             | Budget |
| --------------------------------------- | ------------------ | ------ |
| Cold `cargo check`, with scenarios      | 58.7 s (415 CPU-s) | 60 s   |
| Release build                           | 31.4 s (161 CPU-s) | 180 s  |
| Rebuild after one edit, median of eight | 1.4 s              | 2 s    |
| Largest compiler process                | 1.13 GiB           | 4 GiB  |

- The cold check is close to its budget in every run.
- A one-card rebuild is the edited crate's recheck plus about 0.45 s before
  Cargo starts a unit, 0.25 s of its build script and 0.2 s of `vellum_cards`'
  recheck. The edited crate's recheck grows with its size (1.55 s at about 1,350
  cards, 0.6 s at about 680), which is why a crate holds at most about 1,200.
- Set crates' tables are statics and scenarios are gathered at run time; as
  `const` tables, the registry re-evaluated every card's scenarios (145 s, 5.9
  GiB). Each set crate writes its own cards' names, so an edit reruns only its
  own build script.
- More crates cost more to link: 164, 212 and 220 release CPU-seconds at 37, 74
  and 111 crates.
- The card store is 22.5 MiB with 34,195 card keys. App start-up (321 ms) and
  the built UI (13.7 MB) did not grow with it.

**Forge's vocabulary** (K16). A census, not a design input. Across 34,134
scripts, ignoring parameters, there are 450 distinct effect types, static modes,
trigger modes and replacement events, plus 222 keywords. Counted at the level a
translator would have to map (names, parameter keys, filter properties,
references and computed variables), there are 6,199 distinct entries, and the
most common 1,600 fully cover 82.8% of scripts. 36% of scripts compute a value
through a script variable, 28% chain sub-abilities and 12% keep remembered
state.

## Appendix: keystone decisions

The decisions of the rules keystones epic (**R**, taken 2026-11-13) and of Part
II of Project 50k (**P**, taken 2026-11-15 and revised 2026-11-20), as shipped.
Where the work was built differently from the decision, the entry describes what
was built.

### The rules keystones (R)

Seven principles ran through this work: every event, replacement, trigger and
rule change is found through a per-kind mask of who listens, so a mechanism with
no listener costs one AND; the game table records at game start which mechanisms
either deck can produce (`table::Capability`), so a flag false all game makes
its branch free; a mechanism that needs more room than `Small` has stalls into
`Large`; the engine plays the exact rules and search gets its speed from
profiles; a mechanism is a vocabulary entry and its arm in the rules; each lands
with its numbers; and each rules question ("does this object have this ability",
"what are its copiable values") is answered by one kernel query.

| ID  | Decision                                                                                                                                                                                                                                                                                                 | Why                                                                                                                                                                  |
| --- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| R1  | Keystone cards are chosen by what is expensive to retrofit: how card data is written, what the kernel assumes an object is, and what the decision protocol assumes. 24 keystones and their partners; no complete deck.                                                                                   | Popular decks are mostly easy cards, so choosing by popularity delivers the hard cases late. Breadth is cheap to add later; a wrong assumption in the kernel is not. |
| R2  | A mechanism the test decks do not use costs them nothing. The count gate is raised for a mechanism only by under 1% after three attempts (**K1**).                                                                                                                                                       | Past the 1% allowance, this is the one bar an unattended run cannot argue its way past.                                                                              |
| R3  | Each deck of the champion benchmark's pool costs about as much per step as the others: a deck whose instructions per step pass 1.5 times the pool median when it joins gets a profiling ticket, and one that creeps files a ticket ([benchmarking.md](benchmarking.md#the-champion-decision-benchmark)). | The champion's budget is engine steps, so a deck that costs more per step gets a weaker opponent. The per-deck report finds it before a player does.                 |
| R4  | `State<Small>` stays within 22 KiB. Last-known information is one table of the state rather than a record in every waiting trigger, and an `Object` is 22 bytes aligned to two.                                                                                                                          | A state and its scratch copy must fit the 64 KiB first-level cache of a Performance core.                                                                            |
| R5  | The layers stay one full recompute from base, applied one layer at a time. A same-layer dependency is found by applying one effect to a scratch copy and seeing whether the other changed (§9).                                                                                                          | A table of card pairs cannot cover 50,000 cards. The trial runs only when two effects share a layer and one writes what the other reads.                             |
| R6  | Each replaceable happening builds a typed proposal before it changes the state, and replacement effects rewrite it (§8.2). A step that may have to ask a player runs on the scratch copy, as a resolution that can pause does (§7.3).                                                                    | No general hook on events. A typed value per kind keeps each gate one AND and lets the compiler check each rewrite.                                                  |
| R7  | An object's copiable values are a face of a definition plus a short list of copy exceptions. `Object::card` holds the definition the object has the values of; the card it really is, where that differs, is a memo.                                                                                     | `State::copiable` is on every hot path, so a copy must cost it nothing. One representation serves copies, copies of copies and merged permanents.                    |
| R8  | Outside the battlefield an object's characteristics are computed when read (§9).                                                                                                                                                                                                                         | Layer results for all 255 slots would add 5 KiB, and effects that reach other zones are rare; a game without one pays a length test.                                 |
| R9  | A color word, land type or creature type in an ability is a value of a private type, read through the word changes of the object the ability is printed on; an ability on the stack reads its source's changes as they were.                                                                             | A text change (CR 612) must reach every such word, and making the read the only way to the value turns a missed one into a compile error.                            |
| R10 | An ability on the stack is named by its place on the stack, which the kernel repairs when an entry leaves (§5).                                                                                                                                                                                          | A field in each of 64 entries is copied by every rollout. The repair walks the entries left, which are few.                                                          |
| R11 | A merged permanent is one object in the slot it always had, its other cards in a zone of their own. A phased-out permanent leaves the battlefield list and bitboard and keeps its zone and incarnation (§5).                                                                                             | Both keep "one slot is one object" true for every reader, and every walk of the battlefield skips the cards underneath and the phased-out permanents for free.       |
| R12 | A `Decision` names the player it belongs to and the player who answers it. A hidden pick constrains determinization. A named card is one of the game's cards or "another card".                                                                                                                          | Each is an assumption of the session, the saves and the UI as well as the engine, so it was cheapest to settle while few cards depended on it.                       |
| R13 | A loop of mandatory actions is a draw (CR 104.4b), found by a repeated canonical hash (§12.2). Optional loops that a shortcut entry describes are proposed as one session-level action under CR 733.2, answered by each other player, and run as real casts and activations (§20).                       | The draw is a rule. The shortcut is a session feature, not a search one, and the longest line among the keystones is about 60 decisions against a budget of 500.     |
| R14 | Every keystone is playable in the app from both seats with the prompt shapes and animation verbs that exist, and agents answer every new decision legally.                                                                                                                                               | The protocol changes of R12 are proven only by a session, a save and a UI that use them. Polish for cards in no supported deck is not worth its cost.                |
| R15 | Three foundation groups (events and listeners, layers, replacement) landed first and in order; five groups of keystones followed in parallel, with a review of each and an audit after the foundations.                                                                                                  | The foundations edit the same kernel and rules files.                                                                                                                |
| R16 | Nothing may assume a library or graveyard has one owner, so that a shared zone can join (§12.4). Subgames, restarts, banding and casting during a search were designed here and built by Part II.                                                                                                        | A shared zone is a constraint on every change, not a feature of one.                                                                                                 |

### Part II (P)

| ID  | Decision                                                                                                                                                                                                                                                                                                                                                                                                                                                    | Why                                                                                                                                                                                                     |
| --- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| P1  | A card is a hand-written Rust file. Oracle text is never parsed, at build time or run time. The brief's drafter reads Phase's published parse of every card as JSON at authoring time (the `phase_draft` package); nothing of Phase is built. Card files are also written in bulk at authoring time: `just card ingest` writes the file of every card with a complete draft and keeps it only when it passes the landing rule (§17.3).                      | Two thirds of cards have a sentence no other card has (measurements below), so a parser would need a grammar of composition. Rust files passed the 50,000-card rehearsal and are type checked for free. |
| P2  | A card needs no hand-written scenario when its generated scenarios kill every mutant of its definition that the oracles can see and agree with XMage and Forge (§17.3). Hand-written scenarios belong to vocabulary entries and to cards with rulings the generator cannot reach. As built, the condition held fully for one new card in eight. A file that `just card ingest` wrote says `unread` on its `// Provisional` line until an agent has read it. | Scenarios were three quarters of card-file lines and of card compile cost. **K3** intended this.                                                                                                        |
| P3  | A card file cites the Comprehensive Rules only where the card relies on something no vocabulary entry says. Rules code and vocabulary entries keep their citations.                                                                                                                                                                                                                                                                                         | Half of a definition was quotes of rules the vocabulary entry already cites.                                                                                                                            |
| P4  | The card workflow was built and measured on twelve candidate cards, six of which landed. No whole set was implemented.                                                                                                                                                                                                                                                                                                                                      | A set run is its own epic; Part II was about structure.                                                                                                                                                 |
| P5  | Three families of keystones were built, 29 cards: turn and game structure, casting and combat exceptions, and card shapes with face-down cards and cards from outside the game. Each item of logic that serves one keystone is behind a `Capability`.                                                                                                                                                                                                       | The three change engine structure. The monarch, the initiative, day and night and voting are mostly new store entries, left to set work.                                                                |
| P6  | The first keystones are audited with a rulings ledger, which a check holds complete, and with fuzzing and exhaustive search over a pool of only keystone cards (§17.3, §17.4).                                                                                                                                                                                                                                                                              | Rulings are a bounded list of what each card must do. Lockstep games against the oracles would need a decision bridge that is fragile on exactly these cards.                                           |
| P7  | The compiler refuses the bug classes it can: `clippy::wildcard_enum_match_arm` and the four cast lints are denied in `vellum_kernel`, `vellum_rules` and `vellum_card`; only the kernel walks a set in slot order; object references are typed by what they point at (§5); every scenario plays in both state layouts (§17.1). A memo that names an object which can leave while the memo lasts holds a link, its slot and incarnation byte.                | The guard table below.                                                                                                                                                                                  |
| P8  | Each engine module declares the Comprehensive Rules it implements, and the `rule-ownership` check holds a file's citations to that range (§16.1). The engine was reorganised once to match. The 800-line limit stays.                                                                                                                                                                                                                                       | About 30 files had been cut at the limit instead of at a boundary. The same data is a coverage map of the rules.                                                                                        |
| P9  | Shared card helpers are prelude functions that compose vocabulary (§6.3). The brief drafts definitions, and `just set plan` sorts a set's unwritten cards by what they need.                                                                                                                                                                                                                                                                                | A named composition can cover many cards with one function.                                                                                                                                             |
| P10 | The engine reads the shape of a game from one `Format` (§12.4). Two-player constructed and the shared-deck format exist, as one byte whose getters are constants wherever the two agree.                                                                                                                                                                                                                                                                    | Subgames, restarts and the shared deck needed it, and a byte that no hot path reads costs rollouts nothing.                                                                                             |
| P11 | The engine's files moved to their rule-owned places first, in a chain of changes that moved nothing but paths. Each module then had one pass that converted it to typed references and simplified it. No line count was a gate.                                                                                                                                                                                                                             | Learning a module is most of what a session costs, so two trips would cost twice. A keystone conflicts with a move and not with the rest of a pass, so only the moves came before the keystones.        |
| P12 | Compile cost is measured by Ignite's rebuild counts, and Ignite's `slow-crate` rule files the work for the crate agents spend most on rebuilding. Every card's tests run on an engine change while the pool is small; they become a check family with one check a card once it is in the thousands.                                                                                                                                                         | Per-card tests cost about 0.1 CPU-seconds a card: seconds at 189 cards and over an hour at 50,000. Ignite reruns a check only when its inputs change.                                                   |
| P13 | New keystones have no UI bar. The session's views and animation scripts cover a new object state with existing prompt shapes and verbs, so the script checks keep passing.                                                                                                                                                                                                                                                                                  | The UI was moving to Vellum 3D.                                                                                                                                                                         |
| P14 | The performance bars carry over: the count gate is raised for a mechanism only by under 1% after three attempts, each deck's instructions per step are tracked against the pool's median, and `State<Small>` stays within 22 KiB. Subgames live only in `Large`.                                                                                                                                                                                            | A mechanic the WU mirror does not use must cost it nothing.                                                                                                                                             |
| P15 | Design, keystone and review work ran at the high tier; partner cards, sweeps and measurements at the middle tier; drafted cards at the light tier. None ran on Fable.                                                                                                                                                                                                                                                                                       | The designs came from the one session that planned them.                                                                                                                                                |
| P16 | Out of scope for the core's cards: un-cards, Alchemy cards and cards that only matter during a draft. A module may implement them (`docs/modules.md`). Omen and Station cards are left to set work (§20).                                                                                                                                                                                                                                                   | The target is every other known card.                                                                                                                                                                   |

### The keystone cards

A keystone is a card chosen because it forces one of the decisions above. A
partner is a card its scenarios need, or the second half of a classic
interaction. Keystone families are listed in
`vellum_card_names::KEYSTONE_FAMILIES`; the rulings ledger records the rulings
covered for those cards.

The thirteen Legacy families (opening hands, the Eldrazi lands, fast mana, the
designations and the rest) each name their cards in
`engine/crates/vellum_card_names/families/<family>.toml`.

| Group                | Keystone                        | What it forces                                                                                               | Partners                                                                                                                                                                                                     |
| -------------------- | ------------------------------- | ------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Layers               | Blood Moon                      | Layer 4 over a filtered set; a type change that removes abilities; a dependency                              | Urborg, Tomb of Yawgmoth; Dryad Arbor; Glorious Anthem                                                                                                                                                       |
| Layers               | Humility                        | Ability removal and base power and toughness over every creature                                             | Tarmogoyf, Dress Down                                                                                                                                                                                        |
| Layers               | Opalescence                     | With Humility, the classic test of timestamps and CR 613.6                                                   |                                                                                                                                                                                                              |
| Layers               | Oko, Thief of Crowns            | One effect across layers 4, 5, 6 and 7b on a locked-in object; an exchange of control                        | Leonin Scimitar                                                                                                                                                                                              |
| Replacement          | Chains of Mephistopheles        | A draw replaced by instructions that themselves draw                                                         | Notion Thief, Griselbrand                                                                                                                                                                                    |
| Replacement          | Life from the Loam              | Dredge: an optional replacement that works from the graveyard                                                |                                                                                                                                                                                                              |
| Replacement          | Rest in Peace                   | A replacement of every move to a graveyard                                                                   | Tarmogoyf                                                                                                                                                                                                    |
| Replacement          | Containment Priest              | A replacement that asks how the object got there                                                             | Flickerwisp                                                                                                                                                                                                  |
| Replacement          | Mother of Runes                 | Protection: prevention, targeting, blocking and attachment at once                                           | Circle of Protection: Red, Furnace of Rath, Lightning Bolt                                                                                                                                                   |
| Other zones and text | Painter's Servant               | A color given to cards in every zone; a value chosen as it enters                                            | Force of Will, Circle of Protection: Red                                                                                                                                                                     |
| Other zones and text | Mind Bend                       | A text change to color words and land types                                                                  | Dandân, Crystal Spray, Lord of Atlantis                                                                                                                                                                      |
| Other zones and text | Underworld Breach               | An ability given to cards in a graveyard; a cost that exiles other cards; a long loop                        | Lion's Eye Diamond, Brain Freeze                                                                                                                                                                             |
| Copies               | Phantasmal Image                | Entering as a copy; exceptions that become copiable values; a copy of a copy                                 | Quicksilver Gargantuan                                                                                                                                                                                       |
| Copies               | Thespian's Stage                | Becoming a copy while keeping an ability; a state trigger                                                    | Dark Depths                                                                                                                                                                                                  |
| Copies               | Fork                            | A copy of a spell with its choices, new targets and a changed color                                          | Tendrils of Agony, Braingeyser                                                                                                                                                                               |
| Costs                | Trinisphere                     | The whole order of CR 601.2f                                                                                 | Thalia, Guardian of Thraben; Force of Will; Gurmag Angler                                                                                                                                                    |
| Costs                | Pithing Needle                  | A card named from an open-ended set; a "can't" keyed on the chosen name                                      |                                                                                                                                                                                                              |
| Costs                | Cavern of Souls                 | Mana that carries a restriction and a rider to the spell it pays for                                         |                                                                                                                                                                                                              |
| Identity             | Stifle                          | Abilities on the stack as targets                                                                            |                                                                                                                                                                                                              |
| Identity             | Animate Dead                    | An Aura on a card in a graveyard; a mandatory loop                                                           | Worldgorger Dragon                                                                                                                                                                                           |
| Identity             | Gemrazer                        | Mutate: one permanent made of several cards                                                                  |                                                                                                                                                                                                              |
| Identity             | Teferi's Protection             | Phasing; a life total that can't change; protection for a player                                             |                                                                                                                                                                                                              |
| Decisions            | Show and Tell                   | A pick hidden from the other player until both have made one                                                 | Griselbrand                                                                                                                                                                                                  |
| Decisions            | Mindslaver                      | The player who answers a decision is not the player it belongs to                                            |                                                                                                                                                                                                              |
| Turn and game        | Time Stop                       | Ending the turn                                                                                              | Sundial of the Infinite                                                                                                                                                                                      |
| Turn and game        | Paradox Haze                    | An additional step; an Aura on a player                                                                      | Stasis                                                                                                                                                                                                       |
| Turn and game        | Relentless Assault              | An additional combat and main phase                                                                          |                                                                                                                                                                                                              |
| Turn and game        | Time Vault                      | Skipping a turn                                                                                              | Final Fortune                                                                                                                                                                                                |
| Turn and game        | Karn Liberated                  | Restarting the game                                                                                          |                                                                                                                                                                                                              |
| Turn and game        | Shahrazad                       | A subgame                                                                                                    |                                                                                                                                                                                                              |
| Casting              | Bloodbraid Elf                  | Cascade: casting inside a resolution                                                                         |                                                                                                                                                                                                              |
| Casting              | Panglacial Wurm                 | Casting during a library search                                                                              | Sylvan Scrying                                                                                                                                                                                               |
| Casting              | Knowledge Pool                  | A cast from exile replacing a cast from hand                                                                 | Possibility Storm                                                                                                                                                                                            |
| Combat               | Benalish Hero                   | Banding: who assigns combat damage                                                                           | Benalish Infantry, Palace Guard, Fencing Ace                                                                                                                                                                 |
| Combat               | Master of the Hunt              | "Bands with other"                                                                                           |                                                                                                                                                                                                              |
| Card shapes          | Fire // Ice                     | A split card                                                                                                 |                                                                                                                                                                                                              |
| Card shapes          | Wear // Tear                    | Fuse                                                                                                         |                                                                                                                                                                                                              |
| Card shapes          | Bonecrusher Giant               | An Adventure                                                                                                 |                                                                                                                                                                                                              |
| Card shapes          | Adventurous Eater               | A prepared permanent                                                                                         |                                                                                                                                                                                                              |
| Card shapes          | Valakut Awakening               | A modal double-faced card                                                                                    |                                                                                                                                                                                                              |
| Card shapes          | Delver of Secrets               | Transforming in place                                                                                        |                                                                                                                                                                                                              |
| Card shapes          | Erayo, Soratami Ascendant       | Flipping                                                                                                     |                                                                                                                                                                                                              |
| Card shapes          | Gisela, the Broken Blade        | Meld                                                                                                         | Bruna, the Fading Light; Brisela                                                                                                                                                                             |
| Card shapes          | The Eldest Reborn               | A Saga                                                                                                       |                                                                                                                                                                                                              |
| Card shapes          | Wizard Class                    | A Class                                                                                                      |                                                                                                                                                                                                              |
| Card shapes          | Case of the Crimson Pulse       | A Case                                                                                                       |                                                                                                                                                                                                              |
| Card shapes          | Student of Warfare              | Level up                                                                                                     |                                                                                                                                                                                                              |
| Card shapes          | Arcane Proxy                    | Prototype                                                                                                    |                                                                                                                                                                                                              |
| Face down            | Exalted Angel                   | Morph: a face-down spell                                                                                     | Gathan Raiders                                                                                                                                                                                               |
| Face down            | Illusionary Mask                | Casting any creature face down; mana spent on X                                                              |                                                                                                                                                                                                              |
| Outside the game     | Burning Wish                    | A wish from the sideboard                                                                                    |                                                                                                                                                                                                              |
| Outside the game     | Lurrus of the Dream-Den         | A companion                                                                                                  |                                                                                                                                                                                                              |
| Performance          | Scute Swarm                     | Many tokens and grouped attacker picks                                                                       | Monastery Mentor; Monastery Swiftspear; Young Pyromancer; Soul Warden; Blood Artist; Twisted Image; Diminish                                                                                                 |
| Performance          | Monastery Mentor                | Many triggers and temporary effects                                                                          | Scute Swarm; Monastery Swiftspear; Young Pyromancer; Soul Warden                                                                                                                                             |
| Mana                 | Krark-Clan Ironworks            | Sacrifice outlets as payment picks                                                                           | Mystic Gate; Cabal Coffers; Phyrexian Altar; Springleaf Drum; Myr Retriever; Urborg, Tomb of Yawgmoth; Shrapnel Blast; Mana Crypt; Gold Myr; Trinisphere                                                     |
| Mana                 | Azorius Signet                  | Mana abilities with mana prices and multiple products                                                        | Mystic Gate; Krark-Clan Ironworks; Springleaf Drum                                                                                                                                                           |
| Mana                 | High Tide                       | Effects that change mana production                                                                          | Mana Flare; Wild Growth; Mana Reflection; Reflecting Pool; Tundra; Magical Hack; Blood Moon; Time Spiral                                                                                                     |
| Mana                 | Chord of Calling                | Convoke alongside mana payment                                                                               | Stoke the Flames; Venerated Loxodon; Reverse Engineer; Thalia, Guardian of Thraben; Trinisphere; Helm of Awakening; Mana Tithe; Gold Myr                                                                     |
| Abilities            | Gemhide Sliver                  | Granted mana and triggered abilities                                                                         | Muscle Sliver; Necrotic Sliver; Harmonic Sliver; Hibernation Sliver; Acidic Sliver; Cryptolith Rite; Chromatic Lantern; Humility; Oko, Thief of Crowns; Blood Moon; Pithing Needle; Stifle; Phantasmal Image |
| Abilities            | Agatha's Soul Cauldron          | Activated abilities lent from other zones                                                                    | Necrotic Ooze; Mother of Runes; Griselbrand; Gold Myr; Student of Warfare; Drudge Skeletons; Rest in Peace; Humility; Pithing Needle                                                                         |
| Combat               | Lure                            | Maximum requirements under restrictions and costs                                                            | Propaganda; Taunting Elf; Emergent Growth; Silent Arbiter; Mogg Flunkies; Bloodrock Cyclops; Alley Strangler; Palace Guard; Jace, the Mind Sculptor; Gold Myr; Vigilance                                     |
| Replacement          | Doubling Season                 | Token and counter replacement proposals                                                                      | Parallel Lives; Hardened Scales; Kalonian Hydra; Jace, the Mind Sculptor; The Eldest Reborn; Dark Depths; Vampire Hexmage                                                                                    |
| Costs                | Fury                            | Evoke with a card from the hand as its cost; damage divided among any number of targets by an enter trigger  | Grief; Solitude; Daze; Troll of Khazad-dûm; Subtlety; Force of Will; Lonely Sandbar                                                                                                                          |
| Decisions            | Thoughtseize                    | A hand revealed to the chooser; discards of a chosen card, up to a number and at random                      | Mind Twist; Elite Spellbinder; Megrim                                                                                                                                                                        |
| Mana                 | Chrome Mox                      | Mana of the colors of an imprinted card; a color chosen from a wheel                                         | Dark Ritual; Manamorphose; Chromatic Star; Mana Drain; Lion's Eye Diamond                                                                                                                                    |
| Other zones and text | Reanimate                       | Both graveyards in one pick; escape and counted picks from a graveyard                                       | Deathrite Shaman; Entomb; Psychic Frog; Uro, Titan of Nature's Wrath; Animate Dead; Abhorrent Oculus                                                                                                         |
| Other zones and text | Ponder                          | A shuffle that is optional; searches that end in a graveyard or on top of a library                          | Vampiric Tutor; Mishra's Bauble; Polluted Delta; Demonic Tutor; Sylvan Scrying                                                                                                                               |
| Other zones and text | Undercity Sewers                | Surveil; an ability word that counts a state                                                                 | Hedge Maze; Dragon's Rage Channeler; Tarmogoyf                                                                                                                                                               |
| Decisions            | Atraxa, Grand Unifier           | A reveal with one card taken for each type; deathtouch                                                       | Malevolent Rumble; Stock Up                                                                                                                                                                                  |
| Identity             | The One Ring                    | Counters and protection on a player; keyword counters                                                        | Guide of Souls; Teferi's Protection                                                                                                                                                                          |
| Replacement          | Orcish Bowmasters               | A draw trigger that excepts the first draw; amass; a draw count replaced as a whole                          | Notion Thief; Quantum Riddler                                                                                                                                                                                |
| Card shapes          | Fable of the Mirror-Breaker     | A Saga and its chapters; a Class's levels; a permanent that returns transformed                              | Stormchaser's Talent; Overlord of the Balemurk; The Eldest Reborn; Wizard Class; Jace, Vryn's Prodigy                                                                                                        |
| Casting              | Ragavan, Nimble Pilferer        | Dash; warp; a card castable from exile on later turns                                                        | Quantum Riddler; Brazen Borrower; Sowing Mycospawn; Bonecrusher Giant                                                                                                                                        |
| Combat               | Lightning Greaves               | Shroud; Equipment moved at no cost; blocking restrictions                                                    | Skullclamp; Smuggler's Copter; Leonin Scimitar; Troll of Khazad-dûm; Brazen Borrower                                                                                                                         |
| Card shapes          | Mystic Confluence               | A modal spell: modes chosen and repeated, targets for each mode in turn                                      | Sheoldred's Edict                                                                                                                                                                                            |
| Decisions            | Doomsday                        | A library rebuilt by hand from chosen cards; a loop the player stops; winning or losing by an effect         | Thassa's Oracle; Ad Nauseam; Pact of Negation; Brainstorm; Lion's Eye Diamond                                                                                                                                |
| Decisions            | Leyline of the Void             | Actions from an opening hand, taken before the first turn                                                    | Gemstone Caverns; Devourer of Destiny; Rest in Peace; Chrome Mox; Reanimate                                                                                                                                  |
| Mana                 | Eldrazi Temple                  | Restricted mana in any amount, for abilities and by colorlessness                                            | Ugin's Labyrinth; Ugin, Eye of the Storms; Glaring Fleshraker; Kozilek's Command; Cavern of Souls; Sowing Mycospawn; The One Ring                                                                            |
| Mana                 | Ancient Tomb                    | A mana ability that deals damage; mana from a card in hand; a land that is sacrificed when another is played | City of Traitors; Chalice of the Void; Simian Spirit Guide; Trinisphere; Blood Moon; Chrome Mox; Fury                                                                                                        |
| Identity             | Palace Jailer                   | The monarch and the initiative as a player's designation; a dungeon                                          | Caves of Chaos Adventurer; Flickerwisp; Ragavan, Nimble Pilferer; Mother of Runes                                                                                                                            |
| Mana                 | Urza's Saga                     | A land that is a Saga; every artifact a mana source; a cost that falls with a count                          | Mox Opal; Urza, Lord High Artificer; Thought Monitor; Blood Moon; Springleaf Drum; Krark-Clan Ironworks; Pithing Needle                                                                                      |
| Casting              | Murktide Regent                 | Ninjutsu; a planeswalker that is a creature on its controller's turn; costs paid from a graveyard            | Kaito, Bane of Nightmares; Tamiyo, Inquisitive Student; Nethergoyf; Brainstorm; Orcish Bowmasters; Tarmogoyf; Jace, Vryn's Prodigy                                                                           |
| Casting              | Sneak Attack                    | Permanents that skip their cost; spells cast free by a rule                                                  | Emrakul, the Aeons Torn; Omniscience; Stoneforge Mystic; Batterskull; Show and Tell; Griselbrand; Skullclamp; Time Warp                                                                                      |
| Layers               | Dryad Arbor                     | A permanent that is a land and a creature, always or for a turn                                              | Green Sun's Zenith; Mutavault; Blood Moon; Chord of Calling; Lord of Atlantis                                                                                                                                |
| Replacement          | Narset, Parter of Veils         | Which cards were drawn this turn; a player who cannot draw more than one card; miracle                       | Terminus; Sylvan Library; Brainstorm; Notion Thief; Hullbreacher; Ponder                                                                                                                                     |
| Costs                | The Tabernacle at Pendrell Vale | A trigger granted to every creature; cumulative upkeep; extra land plays; a land that enters only for a cost | Mox Diamond; Exploration; Crop Rotation; Wasteland; Glacial Chasm; Life from the Loam; Dark Depths; Thespian's Stage; Strip Mine                                                                             |
| Costs                | Dismember                       | Mana or life for one symbol; the colors of mana a spell was paid with; an exile cost of a chosen card        | Surgical Extraction; Prismatic Ending; Thalia, Guardian of Thraben; Trinisphere; Snapcaster Mage                                                                                                             |
| Other zones and text | Balustrade Spy                  | A library moved in one effect; triggers from a graveyard; flashback paid with creatures                      | Narcomoeba; Dread Return; Cabal Therapy; Life from the Loam; Rest in Peace; Bloodghast; Griselbrand                                                                                                          |

### Keystones II (X)

The decisions of the epic that built 100 keystone cards for the most-used
missing mechanics (**X**), as shipped. Eight milestones ran as parallel tracks
after one contract ticket: combat keywords, poison and counters, trigger events,
ward and the stack, casting from other zones, enters-and-dies keywords,
equipment and attack-time abilities, and face-down cards with game-wide
designations. Each ended in an audit.

| ID  | Decision                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | Why                                                                                                                                                                                                           |
| --- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| X1  | One contract ticket assigned every `Capability` bit, keyword bit, event kind, memo variant, casting-kind code, player rule, turn flag and storage place before any mechanism started, and `layout_contract` (`vellum_kernel/src/table/tests/layout_contract.rs`) asserts each number. As built, the capability bits begin at 106 and not 104, because the Ascend and life-gain capabilities landed first, and the event kinds begin at 22. A ticket that needed a resource not listed took the next free number. The test no longer lists capabilities.                     | Parallel tickets that each pick "the next free bit" collide in the same four files, and a renumbered discriminant changes every state hash.                                                                   |
| X2  | Nothing the epic made lives in a new field of `State`, `Player`, `Object`, `Turn`, `TriggerInfo` or `StackEntry`. State goes in existing stores: poison in `PlayerCounters`, "can't gain life" in `PlayerRules::CANT_GAIN_LIFE` (bit 10), day and night and speed in `PlayerMarks`' second byte, pairing, renown, saddling, exert and echo in `Memo::Marks` and `Memo::PairedWith`, foretold and plotted cards in Effects-store permissions. The epic added no counter kind: stun, shield, time, fade, poison, finality, defense and charge were already in the catalog.    | **K4**. A new counter kind renumbers every kind after it, and a field on `State` is copied by every rollout.                                                                                                  |
| X3  | Defender, fear, intimidate, skulk and horsemanship are `Keywords` bits 38 to 42 and flanking is bit 43, but they set the existing `CombatRequirements` capability, as menace does, because their checks run in the attack and block declarations it already gates. Exalted, battle cry, bushido, persist and the rest are abilities, not bits, since they carry a number, a cost or a trigger.                                                                                                                                                                              | A keyword bit is cheap only where a rule asks "does it have this" for every creature. The bit that adds a keyword also lands its rules, rendering and card-store completion, so no keyword exists half built. |
| X4  | Infect and wither are `Keywords` bits 44 and 45, and toxic is an ability. All three set `Capability::DamageKeywords`, so dealing damage reads the source's keywords only in a game that has one. Damage from a source with infect or wither puts -1/-1 counters on a creature, and damage from one with infect gives a player poison counters. A face that places -1/-1 counters (infect, wither, persist) also sets `Capability::CounterAnnihilation`, which was not in the design, for the state-based action that removes +1/+1 and -1/-1 counters in pairs (CR 704.5q). | Dealing damage is the hottest event in the engine. The annihilation action is a separate capability because persist needs it without needing infect.                                                          |
| X5  | Ten or more poison counters is a state-based action (CR 704.5c) over the player's `PlayerCounters` row, behind `Capability::PlayerCounters`. A player given poison by an effect, as toxic and proliferate do, uses the same row.                                                                                                                                                                                                                                                                                                                                            | The format already recorded the threshold (§12.4), and a row of an existing store costs a game without poison nothing.                                                                                        |
| X6  | Thirteen new event kinds, listed in §8.3, are each found through a `Listens` mask. A kind whose event already existed gains a classification arm after the existing listener test. A kind that did not exist is built only behind `t.listens_any().hears(kind)`.                                                                                                                                                                                                                                                                                                            | **R6** and the principle behind it: a game with no listener pays one AND.                                                                                                                                     |
| X7  | Ward is a triggered ability that asks `Purpose::UnlessPays` or `UnlessPaysLife`. Split second sets `Capability::StackStatics`, so priority and activation read the stack only in a game that has it. Changing a target asks `Purpose::Retarget` and is a replacement (`Redirect`).                                                                                                                                                                                                                                                                                          | The three share the stack, so they were one milestone: a cost that is not mana, a rule that works on the stack, and a stack entry that changes.                                                               |
| X8  | `CastingKinds` grew from one byte to two. Byte 0 is unchanged and gains the alternative codes 11 (madness), 12 (blitz) and 13 (foretell). Byte 1 holds the additional kinds, bit 0 bargain and bit 1 gift, and is hashed only when it is nonzero. Disturb, bestow, plot, emerge, buyback, entwine, casualty and aftermath have no kind: their face (`FaceIx::BACK`, `FaceIx::BESTOWED`) or a permission says how they were cast.                                                                                                                                            | The new alternative costs and additional costs did not fit one byte, and an unchanged hash keeps every frozen save playing (**H2** of the contract).                                                          |
| X9  | Casting from other zones is data in the Effects store, not state on the card. Foretell and plot are cast permissions on the exiled card with an `unavailable_on_turn`, suspend is a card in exile with a time counter (CR 702.62b), and rebound, aftermath and splice read `Memo::CastFrom` and `Memo::Spliced`. Suspend, foretell and plot are abilities that work in the hand (`works_away`), the path cycling already takes.                                                                                                                                             | The Effects store already knows which entries are live, so nothing new needs cleaning up when a card leaves exile.                                                                                            |
| X10 | A face-down card has one of two faces: `FaceIx::DOWN` (a 2/2) or `FaceIx::DOWN_WARD` (a 2/2 with ward {2}, for disguise and cloak), and `Memo::Morphed` or `Memo::Manifested` says how it got there. Day and night and speed are bits of `PlayerMarks`, and the Ring's level is which of four emblem definitions (`THE_RING`) sits in the player's emblem queue. A battle is an object with defense counters and `Memo::Protector`, attacked through `AttackTarget::Battle`.                                                                                                | Each reuses a shape the engine already stored, so the hashes of games without them do not change.                                                                                                             |
| X11 | A decision a rollout would answer badly has its own `Purpose` and a rollout case that uses only what the deciding seat can see: pairing, fabricate, gift, learn, exert, saddle, station, proliferate, splice, madness, the Ring-bearer and a battle's protector. A list or quantity that outgrows `Small` returns `fixed::Full` and the game continues in `Large`.                                                                                                                                                                                                          | "Yes" and option 0 loop or play absurdly for an optional sacrifice, a ward payment, exert or a pile.                                                                                                          |
| X12 | The keywords that matter only in Commander (partner, partner with, choose a background, Doctor's companion) are rendered and only change how a Commander deck is built (CR 702.124).                                                                                                                                                                                                                                                                                                                                                                                        | They change how a deck is built, not how a game is played.                                                                                                                                                    |
| X13 | Each count-gate rise under 1% after three attempts landed as reason 5 of `count-gate.toml`, with the mechanism, the old and new bar and all three attempts in the commit body. The epic never raised `tolerance_percent`. The corpus tests (`decisions_never_change`, `corpus_never_changes`) were repinned only where a prompt or a rule the champion's pinned games reach had changed, such as the ward payment prompt.                                                                                                                                                   | A mechanic that a game does not use costs it nothing, and a bar raised past 1% needs the owner (**K1**).                                                                                                      |
| X14 | Every mechanism ticket made both oracle harnesses and the scenario generator able to play it and landed one rules-library scenario that passes in Vellum, XMage and Forge. Where an oracle cannot express a mechanism the divergence is in `data/oracle-divergences.json` or the exporter gap in `data/oracle-exporter-gaps.json`.                                                                                                                                                                                                                                          | Rulings for these cards are a bounded list, and an oracle that cannot play a mechanism would otherwise hide a bug in it.                                                                                      |

### The second keystone cards

Each card is in a family file under `engine/crates/vellum_card_names/families/`
and has its rulings in `data/rulings-ledger.json`. The first column names the
milestone.

| Milestone                  | Keystone                                  | What it proves                                                                                  |
| -------------------------- | ----------------------------------------- | ----------------------------------------------------------------------------------------------- |
| Combat keywords            | Sylvan Caryatid                           | Defender                                                                                        |
| Combat keywords            | Dread                                     | Fear; "whenever a creature deals damage to you"                                                 |
| Combat keywords            | Vela the Night-Clad                       | Intimidate, granted to others                                                                   |
| Combat keywords            | Fogwalker                                 | Skulk                                                                                           |
| Combat keywords            | Zhao Zilong, Tiger General                | Horsemanship                                                                                    |
| Combat keywords            | Zhalfirin Knight                          | Flanking                                                                                        |
| Combat keywords            | Samurai of the Pale Curtain               | Bushido                                                                                         |
| Combat keywords            | Abomination                               | "Blocks or becomes blocked by"                                                                  |
| Combat keywords            | Noble Hierarch                            | Exalted ("attacks alone")                                                                       |
| Combat keywords            | Hero of Bladehold                         | Battle cry                                                                                      |
| Combat keywords            | Kraul Harpooner                           | Fight as a keyword action; undergrowth                                                          |
| Poison and counters        | Blightsteel Colossus                      | Infect; poison counters and the ten-poison state-based action                                   |
| Poison and counters        | Venerated Rotpriest                       | Toxic; poison counters given as an effect                                                       |
| Poison and counters        | Yawgmoth, Thran Physician                 | Proliferate over permanents and players; protection from a creature type                        |
| Poison and counters        | Stigma Lasher                             | Wither; "can't gain life for the rest of the game"                                              |
| Poison and counters        | Seasoned Cryomancer                       | Stun counters                                                                                   |
| Poison and counters        | Wingshield Agent                          | Shield counters                                                                                 |
| Trigger events             | Screaming Nemesis                         | "Is dealt damage"; "can't gain life for the rest of the game"                                   |
| Trigger events             | Magda, Brazen Outlaw                      | "Becomes tapped"                                                                                |
| Trigger events             | Pain Seer                                 | "Becomes untapped" (inspired)                                                                   |
| Trigger events             | Heliod, Sun-Crowned                       | "Whenever you gain life"; not a creature while devotion is below N                              |
| Trigger events             | Baloth Prime                              | "Whenever you sacrifice"; enters with stun counters                                             |
| Trigger events             | Shark Typhoon                             | "When you cycle"; X in a cycling cost                                                           |
| Trigger events             | Emperor of Bones                          | "One or more counters are put on"; adapt                                                        |
| Trigger events             | Magda, the Hoardmaster                    | Commit a crime                                                                                  |
| Trigger events             | Witherbloom Apprentice                    | "Cast or copy" (magecraft)                                                                      |
| Ward and the stack         | Kappa Cannoneer                           | Ward {N}                                                                                        |
| Ward and the stack         | Hexing Squelcher                          | Ward with a cost other than mana; ward granted to others                                        |
| Ward and the stack         | Krosan Grip                               | Split second                                                                                    |
| Ward and the stack         | Misdirection                              | Changing the target of a spell or ability                                                       |
| Other zones and costs      | Living End                                | Suspend, time counters, cards with no mana cost                                                 |
| Other zones and costs      | Fiery Temper                              | Madness                                                                                         |
| Other zones and costs      | Slickshot Show-Off                        | Plot                                                                                            |
| Other zones and costs      | Kaya's Onslaught                          | Foretell                                                                                        |
| Other zones and costs      | Scrapwork Mutt                            | Unearth                                                                                         |
| Other zones and costs      | Ephemerate                                | Rebound                                                                                         |
| Other zones and costs      | Six                                       | Retrace, granted to permanent cards in a graveyard                                              |
| Other zones and costs      | Timeless Witness                          | Eternalize (embalm is the same mechanism)                                                       |
| Other zones and costs      | Through the Breach                        | Splice onto Arcane                                                                              |
| Other zones and costs      | Three Steps Ahead                         | Spree                                                                                           |
| Other zones and costs      | Beseech the Mirror                        | Bargain                                                                                         |
| Other zones and costs      | Crabomination                             | Emerge                                                                                          |
| Other zones and costs      | Capsize                                   | Buyback                                                                                         |
| Other zones and costs      | Karmic Guide                              | Echo                                                                                            |
| Other zones and costs      | Tooth and Nail                            | Entwine                                                                                         |
| Other zones and costs      | Cut // Ribbons                            | Aftermath                                                                                       |
| Other zones and costs      | Lunarch Veteran // Luminous Phantom       | Disturb                                                                                         |
| Other zones and costs      | Everflowing Chalice                       | Multikicker                                                                                     |
| Other zones and costs      | A Little Chat                             | Casualty                                                                                        |
| Other zones and costs      | Tenacious Underdog                        | Blitz                                                                                           |
| Other zones and costs      | Springheart Nantuko                       | Bestow                                                                                          |
| Enters, dies and counters  | Parallax Wave                             | Fading                                                                                          |
| Enters, dies and counters  | Keldon Marauders                          | Vanishing                                                                                       |
| Enters, dies and counters  | Pentad Prism                              | Sunburst                                                                                        |
| Enters, dies and counters  | Shelldock Isle                            | Hideaway                                                                                        |
| Enters, dies and counters  | Arcbound Ravager                          | Modular                                                                                         |
| Enters, dies and counters  | Woodfall Primus                           | Persist                                                                                         |
| Enters, dies and counters  | Geralf's Messenger                        | Undying                                                                                         |
| Enters, dies and counters  | Marionette Apprentice                     | Fabricate                                                                                       |
| Enters, dies and counters  | Sunfall                                   | Incubate                                                                                        |
| Enters, dies and counters  | Ledger Shredder                           | Connive                                                                                         |
| Enters, dies and counters  | Scrapshooter                              | Gift                                                                                            |
| Enters, dies and counters  | Monstrous Rage                            | Role tokens                                                                                     |
| Enters, dies and counters  | Generous Ent                              | Landcycling, each basic type and basic landcycling                                              |
| Enters, dies and counters  | Gut, True Soul Zealot                     | Keywords that matter only in Commander, inert in two-player play                                |
| Enters, dies and counters  | Augur of Autumn                           | Coven; looking at the top card any time; playing lands and casting creature spells from the top |
| Enters, dies and counters  | Kabira Outrider                           | Party                                                                                           |
| Enters, dies and counters  | Mycoloth                                  | Devour                                                                                          |
| Enters, dies and counters  | Sidisi, Undead Vizier                     | Exploit                                                                                         |
| Enters, dies and counters  | Stormblood Berserker                      | Bloodthirst                                                                                     |
| Enters, dies and counters  | Legion Warboss                            | Mentor                                                                                          |
| Enters, dies and counters  | Topan Freeblade                           | Renown                                                                                          |
| Enters, dies and counters  | Venerable Kumo                            | Soulshift                                                                                       |
| Enters, dies and counters  | Trove Tracker                             | Encore                                                                                          |
| Enters, dies and counters  | Experiment One                            | Evolve                                                                                          |
| Enters, dies and counters  | Wolfir Silverheart                        | Soulbond                                                                                        |
| Enters, dies and counters  | Vitu-Ghazi Guildmage                      | Populate                                                                                        |
| Enters, dies and counters  | Sandsteppe Scavenger                      | Bolster                                                                                         |
| Enters, dies and counters  | Whirlpool Whelm                           | Clash                                                                                           |
| Enters, dies and counters  | Sparring Regimen                          | Learn                                                                                           |
| Equipment and attacks      | Nettlecyst                                | Living weapon (job select is the same mechanism)                                                |
| Equipment and attacks      | Lion Sash                                 | Reconfigure                                                                                     |
| Equipment and attacks      | Caustic Bronco                            | Saddle                                                                                          |
| Equipment and attacks      | Warmaker Gunship                          | Station; Spacecraft                                                                             |
| Equipment and attacks      | Glorybringer                              | Exert                                                                                           |
| Equipment and attacks      | Broadside Bombardiers                     | Boast                                                                                           |
| Equipment and attacks      | Guardian Scalelord                        | Backup                                                                                          |
| Equipment and attacks      | Loot, the Pathfinder                      | Exhaust                                                                                         |
| Equipment and attacks      | Volcanic Villain                          | Power-up                                                                                        |
| Equipment and attacks      | Zuko, Exiled Prince                       | Firebending                                                                                     |
| Equipment and attacks      | Wild Unraveling                           | Blight                                                                                          |
| Face-down and designations | Whisperwood Elemental                     | Manifest                                                                                        |
| Face-down and designations | Stratus Dancer                            | Megamorph                                                                                       |
| Face-down and designations | Unyielding Gatekeeper                     | Disguise; cloak is the same mechanism                                                           |
| Face-down and designations | Brutal Cathar // Moonrage Brute           | Day and night; daybound and nightbound                                                          |
| Face-down and designations | Boromir, Warden of the Tower              | The Ring tempts you; the Ring-bearer                                                            |
| Face-down and designations | Arcane Investigator                       | Rolling dice with result tables                                                                 |
| Face-down and designations | Invasion of Zendikar // Awakened Skyclave | The Battle card type: defense counters, protector, attacking battles, defeated battles          |
| Face-down and designations | Walking Sarcophagus                       | Start your engines: speed and max speed                                                         |
| Face-down and designations | Tithing Blade // Consuming Sepulcher      | Craft                                                                                           |

### Phase bridge keystones (B)

The decisions of the epic that prepared the vocabulary for drafting cards at
scale from another project's card parse (**B**), as shipped. The parse's node
kinds measured demand only. Each vocabulary entry below was designed from the
Comprehensive Rules and Oracle wording, and most cover several node kinds. The
epic ran as eight milestones: the foundation (the `phase_draft` package, the
coverage report and the kernel layout contract), exact fits, terms, statics and
durations, triggers, effects and costs, keywords, and readers for vocabulary
that already existed. Each milestone ended in an audit.

| ID  | Decision                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | Why                                                                                                                                                                                                                                              |
| --- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| B1  | One ticket declared every shared kernel resource before any mechanism started, and `layout_contract` (`vellum_kernel/src/table/tests/layout_contract.rs`) asserts each number: capability bits 124 to 126, event kinds 36 to 38, memo variants 43 and 44, casting-kind indexes 19 to 23, player-rule bits 12 to 15, `Keywords::DECAYED` (bit 46), the rule kinds and the `Duration` encoding (the test now asserts only its size: the hash writes the discriminant the compiler assigns). New variants are appended, and a value of a new kind is hashed only when it is nonzero, so no existing state hashes differently and no frozen save or pinned corpus changed. | Parallel tickets that each take "the next free number" collide, as **X1** found, and a renumbered discriminant changes every hash.                                                                                                               |
| B2  | `Capabilities` widened from `[u64; 2]` to `[u64; 3]` (192 bits, 130 named). The new bits are `ReadsChosen`, `CastConditions` and `SneakWindow`, then `Devotion`, `XTargets` (a spell whose target is compared with X) and `ForbidKeywords`; `EndsOnLostControl` became `BoundDurations` and also gates source-bound and end-of-combat expiry.                                                                                                                                                                                                                                                                                                                          | The set is one field of `GameTable`, not of `State`, a store, a save or a hash, so widening it costs one more word ORed per face when a game is built and nothing on the hot path. Without it one bit would have been left for every later epic. |
| B3  | The kernel `Duration` stays one byte. The variants that name a player are the fieldless `SeatBound`, which packs a kind (`NextTurn`, `NextEndStep`, `YouControlSource`, `YouControlSourceTapped`) and a seat into one byte, so `Duration::Seated(SeatBound)` sits in the same niche as the five data-less variants. `Duration` hashes by hand, byte for byte as the derived hash did for old values. The data-less durations `EndOfCombat`, `WhileSourceHere` and `WhileSourceTapped` were appended.                                                                                                                                                                   | A second variant holding a `Seat` would make `Duration` two bytes and `ContinuousEffect<Small>` 32 bytes instead of 24, growing `Effects` and `State`.                                                                                           |
| B4  | Turn tallies have table-assigned places. `Count` gained `LifeGained`, `CreaturesDied`, `Descended`, `Crimes` and `ManaSpentOnSpells`, and `vellum_card`'s `Tally` names what a card reads. A place exists only in a game with a card that reads that tally, and `Trackers<Small>` stays 112 bytes; past 255 or past five places the write returns `Full` and the game continues in `Large`. The narrow entries (`Amount::SpellsCast`, `CardsDrawn`, `GainedLifeThisTurn`, `AttackedThisTurn` and the rest) are `const fn` constructors of one tally amount or condition.                                                                                               | The five per-player counts filled the tracker, and eight narrow entries said one thing eight ways.                                                                                                                                               |
| B5  | Three event kinds (`Acted`, `TappedForMana`, `DiscardBatch`) were added with no `Event` variant, and each is raised only behind `t.listens_any().hears(kind)`. They are listed in §8.3.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | A game with no listener pays one AND; building an event for a rare act would cost every game.                                                                                                                                                    |
| B6  | Keyed casting costs (spectacle, surge, web-slinging, sneak, collect evidence) are in `CastingKinds`' second byte, not alternative codes of the first: evidence is bit 6, and bits 2 to 5 are one code: 1 spectacle, 2 surge, 3 freerunning, 4 web-slinging, 8 sneak. The one-alternative rule (CR 118.9a) is enforced by casting (`CastingOption::is_alternative`), not by the encoding. `Kinds::paid` maps every second-byte kind to the existing memo bit, so no memo index moved.                                                                                                                                                                                   | Alternative code 14 went to mayhem and byte 1 bit 7 to an additional cost no keyword names, and the encoding stays about what was paid, not about what may be combined.                                                                          |
| B7  | Harmonize generalizes emerge (`CastingOption::Reduced { keyword, .. }`), cleave generalizes overload (`CastingOption::Rewritten { keyword, .. }`), and amplify generalizes devour (`Rewrite::ForEach { action, .. }`). `Memo::ReducedWith` keeps emerge's number (41).                                                                                                                                                                                                                                                                                                                                                                                                 | Each keyword is one rule with a different table row. A second entry beside the first would have doubled every match.                                                                                                                             |
| B8  | State that a card creates went into existing places: `Memo::Holds` (the effect a source permanent holds, which ends when it leaves, untaps or changes control) and `Memo::TributePaid`, `PlayerRules` bits for a revealed library top, can't lose, can't win and player shroud, and `Memo::AbilityUsedThisTurn` for "for the first time each turn" and "do this only once each turn". `State<Small>` is still 20,648 bytes, and `Pending<Small>`, `Event<Small>`, `ContinuousEffect<Small>`, `TriggerInfo<Small>` and `StackEntry<Small>` kept their sizes.                                                                                                            | **K4**. A field on `State` is copied by every rollout.                                                                                                                                                                                           |
| B9  | A decision a rollout would answer badly has its own `Purpose` and rollout case (any counter kind, choose a player, basic land type or card type, keep tapped, assign as unblocked, tap cost, entry counter, graft, amplify, tribute, enlist, squad), and a choice a game never asks costs it nothing.                                                                                                                                                                                                                                                                                                                                                                  | Same reason as **X11**.                                                                                                                                                                                                                          |
| B10 | Each reader of another project's parse is a module of `tools/src/vellum_tools/phase_draft/bridge/`, named for the milestone and concept, which registers its keys in the registries of `phase_draft/registry.py` when imported; `bridge/__init__.py` discovers the modules, so no ticket edits another's. Registering a key twice raises `RegistryError`. `phase_draft/` is a package of one module for each family (`amounts`, `costs`, `effects`, `keywords`, `statics`, `targets`, `triggers`), not the single file it was.                                                                                                                                         | Parallel readers would otherwise all edit the same dispatch tables, and a duplicate key would silently pick one.                                                                                                                                 |
| B11 | `just card phase-coverage` reports, for every card in the store, how far the translator gets, by node kind and by tier, and `--compare` diffs two reports. The epic's own gain was measured by running it at the epic's first commit and at its tip, with the same translator pin, and attributing each blocker that shrank to the milestone whose registry holds its key.                                                                                                                                                                                                                                                                                             | Counting cards that translate says nothing about which reader earned them.                                                                                                                                                                       |
| B12 | Each count-gate rise under 1% after three attempts landed as reason 5 of `count-gate.toml`; none was 1% or more, and `tolerance_percent` was not raised. The pinned corpora were not changed.                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | Same as **X13**.                                                                                                                                                                                                                                 |
| B13 | Every keystone card passes `just card check` in Vellum, XMage and Forge, or has its oracle defect in `data/oracle-divergences.json` or `data/oracle-exporter-gaps.json`, is listed in its family file, and has its rulings in the ledger. Each mechanism landed one rules-library scenario.                                                                                                                                                                                                                                                                                                                                                                            | Same as **X14**.                                                                                                                                                                                                                                 |
| B14 | A presentation that no Arena recording shows (mode ranges, counter kinds, chosen values, keyword casts, entry choices, combat triggers) is built from existing prompt shapes and animation verbs, and listed under "Not seen in Arena" in UI Conventions. No numbered exception was added.                                                                                                                                                                                                                                                                                                                                                                             | The UI rules require it, and a new look would need a recording to match.                                                                                                                                                                         |

#### The generalized entries

Each row replaced a narrow entry, and the same change migrated every card and
crate file that used it. A `const fn` with the old name remains only where it
kept card files unchanged.

| Entry                                                               | Replaced                                       | What it says                                                                |
| ------------------------------------------------------------------- | ---------------------------------------------- | --------------------------------------------------------------------------- |
| `Filter::Stat { stat, cmp, of }`                                    | ten mana value, power and toughness filters    | Mana value, power or toughness compared with a number, X or another amount. |
| `Modification::ModifyPtBy` with signs (`plus_pt_by`, `minus_pt_by`) | an unsigned power and toughness change         | "Gets -X/-X", and amounts that read life.                                   |
| `DamageTrigger::Source { dealing, to }`                             | `DealsDamage` without a recipient              | "Deals combat damage to a creature".                                        |
| `Modal.choose: ModeCount`                                           | a bare number                                  | "Choose one or both" and "one or more".                                     |
| `Filter::WithCounter(Option<CounterKind>)`, any-kind remove cost    | a counter of one kind                          | "With a counter on it", and removing a counter of any kind.                 |
| `Taken::Choose`                                                     | `Taken::Put`, `Taken::MayReveal`               | Where a card looked at or found goes.                                       |
| `Kicker` parts and `Equip` qualities                                | a mana-only kicker and plain equip             | A kicker with a non-mana cost, "Equip [quality]".                           |
| `Amount::Greatest` and `Amount::Distinct`                           | `CardTypesAmong`, `DifferentPowers`            | The greatest value or the number of distinct values among objects.          |
| `Filter::Chosen` and `Modification::Chosen { kind, set }`           | `HasChosenName`, `AddChosenColor`              | "The chosen" color, type, player or name; "the color of your choice".       |
| `Governed::BlockedBy { attackers, by }`                             | `BlockedByAtLeast`, `NotBlockedByGreaterPower` | A restriction on who may block, and how many.                               |
| `Modification::DefinePt`                                            | `SetPower`, `SetPt`                            | Characteristic-defining power, toughness or both.                           |
| `MayPay` with any `Cost`                                            | `MayPayCounters`                               | "[Player] may pay [cost]. If they do".                                      |
| `Arrival` for created tokens and copies                             | `CreateTappedTokens`, `CreateAttackingTokens`  | Tapped, attacking or with counters.                                         |
| `Amount::Divided { spec, total }`                                   | `Recipients::Divided`                          | Dividing damage or counters among targets.                                  |
| `CastingOption::Reduced`, `Rewritten`, `Rewrite::ForEach`           | `Emerge`, `Overload`, `Devour`                 | See B7.                                                                     |

### The Phase bridge keystone cards

Each card is in a family file under `engine/crates/vellum_card_names/families/`
and has its rulings in `data/rulings-ledger.json`. The milestone's partner
cards, which are written with each mechanism and guard its migration, are in the
same files.

| Milestone             | Keystones                                                | What they prove                                             |
| --------------------- | -------------------------------------------------------- | ----------------------------------------------------------- |
| Exact fits            | Consume Strength                                         | "Another target" among a spell's targets                    |
| Exact fits            | Underworld Dreams                                        | "That player" for a step, draw or attack trigger            |
| Exact fits            | Death's Shadow                                           | Signed power and toughness from the controller's life       |
| Exact fits            | Repeal, Disdainful Stroke, Angry Rabble                  | A number filter on mana value or power, with X              |
| Exact fits            | Voracious Cobra                                          | Damage trigger with a recipient                             |
| Exact fits            | Farewell                                                 | "Choose one or more"                                        |
| Exact fits            | Heartless Act                                            | Removing a counter of any kind, "up to"                     |
| Exact fits            | Collected Company, Cultivate                             | Where looked-at cards go, and a split find                  |
| Exact fits            | Primal Growth, Dúnedain Blade                            | A kicker with a non-mana cost, "Equip [quality]"            |
| Terms                 | Eiganjo, Seat of the Empire; Akroan Skyguard             | "Blocking creature"; heroic                                 |
| Terms                 | Glimmer Lens                                             | Attack triggers that count attackers                        |
| Terms                 | Ambitious Assault, Tribal Flames                         | Modified and equipped filters; distinct basic land types    |
| Terms                 | Silversmote Ghoul, Afflicted Deserter, Resplendent Angel | Turn tallies of life gained, creatures died and others      |
| Terms                 | Metallic Mimic, Coldsteel Heart, Nyxathid                | A chosen type, a chosen color and mana, a chosen player     |
| Statics and durations | Juggernaut, Drowsing Tyrannodon                          | Blocking restrictions by filter; attacking despite defender |
| Statics and durations | Daxos, Blessed by the Sun                                | Characteristic-defining toughness                           |
| Statics and durations | Shadowspear                                              | Losing keywords and "can't have or gain"                    |
| Statics and durations | Oracle of Mul Daya                                       | Playing with the top card of the library revealed           |
| Statics and durations | Torbran, Thane of Red Fell; Doran, the Siege Tower       | Damage plus N; combat damage by toughness                   |
| Statics and durations | Icefall Regent, Kill Switch, Amber Prison                | Source-bound durations and keeping a permanent tapped       |
| Triggers              | Heartfire Hero, Ancient Cornucopia, Inti                 | First time each turn and once each turn; batched discards   |
| Triggers              | Wan Shi Tong, Bark-Knuckle Boxer, Veteran Motorist       | Act triggers: search, expend, crew                          |
| Triggers              | Utopia Sprawl, Manabarbs, Sunbond                        | "Is tapped for mana" with chosen and any-color mana         |
| Effects and costs     | Zhentarim Bandit, Mana Vault, Generous Plunderer         | May pay any cost; tokens that arrive tapped or attacking    |
| Effects and costs     | Alaborn Veteran, Hewed Stone Retainers                   | Turn-point conditions on an ability or a spell              |
| Effects and costs     | Abzan Charm, Rolling Thunder                             | Dividing counters and damage                                |
| Effects and costs     | Pili-Pala, Deranged Assistant                            | {Q} and mill as costs                                       |
| Effects and costs     | Forensic Researcher, Aerial Formation                    | Collect evidence; strive                                    |
| Keywords              | Skewer the Critics, Spider-Man, Web-Slinger              | Spectacle; web-slinging                                     |
| Keywords              | Chemister's Insight, Channeled Dragonfire                | Casting from the graveyard for another cost                 |
| Keywords              | Foot Ninjas, Path of Peril                               | Sneak; cleave                                               |
| Keywords              | Jacked Rabbit, Burning-Tree Vandal, Fanatic of Xenagos   | Entry choices: riot, unleash, ravenous, graft, tribute      |
| Keywords              | Ammit Eternal, Gryff Rider                               | Afflict; training                                           |
| Keywords              | Brontotherium, Argivian Cavalier                         | Provoke; decayed and enlist                                 |
| Keywords              | Basilica Screecher, Galadhrim Brigade                    | Extort; squad                                               |
| Keywords              | Burn Trail, Healing Technique                            | Conspire and demonstrate, with a copy controller            |

The last milestone added no cards: it wrote the readers for the vocabulary that
earlier epics had built, and measured the whole epic's gain with the coverage
report.

### Measurements behind Part II

**Where it started.** On 2026-11-15 and 16, at staging `bc14e0f8` and
`950e3c614`: 121 card files with a median of 123 lines, of which a median of 28
was the definition and 74.5% of all card-file lines were scenarios; 415 enum
variants in `vellum_card`; 259 wildcard match arms and 158 integer `as` casts in
the three engine crates, with the cast lints off; 16 of 287 engine source files
between 745 and 800 lines; `State<Small>` at 20,240 bytes; and the 50,000-card
cold check at 127.5 s under load.

**Oracle text is not parsed** (P1). Normalising card names, numbers and mana
symbols and counting sentence templates over the 32,496 cards of the card store:

| Measure                                                | Cards |
| ------------------------------------------------------ | ----: |
| Every sentence also appears on at least one other card |   33% |
| Every sentence appears on at least five cards          |   20% |
| At least one sentence that no other card has           |   66% |
| Fully covered by the 10,000 most common templates      |   45% |

14,619 cards have exactly one unique sentence and 11,149 have none. A typical
card is shared clauses composed in one new way, which is what the vocabulary
models, so the cost of a card is in finding the clauses and testing the result.
phase.rs spends about 694,000 lines on a grammar of composition.

The Phase drafter's coverage (`just card phase-coverage`) counted the cards with
a complete draft, meaning a draft with no unsupported clause:

| Measure                                              | Cards |
| ---------------------------------------------------- | ----: |
| Baseline, 2026-12-15, Phase release 82bf5613ea79a221 | 2,465 |
| Final, 2026-12-19, Phase release 63afd55f125ac2b4    | 9,660 |

The final run also counted 824 implemented cards, 1,076 complete from the store,
12,766 `composed`, 7,765 `vocabulary` and 420 `mechanism`. The two runs use
different Phase releases.

**From the bug log to guards** (P7). The 59 entries of [bugs.md](bugs.md) on
2026-11-15, grouped by what would have stopped each, and the guard as built.
Some entries belong to two classes.

| Class of bug                                                                                                     | Entries | Guard as built                                                                                                                                            |
| ---------------------------------------------------------------------------------------------------------------- | ------: | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| A reader handled some kinds of a thing and skipped the rest                                                      |       9 | No wildcard arm over an enum; a reader that means "anything else" calls a predicate on the enum that is itself an exhaustive match                        |
| Slot order reached an event, a save or a tie-break                                                               |       9 | `Bitboard::iter` is the kernel's; other crates use set queries and named orders (`State::in_game_order`); every scenario runs under three slot numberings |
| A value was narrowed or widened wrongly between the `Small` and `Large` layouts                                  |       5 | The four cast lints; every card scenario compared in both layouts at every decision; the fuzzers compare one game in sixteen                              |
| Two functions answered one rules question differently                                                            |      10 | One named query per question; one module owns each rule (`rule-ownership`); the module passes merged parallel readers                                     |
| A cache or a flag went stale                                                                                     |       6 | Every cache compared with a recompute in debug builds (`vellum_rules/src/reference.rs`)                                                                   |
| The wrong kind of object was assumed (a token counted as a card, a hidden card behind a copy, a spell that left) |       7 | Typed references made only by kernel queries that check (§5)                                                                                              |
| A list ran out of room, or a push was ignored                                                                    |       5 | The `discarded-push` check                                                                                                                                |
| A paused resolution or step replayed differently                                                                 |       4 | The replay differential, extended to a step's transaction and a cast inside a resolution                                                                  |
| A card did less than its text                                                                                    |       4 | The `card-text` check, and the mutation check over every part of a definition                                                                             |

Of the 46 entries added from 2026-11-20 to 2026-11-25, seven got past these
guards: four from memos that hold a bare slot or walks inside the kernel, two
slot-order walks inside the kernel, where `Bitboard::iter` is public by design,
and two layout differences found before the both-layout comparison ran at every
decision. The classes that recurred were a reader that saw only one face or kind
of a card (9 entries), identity held as a bare slot (5), two functions answering
one question (5) and a card doing less than its text (about 10). Every entry
names the guard that now stops its class, or why none can.

**The `L: Layout` parameter.** At `6780191a6`, 640 of 831 non-test declarations
in `vellum_rules` named `L: Layout`. Moving `destroy` and `destroy_all` into one
`impl<L: Layout> Game<'_, L>` took `actions/destroy.rs` from 90 to 93 lines,
with six signature lines either way, and the other methods would need names that
tell `tokens::create`, `emblems::create` and `delayed_triggers::create` apart on
one type. Concrete `Small` and `Large` engine entry points, selected through
`Layout::of`:

| Prototype                                | Warm downstream check (s) | Rollout instructions |
| ---------------------------------------- | ------------------------: | -------------------: |
| Free functions                           |                      2.79 |          379,802,256 |
| Methods for destroy                      |                      2.51 |          379,802,256 |
| Methods and concrete engine entry points |                      3.57 |          382,373,878 |

The concrete entry points halved `vellum_search`'s generated LLVM lines
(1,174,938 to 583,060) but took the `vellum_rules` library unit from 3.2 s to
42.7 s and the rollout count up 0.68%, so neither change was adopted.

**The rehearsal with the card workflow** (P12). `just scale` clones three of
every four cards from card files with no `scenarios` module and the fourth from
files that keep one, as the pool will be. Two runs of `just scale --edits 8`,
50,000 clones in 68 set crates, on a machine at a load of 13 to 19 on 10 cores:

| Measure                  | All scenarios       | Three quarters none |
| ------------------------ | ------------------- | ------------------- |
| Cold check               | 269.2 s (550 CPU-s) | 127.5 s (295 CPU-s) |
| Release build            | 80.7 s (216 CPU-s)  | 57.9 s (178 CPU-s)  |
| One-edit rebuild, median | 2.0 s               | 1.8 s               |
| Largest compiler process | 1.93 GiB            | 1.04 GiB            |
| `target` after build     | 11.8 GB             | 7.6 GB              |

The mix halves the cold check's CPU cost. `BUDGETS` holds the cold check to 140
s under load; the 60 s target stays for an idle machine. On 2026-11-25, at
`96105c07d` with 189 card files (41 with no `scenarios` module) and a load of 8
to 10: cold check 88.9 s (276 CPU-s), release build 59.2 s, one-edit rebuild 1.7
s, largest compiler process 1.11 GiB, and script checks 0.084 s a card, about
5,300 CPU-seconds for 50,000 clones. The rehearsal's one-edit rebuild rechecks
only the set crates; Ignite's `one-card` rebuild count for the real workspace,
which also rebuilds every crate and test binary that depends on the card list,
was 240 billion instructions over 73 crates at `d72ba5ca3`.

**The card workflow, measured on twelve new cards** (P4). The first six
unimplemented candidates in each of the `drafted` and `composed` tiers of
`just set plan ths`, both worked on GPT-6.2 Sol:

| Measure                                     | Drafted (light) | Composed (middle) | Median before 2026-11-20 |
| ------------------------------------------- | --------------: | ----------------: | -----------------------: |
| Candidates                                  |               6 |                 6 |                          |
| Cards landed                                |               2 |                 4 |                          |
| Blocked by missing vocabulary               |               0 |                 2 |                          |
| Handed off for exporter or scenario work    |               4 |                 0 |                          |
| Drafts correct as written                   |          5 of 6 |            0 of 6 |                          |
| Passed the fast card check on its first run |          4 of 6 |            0 of 4 |                          |
| Passed the full card check on its first run |          2 of 4 |            4 of 4 |                          |
| Landed with no hand-written scenario        |          2 of 2 |            1 of 4 |                          |
| Median lines per landed card file           |              14 |              32.5 |                      123 |
| Tokens per landed card                      |         14.41 M |           10.14 M |                   8.58 M |
| Direct dollars per landed card              |           $1.76 |             $1.27 |                    $1.29 |
| Agent minutes per landed card               |            22.3 |              17.7 |                     12.0 |

Both pilot tiers cost more per landed card than the median before, which covers
11 files with session data. Three of the six landed cards passed using generated
scenarios alone, but two of those had activation-cost mutants only Vellum could
tell apart, so the generated bar held fully for one candidate in eight. The
pilot's largest single cost was hand-written scenarios for gaps the generator
shares across cards (an enters trigger of another permanent, the scry export),
most of which were then fixed in the generator. `just set plan ths` against its
first run: implemented 0 to 10, store 12 to 13, drafted 27 to 22, composed 35 to
36, vocabulary 96 to 89, mechanism 41 to 41. The `vocabulary` tier, 44% of
Theros, is where a set's cost is: its two largest groups (`static:Continuous`,
21 cards, and heroic's `trigger:SpellCast`, 16) are one vocabulary entry each.

**The rollout count, the state and the code.** The WU mirror's rollouts measured
378,210,316 instructions at the first change of Part II and about 380.7 million
on 2026-11-25 (+0.66%, inside the gate's 1% tolerance), counting every change
between, not only Part II's. Banding's +754,056 and one other rise of 141,601
went over the zero-increase rule with the owner's approval. `State<Small>` went
from 20,240 to 20,472 bytes: the subgame turn count, the turn plan, linked exile
and the face-down flag. Non-test lines, counting each file up to its
`#[cfg(test)]`:

| Crate           | 2026-11-19 | 2026-11-25 |  Change |
| --------------- | ---------: | ---------: | ------: |
| `vellum_kernel` |     24,031 |     28,655 |  +4,624 |
| `vellum_rules`  |     25,245 |     31,886 |  +6,641 |
| `vellum_card`   |     14,850 |     19,857 |  +5,007 |
| In all          |     64,126 |     80,398 | +16,272 |

The module passes removed about 400 lines, so the growth is the mechanisms of
the 29 keystones. Random play stalled in 0 of 2,000 games and the keystone pool
in 2 of 1,000, both on the turn budget.

**The census.** `just census` counts, over the pool's cards, which mechanics in
Forge's card scripts the vocabulary lacks. It reads only kind names (ability
APIs, trigger modes, static modes, replacement events and keywords) and never
keeps a parameter or emits a definition (**K16**). `data/census-coverage.json`
lists the kinds `vellum_card` covers, each with its entry, and a test fails when
an entry no longer exists. The report goes to `$VELLUM_CACHE/census.json`,
ordered by the cards that only that kind blocks. On 2026-11-25, 6,878 of 32,177
pool cards (21.4%) used only covered kinds, against 20.4% when Part II began;
mapping the kinds the keystones built to their entries accounts for 0.8 points
of that. The largest uncovered kinds:

| Kind                  | Alone | Cards |
| --------------------- | ----: | ----: |
| `trigger:ChangesZone` | 2,008 | 6,641 |
| `effect:ChangeZone`   | 1,294 | 5,155 |
| `static:Continuous`   | 1,255 | 4,199 |
| `effect:Effect`       |   341 | 1,622 |
| `effect:PumpAll`      |   330 |   919 |
| `effect:Animate`      |   257 |   781 |
| `static:ReduceCost`   |   200 |   485 |
| `effect:Tap`          |   198 | 1,426 |
| `trigger:DamageDone`  |   196 |   799 |
| `keyword:etbCounter`  |   173 |   463 |

Some kinds are broader than one vocabulary entry (`ChangeZone` covers return,
exile and put-into-library), so they stay uncovered until a single entry
matches. The keystones built mechanisms, not breadth, so the first three rows
are still the levers.

### Performance keystone decisions and measurements

| Decision                                                                                                    | Reason                                                                                                                                               |
| ----------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Small` gives each token its own slot; `Large` uses copy-on-write token stacks and batched triggers/copies. | `Small` keeps flat 1-slot identity and zero stack overhead; `Large` scales to huge token boards and Storm counts without exhausting slots or queues. |
| Search groups interchangeable attackers and passes between identical triggers per seat.                     | Wide boards cost fewer decisions while human seats retain their choices.                                                                             |
| Priced mana, changes to mana, grants and combat requirements use gated paths.                               | Games without those mechanisms avoid their work.                                                                                                     |
| Grants use a shared table and per-permanent masks; lending uses the same table.                             | Many recipients share an ability without a per-object list.                                                                                          |
| Combat choices preserve a legal completion satisfying the maximum requirements.                             | Requirements and restrictions can interact with menace and attack costs.                                                                             |
| Token and counter replacements rewrite typed proposals.                                                     | Replacement ordering is decided before the state changes.                                                                                            |

An audit of the 2026-11-30 staging snapshot measured `State<Small>` at 20,392
bytes and `Derived<Small>` at 36, down from 20,472 and 40. Ordinary rollout
instructions fell from 356,396,901 to 337,817,115 (5.21%); this comparison
includes other intervening changes. The audit counted 266 retained new or
renamed handwritten scenarios; all ten keystone card checks passed, with some
oracle cases unsupported.
