//! A spell exiled with the choices made for it and put back onto the stack later as a copy of the
//! original ([`vellum_card::StackEffect::ExileRemembered`] and
//! [`vellum_card::StackEffect::PutRemembered`]): the costs paid for it, its division, what was
//! spliced onto it and what it was cast as ([CR 707.10]).
//!
//! [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710

use vellum_card::{Castings, CounterKind, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const MEDDLING: &str = names::ERTAIS_MEDDLING;
const BOLT: &str = names::LIGHTNING_BOLT;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

pub const BY_CARD: &[(&str, &[Scenario])] = &[(MEDDLING, DELAYED)];

/// The opponent's turn, with Ertai's Meddling in hand and the mana for an X of 1.
const TABLE: Scenario = Scenario::setup()
    .at(2, P1, TurnStep::PrecombatMain)
    .hand(P0, &[MEDDLING])
    .battlefield(P0, &[ISLAND, ISLAND])
    .library(P0, &[ISLAND; 6])
    .library(P1, &[PLAINS; 6]);

/// The opponent casts `card` with its option `n` paid.
const fn pays(card: &'static str, n: u8) -> Action {
    Action::Cast {
        player: P1,
        card,
        face: FaceIx::FRONT,
        costs: Castings::only(n),
    }
}

const DELAYED: &[Scenario] = &[
    // The kicker cost paid is one of the "additional or alternative costs" copied.
    TABLE
        .titled("a delayed Burst Lightning is still kicked")
        .interaction(&[names::BURST_LIGHTNING])
        .hand(P1, &[names::BURST_LIGHTNING])
        .battlefield(P1, &[MOUNTAIN; 5])
        .actions(&[
            pays(names::BURST_LIGHTNING, 0),
            THEM.targets_player(ME),
            ME.casts(MEDDLING),
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            Resolve,
            ME.life(16),
        ]),
    // Ruling: "it still 'remembers' the flashback cost was originally paid. It'll be exiled when it
    // resolves or otherwise leaves the stack."
    TABLE
        .titled("a delayed spell cast with flashback is exiled as it resolves")
        .interaction(&[names::THINK_TWICE])
        .graveyard(P1, &[names::THINK_TWICE])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            pays(names::THINK_TWICE, 0),
            ME.casts(MEDDLING),
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            THEM.has(Zone::Exile, names::THINK_TWICE, 0),
            Resolve,
            THEM.has_cards(Zone::Hand, 1),
            THEM.has(Zone::Exile, names::THINK_TWICE, 1),
            THEM.has(Zone::Graveyard, names::THINK_TWICE, 0),
        ]),
    // Ruling: "Anything that triggers off of casting spells, such as Contemplation, won't trigger."
    TABLE
        .titled("a delayed spell is not cast as it comes back")
        .interaction(&[names::CONTEMPLATION, BOLT])
        .hand(P1, &[BOLT])
        .battlefield(P1, &[MOUNTAIN, names::CONTEMPLATION])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            THEM.life(21),
            THEM.passes(),
            ME.casts(MEDDLING),
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            stack(1),
            Resolve,
            THEM.life(21),
            ME.life(17),
        ]),
    // Both targets are decisions made for the spell, and so is the damage divided among them.
    TABLE
        .titled("a delayed Arc Lightning keeps both targets and its division")
        .interaction(&[names::ARC_LIGHTNING])
        .battlefield(P0, &[ISLAND, ISLAND, props::VANILLA.card])
        .hand(P1, &[names::ARC_LIGHTNING])
        .battlefield(P1, &[MOUNTAIN; 3])
        .actions(&[
            THEM.casts(names::ARC_LIGHTNING),
            THEM.target_count(2),
            THEM.targets_player(ME),
            THEM.targets(props::VANILLA.card),
            THEM.answers(DecisionKind::ChooseObject, Pick::Number { n: 2 }),
            ME.casts(MEDDLING),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            Resolve,
            ME.life(18),
            ME.controls(props::VANILLA.card, 0),
        ]),
    // Ruling: an Arcane spell comes back with the effects spliced onto it, and no more can be.
    TABLE
        .titled("a delayed Arcane spell keeps what was spliced onto it")
        .interaction(&[names::REACH_THROUGH_MISTS, names::GLACIAL_RAY])
        .hand(P1, &[names::REACH_THROUGH_MISTS, names::GLACIAL_RAY])
        .battlefield(P1, &[ISLAND, MOUNTAIN, MOUNTAIN])
        .actions(&[
            THEM.casts(names::REACH_THROUGH_MISTS),
            THEM.picks_up_to(names::GLACIAL_RAY),
            THEM.targets_player(ME),
            ME.casts(MEDDLING),
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            Resolve,
            ME.life(18),
            THEM.has_cards(Zone::Hand, 2),
        ]),
    // CR 707.10: "If an effect of the copy refers to objects used to pay its costs, it uses the
    // objects used to pay the costs of the original spell".
    TABLE
        .titled("a delayed Venerated Loxodon remembers the creatures that convoked it")
        .interaction(&[names::VENERATED_LOXODON])
        .hand(P1, &[names::VENERATED_LOXODON])
        .battlefield(P1, &[PLAINS, PLAINS, PLAINS, PLAINS, WOLF])
        .actions(&[
            THEM.casts(names::VENERATED_LOXODON),
            THEM.tapped(WOLF, 1),
            ME.casts(MEDDLING),
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            Resolve,
            Resolve,
            THEM.controls(names::VENERATED_LOXODON, 1),
            THEM.counters(WOLF, CounterKind::PlusOne, 1),
        ]),
    // Ruling: "the spell will create a face up, 2/2, colorless, nameless creature with no text."
    TABLE
        .titled("a delayed face-down spell comes back as a face-up 2/2 with no text")
        .interaction(&[names::WILLBENDER])
        .hand(P1, &[names::WILLBENDER])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            THEM.casts_face(names::WILLBENDER, FaceIx::DOWN),
            ME.casts(MEDDLING),
            THEM.has(Zone::Exile, names::WILLBENDER, 1),
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            Resolve,
            THEM.has(Zone::Exile, names::WILLBENDER, 0),
            THEM.has_cards(Zone::Battlefield, 4),
            THEM.controls(names::WILLBENDER, 0),
            THEM.controls("", 1),
            THEM.pt("", 2, 2),
            THEM.face_down("", 0),
        ]),
    // Desertion puts the card itself onto the battlefield: the spell, a copy of the face-down one,
    // did not become the permanent (CR 400.7).
    TABLE
        .titled("a returned face-down spell that Desertion takes is its own card again")
        .interaction(&[names::WILLBENDER, names::DESERTION])
        .hand(P0, &[MEDDLING, names::DESERTION])
        .battlefield(P0, &[ISLAND; 5])
        .hand(P1, &[names::WILLBENDER])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            THEM.casts_face(names::WILLBENDER, FaceIx::DOWN),
            ME.casts(MEDDLING),
            ME.x(1),
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            THEM.passes(),
            ME.casts(names::DESERTION),
            ME.controls(names::WILLBENDER, 1),
        ]),
    // Ruling: "a delayed spell that targets another spell won't resolve ... since it will find that
    // its target is no longer on the stack."
    TABLE
        .titled("a delayed Counterspell finds its target gone")
        .interaction(&[BOLT])
        .hand(P0, &[MEDDLING, BOLT])
        .battlefield(P0, &[ISLAND, ISLAND, MOUNTAIN])
        .hand(P1, &[names::COUNTERSPELL])
        .battlefield(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.passes(),
            THEM.casts(names::COUNTERSPELL),
            ME.casts(MEDDLING),
            ME.targets(names::COUNTERSPELL),
            Resolve,
            THEM.life(17),
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            Resolve,
            THEM.has(Zone::Graveyard, names::COUNTERSPELL, 1),
            stack(0),
        ]),
    // Ruling: "Once it is put back on the stack, it is a 'new' spell again and can be countered or
    // even targeted by another Ertai's Meddling."
    TABLE
        .titled("a spell put back can be delayed again")
        .interaction(&[BOLT])
        .hand(P0, &[MEDDLING, MEDDLING])
        .hand(P1, &[BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.casts(MEDDLING),
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            THEM.passes(),
            ME.casts(MEDDLING),
            stack(0),
            advance_to(5, TurnStep::Upkeep),
            ME.life(20),
            advance_to(6, TurnStep::Upkeep),
            stack(1),
            Resolve,
            Resolve,
            ME.life(17),
        ]),
    // Ruling: "If a copy of a spell (one that has no card representing it) is affected by Ertai's
    // Meddling, the spell ceases to exist when exiled." The copy is the one epic makes at the
    // upkeep, and the next upkeep makes its own.
    TABLE
        .titled("a delayed copy of a spell never comes back")
        .interaction(&[names::ENDLESS_SWARM])
        .hand(P1, &[names::ENDLESS_SWARM, PLAINS])
        .battlefield(P1, &[names::FOREST; 8])
        .actions(&[
            THEM.casts(names::ENDLESS_SWARM),
            Resolve,
            THEM.controls("Snake Token", 1),
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            stack(1),
            THEM.passes(),
            ME.casts(MEDDLING),
            stack(0),
            THEM.controls("Snake Token", 1),
            advance_to(4, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(6, TurnStep::Upkeep),
            stack(1),
        ]),
    // "That player's upkeeps" are nobody else's, and the ability's controller may be a third player.
    TABLE
        .titled("only the upkeeps of the spell's controller count with three players")
        .seats(3)
        .library(P2, &[MOUNTAIN; 6])
        .interaction(&[BOLT])
        .hand(P0, &[])
        .battlefield(P0, &[])
        .hand(P1, &[BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P2, &[MEDDLING])
        .battlefield(P2, &[ISLAND, ISLAND])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Player(P2).casts(MEDDLING),
            advance_to(3, TurnStep::Upkeep),
            stack(0),
            advance_to(4, TurnStep::Upkeep),
            stack(0),
            advance_to(5, TurnStep::Upkeep),
            stack(1),
            Resolve,
            Resolve,
            ME.life(17),
        ]),
];
