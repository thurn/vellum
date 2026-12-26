//! Mana kept for one way of turning a face-down permanent face up: a morph cost, or the mana cost
//! of a manifested creature, and neither a disguise cost nor a cloaked creature's mana cost
//! ([CR 106.6](https://yawgatog.com/resources/magic-rules/#R1066)), with Qarsi Deceiver.

use vellum_card::{CounterKind, FaceIx, TurnStep, Zone};
use vellum_engine::DecisionKind;
use vellum_scenario::{Action, Assertion, P0, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, advance_to};

use crate::{names, props};

const DECEIVER: &str = names::QARSI_DECEIVER;
const DREAD: &str = names::MANIFEST_DREAD;
/// A 6/5 creature for {5}{G} with "Megamorph {6}{G}".
const KROTIQ: &str = names::SEGMENTED_KROTIQ;
/// A creature with "Disguise {1}{W}".
const NIGHTWATCH: &str = names::MUSEUM_NIGHTWATCH;
/// "{2}, Sacrifice this artifact: Choose one", of which the first is "Cloak the top card of your
/// library."
const NOTE: &str = names::RANSOM_NOTE;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;
const BEARS: &str = props::GREEN_CREATURE.card;
const EQUIPMENT: &str = props::EQUIPMENT.card;
const INSTANT: &str = props::INSTANT.card;

const fn turning_up(card: &'static str) -> Action {
    Action::TurnFaceUp { player: P0, card }
}

const fn castable(card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Hand,
        card,
        available,
    })
}

/// "Spend this mana only to cast a face-down creature spell, pay a mana cost to turn a manifested
/// creature face up, or pay a morph cost." A megamorph cost is a morph cost ([CR 702.37b]), and
/// only paying it, not the mana cost of the same card, puts a +1/+1 counter on the creature.
///
/// [CR 702.37b]: https://yawgatog.com/resources/magic-rules/#R70237b
pub const MORPH_MANA: &[Scenario] = &[
    Scenario::new("Qarsi Deceiver's mana casts a creature spell face down for megamorph")
        .interaction(&[KROTIQ])
        .battlefield(P0, &[DECEIVER, FOREST, FOREST])
        .hand(P0, &[KROTIQ])
        .actions(&[
            ME.casts_face(KROTIQ, FaceIx::DOWN),
            ME.tapped(DECEIVER, 1),
            Resolve,
            ME.face_down(KROTIQ, 1),
        ]),
    Scenario::new("Qarsi Deceiver's mana casts a creature spell face down for disguise")
        .interaction(&[NIGHTWATCH])
        .battlefield(P0, &[DECEIVER, PLAINS, PLAINS])
        .hand(P0, &[NIGHTWATCH])
        .actions(&[
            ME.casts_face(NIGHTWATCH, FaceIx::DOWN_WARD),
            ME.tapped(DECEIVER, 1),
            Resolve,
            ME.face_down(NIGHTWATCH, 1),
        ]),
    // A land to play gives the player priority to be asked about.
    Scenario::new("Qarsi Deceiver's mana casts no creature spell face up")
        .battlefield(P0, &[DECEIVER, FOREST])
        .hand(P0, &[BEARS, FOREST])
        .actions(&[castable(BEARS, false)]),
    Scenario::new("Qarsi Deceiver's mana casts no artifact spell")
        .battlefield(P0, &[DECEIVER])
        .hand(P0, &[EQUIPMENT, FOREST])
        .actions(&[castable(EQUIPMENT, false)]),
    Scenario::new("Qarsi Deceiver's mana pays a manifested creature's mana cost")
        .interaction(&[DREAD, KROTIQ])
        .battlefield(
            P0,
            &[
                DECEIVER, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
            ],
        )
        .hand(P0, &[DREAD])
        .library(P0, &[KROTIQ, INSTANT, names::ISLAND])
        .actions(&[
            ME.casts(DREAD),
            Resolve,
            ME.picks(KROTIQ),
            ME.tapped(DECEIVER, 0),
            turning_up(KROTIQ),
            ME.face_down(KROTIQ, 0),
            ME.tapped(DECEIVER, 1),
            ME.counters(KROTIQ, CounterKind::PlusOne, 0),
            ME.pt(KROTIQ, 6, 5),
        ]),
    // Tapped on the turn the spell is cast, the Deceiver pays for the megamorph cost two turns on.
    Scenario::new("Qarsi Deceiver's mana pays a megamorph cost")
        .interaction(&[KROTIQ])
        .permanents(P0, &[Permanent::new(DECEIVER).tapped()])
        .battlefield(P0, &[FOREST; 6])
        .library(P0, &[INSTANT; 3])
        .hand(P0, &[KROTIQ])
        .actions(&[
            ME.casts_face(KROTIQ, FaceIx::DOWN),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            turning_up(KROTIQ),
            ME.face_down(KROTIQ, 0),
            ME.tapped(DECEIVER, 1),
            ME.counters(KROTIQ, CounterKind::PlusOne, 1),
            ME.pt(KROTIQ, 7, 6),
        ]),
    Scenario::new("Qarsi Deceiver's mana pays the megamorph cost of a manifested creature")
        .interaction(&[KROTIQ])
        .battlefield(
            P0,
            &[DECEIVER, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST],
        )
        .permanents(P0, &[Permanent::new(KROTIQ).manifested()])
        .actions(&[
            turning_up(KROTIQ),
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 1 }),
            ME.face_down(KROTIQ, 0),
            ME.tapped(DECEIVER, 1),
            ME.counters(KROTIQ, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("Qarsi Deceiver's mana pays no disguise cost")
        .interaction(&[NIGHTWATCH])
        .battlefield(P0, &[DECEIVER, PLAINS, PLAINS])
        .permanents(P0, &[Permanent::new(NIGHTWATCH).face_down()])
        .actions(&[
            turning_up(NIGHTWATCH),
            ME.face_down(NIGHTWATCH, 0),
            ME.tapped(PLAINS, 2),
            ME.tapped(DECEIVER, 0),
        ]),
    // Ransom Note's ability takes two of the lands, and turning the creature up the other two.
    Scenario::new("Qarsi Deceiver's mana pays no cloaked creature's mana cost")
        .interaction(&[NOTE])
        .battlefield(P0, &[DECEIVER, NOTE, FOREST, FOREST, FOREST, FOREST])
        .library(P0, &[BEARS, FOREST])
        .actions(&[
            ME.activates(NOTE, 1),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            Resolve,
            turning_up(BEARS),
            ME.face_down(BEARS, 0),
            ME.tapped(FOREST, 4),
            ME.tapped(DECEIVER, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(DECEIVER, MORPH_MANA)];
