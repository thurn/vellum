//! Returning cards face down as basic lands ([CR 708.2a], [CR 708.3]), manifesting from hand
//! privately ([CR 701.40a]), manifesting dread ([CR 701.62a]), and turning permanents face up
//! (including instant/sorcery reveals, [CR 701.40g], and conditional face-up choices on Rooms,
//! [CR 709.5c]).
//!
//! [CR 701.40a]: https://yawgatog.com/resources/magic-rules/#R70140a
//! [CR 701.40g]: https://yawgatog.com/resources/magic-rules/#R70140g
//! [CR 701.62a]: https://yawgatog.com/resources/magic-rules/#R70162a
//! [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
//! [CR 708.3]: https://yawgatog.com/resources/magic-rules/#R7083
//! [CR 709.5c]: https://yawgatog.com/resources/magic-rules/#R7095c

use vellum_card::{CounterKind, DecisionKind, FaceIx, Subtype, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const LAB: &str = names::EXPERIMENTAL_LAB_STAFF_ROOM;
const SCROLL: &str = names::SCROLL_OF_FATE;
const YEDORA: &str = names::YEDORA_GRAVE_GARDENER;
const ZIMONE: &str = names::ZIMONE_MYSTERY_UNRAVELER;
const BOLT: &str = names::LIGHTNING_BOLT;
const ACT_OF_TREASON: &str = names::ACT_OF_TREASON;
const RAISE_THE_ALARM: &str = names::RAISE_THE_ALARM;
const EXPLOSIVE_VEGETATION: &str = names::EXPLOSIVE_VEGETATION;
const GROWTH_SPIRAL: &str = names::GROWTH_SPIRAL;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const VANILLA: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const INSTANT: &str = props::INSTANT.card;
const SOLDIER: &str = "Soldier Token";

/// Yedora, Grave Gardener: nontoken returns as a face-down Forest land, tokens do not trigger,
/// and a stolen creature returns under its owner's control.
pub const YEDORA_FORESTS: &[Scenario] = &[
    Scenario::new("Yedora ignores a dying token and returns a nontoken creature as a Forest land")
        .interaction(&[RAISE_THE_ALARM, BOLT])
        .battlefield(P0, &[PLAINS, PLAINS, MOUNTAIN, MOUNTAIN])
        .permanents(P0, &[Permanent::new(YEDORA), Permanent::new(VANILLA)])
        .hand(P0, &[RAISE_THE_ALARM, BOLT, BOLT])
        .actions(&[
            ME.casts(RAISE_THE_ALARM),
            Resolve,
            ME.controls(SOLDIER, 2),
            ME.casts(BOLT),
            ME.targets(SOLDIER),
            Resolve,
            stack(0),
            ME.controls(SOLDIER, 1),
            ME.casts(BOLT),
            ME.targets(VANILLA),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            ME.has(Zone::Graveyard, VANILLA, 0),
            ME.face_down(VANILLA, 1),
            ME.creature(VANILLA, false),
            ME.has_subtype(VANILLA, Subtype::Forest, true),
            ME.controls(VANILLA, 1),
        ]),
    Scenario::new(
        "Yedora returns a stolen creature face down as a Forest under its owner's control",
    )
    .interaction(&[ACT_OF_TREASON, BOLT])
    .battlefield(P0, &[MOUNTAIN; 4])
    .permanents(P0, &[Permanent::new(YEDORA)])
    .battlefield(P1, &[VANILLA])
    .hand(P0, &[ACT_OF_TREASON, BOLT])
    .actions(&[
        ME.casts(ACT_OF_TREASON),
        ME.targets(VANILLA),
        Resolve,
        ME.controls(VANILLA, 1),
        ME.casts(BOLT),
        ME.targets(VANILLA),
        Resolve,
        THEM.has(Zone::Graveyard, VANILLA, 1),
        stack(1),
        Resolve,
        ME.yes(),
        THEM.has(Zone::Graveyard, VANILLA, 0),
        THEM.face_down(VANILLA, 1),
        THEM.controls(VANILLA, 1),
        THEM.creature(VANILLA, false),
        ME.controls(VANILLA, 0),
    ]),
];

/// Zimone, Mystery Unraveler: two simultaneous land entries manifest dread then turn face up,
/// and attempting to turn a manifested instant face up reveals it and leaves it face down.
pub const ZIMONE_LANDFALL: &[Scenario] = &[
    Scenario::new(
        "Zimone manifests dread on the first resolution and turns face up on the second for two simultaneous lands",
    )
    .interaction(&[EXPLOSIVE_VEGETATION])
    .battlefield(P0, &[FOREST; 4])
    .permanents(P0, &[Permanent::new(ZIMONE)])
    .hand(P0, &[EXPLOSIVE_VEGETATION])
    .library(P0, &[FOREST, ISLAND, VANILLA, PLAINS])
    .actions(&[
        ME.casts(EXPLOSIVE_VEGETATION),
        Resolve,
        ME.picks_up_to(FOREST),
        ME.picks_up_to(ISLAND),
        ME.chooses(DecisionKind::TriggerOrder, ZIMONE),
        stack(2),
        Resolve,
        ME.picks(VANILLA),
        ME.face_down(VANILLA, 1),
        ME.pt(VANILLA, 2, 2),
        ME.has(Zone::Graveyard, PLAINS, 1),
        Resolve,
        ME.yes(),
        ME.face_down(VANILLA, 0),
        ME.pt(VANILLA, 2, 1),
    ]),
    Scenario::new("Zimone reveals a manifested instant without turning it face up")
        .interaction(&[GROWTH_SPIRAL])
        .battlefield(P0, &[FOREST, ISLAND])
        .permanents(P0, &[Permanent::new(ZIMONE)])
        .hand(P0, &[FOREST, GROWTH_SPIRAL])
        .library(P0, &[INSTANT, PLAINS, FOREST])
        .actions(&[
            ME.plays(FOREST),
            stack(1),
            Resolve,
            ME.picks(INSTANT),
            ME.face_down(INSTANT, 1),
            ME.has(Zone::Graveyard, PLAINS, 1),
            ME.casts(GROWTH_SPIRAL),
            Resolve,
            ME.picks_up_to(FOREST),
            stack(1),
            Resolve,
            ME.yes(),
            ME.face_down(INSTANT, 1),
        ]),
];

/// Scroll of Fate: manifesting a card from hand privately and turning it face up for its mana cost.
pub const SCROLL_MANIFEST: &[Scenario] = &[Scenario::new(
    "Scroll of Fate manifests a creature from hand and it turns face up for its mana cost",
)
.battlefield(P0, &[FOREST, FOREST])
.permanents(P0, &[Permanent::new(SCROLL)])
.hand(P0, &[BEARS, INSTANT])
.actions(&[
    ME.activates(SCROLL, 0),
    Resolve,
    ME.picks(BEARS),
    ME.face_down(BEARS, 1),
    ME.pt(BEARS, 2, 2),
    ME.has(Zone::Hand, INSTANT, 1),
    Action::TurnFaceUp {
        player: P0,
        card: BEARS,
    },
    ME.face_down(BEARS, 0),
    ME.pt(BEARS, 2, 2),
])];

/// Experimental Lab // Staff Room: unlocking Experimental Lab puts both counter kinds on the
/// manifested creature, and Staff Room puts a +1/+1 counter on a face-up attacker without asking.
pub const LAB_AND_STAFF_ROOM: &[Scenario] = &[
    Scenario::new(
        "Experimental Lab counters the manifested creature and Staff Room counters a face-up attacker without prompting",
    )
    .battlefield(P0, &[FOREST; 7])
    .permanents(P0, &[Permanent::new(VANILLA)])
    .hand(P0, &[LAB])
    .library(P0, &[BEARS, PLAINS, FOREST])
    .actions(&[
        ME.casts_face(LAB, FaceIx::FRONT),
        Resolve,
        stack(1),
        Resolve,
        ME.picks(BEARS),
        ME.face_down(BEARS, 1),
        ME.counters(BEARS, CounterKind::PlusOne, 2),
        ME.counters(BEARS, CounterKind::Trample, 1),
        ME.pt(BEARS, 4, 4),
        ME.unlocks(LAB, "Staff Room"),
        ME.attacks_with(VANILLA),
        advance_to(1, TurnStep::PostcombatMain),
        ME.counters(VANILLA, CounterKind::PlusOne, 1),
        ME.pt(VANILLA, 3, 2),
    ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (YEDORA, YEDORA_FORESTS),
    (ZIMONE, ZIMONE_LANDFALL),
    (SCROLL, SCROLL_MANIFEST),
    (LAB, LAB_AND_STAFF_ROOM),
];
