//! Historic cards that a permanent lets its controller play once each turn from a graveyard, which
//! are exiled as they leave the battlefield (The Eighth Doctor), or from the top of a library, which
//! makes a Food token (The Fourth Doctor). And a spell cast from a hand for its suspend cost as an
//! ability resolves (The Face of Boe), and a creature that becomes foretold as it deals damage (The
//! Foretold Soldier).

use vellum_card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const EIGHTH: &str = names::THE_EIGHTH_DOCTOR;
const FOURTH: &str = names::THE_FOURTH_DOCTOR;
const PLAYERS: &str = names::ASSEMBLE_THE_PLAYERS;
const BOE: &str = names::THE_FACE_OF_BOE;
const SOLDIER: &str = names::THE_FORETOLD_SOLDIER;
/// An artifact creature for {0}.
const THOPTER: &str = props::COLORLESS_CREATURE.card;
/// A creature for {1}{G}, which is not historic.
const BEARS: &str = props::GREEN_CREATURE.card;
/// An artifact land, which taps for {U}.
const SEAT: &str = names::SEAT_OF_THE_SYNOD;
const BOOMERANG: &str = names::BOOMERANG;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const LOTUS: &str = names::LOTUS_BLOOM;
const RIFT: &str = names::RIFT_BOLT;
const CHRONICLER: &str = names::AEON_CHRONICLER;
const CLONE: &str = names::CLONE;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOOD: &str = "Food Token";

/// Player 0 casts `card` for the casting options `costs` of its face.
const fn cast(card: &'static str, costs: Castings) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs,
    }
}

/// Whether player 0 is offered a cast of `card` from `zone`.
const fn castable(zone: Zone, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone,
        card,
        available,
    })
}

const FROM_GRAVEYARD: &[Scenario] = &[
    Scenario::new("A historic land played with The Eighth Doctor uses the turn's permission")
        .interaction(&[SEAT])
        .permanents(P0, &[Permanent::new(EIGHTH).sick()])
        .graveyard(P0, &[SEAT, ISLAND, THOPTER])
        .hand(P0, &[THOPTER])
        .actions(&[
            castable(Zone::Graveyard, THOPTER, true),
            ME.plays(SEAT),
            ME.controls(SEAT, 1),
            castable(Zone::Graveyard, THOPTER, false),
        ]),
    Scenario::new("The Eighth Doctor lets neither a basic land nor a bear be played")
        .permanents(
            P0,
            &[
                Permanent::new(EIGHTH).sick(),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
            ],
        )
        .graveyard(P0, &[ISLAND, BEARS])
        .hand(P0, &[THOPTER])
        .actions(&[
            castable(Zone::Graveyard, BEARS, false),
            // Passing, or the creature in hand.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    Scenario::new("A creature cast with The Eighth Doctor is exiled as it returns to a hand")
        .interaction(&[BOOMERANG])
        .permanents(P0, &[Permanent::new(EIGHTH).sick()])
        .graveyard(P0, &[THOPTER])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[BOOMERANG])
        .actions(&[
            ME.casts(THOPTER),
            Resolve,
            ME.passes(),
            THEM.casts(BOOMERANG),
            THEM.targets(THOPTER),
            ME.has(Zone::Exile, THOPTER, 1),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("A land played with The Eighth Doctor is exiled as it returns to a hand")
        .interaction(&[BOOMERANG, SEAT])
        .permanents(P0, &[Permanent::new(EIGHTH).sick()])
        .graveyard(P0, &[SEAT])
        .hand(P0, &[THOPTER])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[BOOMERANG])
        .actions(&[
            ME.plays(SEAT),
            ME.passes(),
            THEM.casts(BOOMERANG),
            THEM.targets(SEAT),
            ME.has(Zone::Exile, SEAT, 1),
        ]),
    // What it gained is about the permanent, and a countered spell never became one.
    Scenario::new("A spell cast with The Eighth Doctor and countered goes to the graveyard")
        .permanents(P0, &[Permanent::new(EIGHTH).sick()])
        .graveyard(P0, &[THOPTER])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(THOPTER),
            THEM.casts(COUNTERSPELL),
            ME.has(Zone::Graveyard, THOPTER, 1),
        ]),
];

/// An artifact creature that either permission accepts, above a land that only The Fourth Doctor's does.
const FOURTH_AND_PLAYERS: Scenario = Scenario::setup()
    .interaction(&[PLAYERS])
    .battlefield(P0, &[FOURTH, PLAYERS])
    .library(P0, &[THOPTER, SEAT, ISLAND]);

const FROM_THE_TOP: &[Scenario] = &[
    Scenario::new("The Fourth Doctor casts one historic spell from the top and makes a Food")
        .battlefield(P0, &[FOURTH])
        .library(P0, &[THOPTER, THOPTER, ISLAND])
        .actions(&[
            ME.casts(THOPTER),
            // The ability triggers above the spell.
            stack(2),
            Resolve,
            ME.controls(FOOD, 1),
            stack(1),
            Resolve,
            ME.controls(THOPTER, 1),
            castable(Zone::Library, THOPTER, false),
        ]),
    Scenario::new("The Fourth Doctor plays a historic land from the top and makes a Food")
        .interaction(&[SEAT])
        .battlefield(P0, &[FOURTH])
        .library(P0, &[SEAT, THOPTER, ISLAND])
        .actions(&[
            ME.plays(SEAT),
            stack(1),
            Resolve,
            ME.controls(SEAT, 1),
            ME.controls(FOOD, 1),
            castable(Zone::Library, THOPTER, false),
        ]),
    Scenario::new("The Fourth Doctor lets neither a basic land nor a bear be played")
        .battlefield(P0, &[FOURTH, FOREST, FOREST])
        .library(P0, &[BEARS, ISLAND])
        .hand(P0, &[THOPTER])
        .actions(&[castable(Zone::Library, BEARS, false)]),
    Scenario::new("A historic spell cast from a hand beside The Fourth Doctor makes no Food")
        .battlefield(P0, &[FOURTH])
        .hand(P0, &[THOPTER])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[ME.casts(THOPTER), stack(1), Resolve, ME.controls(FOOD, 0)]),
    FOURTH_AND_PLAYERS
        .titled("A spell cast with Assemble the Players leaves The Fourth Doctor's for a land")
        .interaction(&[PLAYERS, SEAT])
        .actions(&[
            ME.casts(THOPTER),
            ME.chooses(DecisionKind::ChooseObject, PLAYERS),
            Resolve,
            ME.controls(FOOD, 0),
            ME.plays(SEAT),
            Resolve,
            ME.controls(FOOD, 1),
            ME.controls(SEAT, 1),
        ]),
    FOURTH_AND_PLAYERS
        .titled("A spell cast with The Fourth Doctor leaves Assemble the Players for a bear")
        .battlefield(P0, &[FOURTH, PLAYERS, FOREST, FOREST])
        .library(P0, &[THOPTER, BEARS, ISLAND])
        .actions(&[
            ME.casts(THOPTER),
            ME.chooses(DecisionKind::ChooseObject, FOURTH),
            Resolve,
            Resolve,
            ME.controls(FOOD, 1),
            castable(Zone::Library, BEARS, true),
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
];

const FOR_SUSPEND: &[Scenario] = &[
    Scenario::new("The Face of Boe casts Lotus Bloom, which has no mana cost, for {0}")
        .interaction(&[LOTUS])
        .battlefield(P0, &[BOE])
        .hand(P0, &[LOTUS])
        .actions(&[
            ME.activates(BOE, 0),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, LOTUS),
            stack(1),
            Resolve,
            ME.controls(LOTUS, 1),
        ]),
    Scenario::new("The Face of Boe casts Rift Bolt for one red mana")
        .interaction(&[RIFT])
        .battlefield(P0, &[BOE, MOUNTAIN])
        .hand(P0, &[RIFT, BEARS])
        .actions(&[
            ME.activates(BOE, 0),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, RIFT),
            ME.targets_player(THEM),
            ME.tapped(MOUNTAIN, 1),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("The Face of Boe offers no spell whose suspend cost can't be paid")
        .interaction(&[RIFT])
        .battlefield(P0, &[BOE])
        .hand(P0, &[RIFT, THOPTER])
        .actions(&[
            ME.activates(BOE, 0),
            Resolve,
            stack(0),
            ME.has(Zone::Hand, RIFT, 1),
        ]),
    Scenario::new("The Face of Boe casts Aeon Chronicler with an X of 2 in its suspend cost")
        .interaction(&[CHRONICLER])
        .battlefield(P0, &[BOE, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[CHRONICLER, ISLAND, ISLAND])
        .actions(&[
            ME.activates(BOE, 0),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, CHRONICLER),
            ME.x(2),
            ME.tapped(ISLAND, 6),
            Resolve,
            ME.pt(CHRONICLER, 2, 2),
        ]),
    // "Suspend X—{X}{3}{U}. X can't be 0."
    Scenario::new("The Face of Boe can't cast Aeon Chronicler with an X of 0")
        .interaction(&[CHRONICLER])
        .battlefield(P0, &[BOE, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[CHRONICLER, THOPTER])
        .actions(&[
            ME.activates(BOE, 0),
            Resolve,
            stack(0),
            ME.has(Zone::Hand, CHRONICLER, 1),
        ]),
];

const FORETOLD: &[Scenario] = &[
    Scenario::new("The Foretold Soldier is exiled as it deals damage and cast on a later turn")
        .battlefield(P0, &[SOLDIER, FOREST, FOREST])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SOLDIER),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            THEM.life(14),
            ME.has(Zone::Exile, SOLDIER, 1),
            advance_to(3, TurnStep::PrecombatMain),
            cast(SOLDIER, Castings::only(0)),
            ME.tapped(FOREST, 2),
            Resolve,
            ME.controls(SOLDIER, 1),
        ]),
    // The ruling of 2023-10-13: a card that has no foretell cost in exile can't be cast.
    Scenario::new("A Clone that copies The Foretold Soldier is foretold and can't be cast")
        .interaction(&[CLONE])
        .battlefield(
            P0,
            &[SOLDIER, ISLAND, ISLAND, ISLAND, ISLAND, FOREST, FOREST],
        )
        .hand(P0, &[CLONE])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.casts(CLONE),
            Resolve,
            ME.picks_up_to(SOLDIER),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SOLDIER),
            ME.attacks_with(SOLDIER),
            ME.chooses(DecisionKind::TriggerOrder, SOLDIER),
            advance_to(3, TurnStep::CombatDamage),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, SOLDIER, 1),
            ME.has(Zone::Exile, CLONE, 1),
            advance_to(5, TurnStep::PrecombatMain),
            castable(Zone::Exile, SOLDIER, true),
            castable(Zone::Exile, CLONE, false),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (EIGHTH, FROM_GRAVEYARD),
    (FOURTH, FROM_THE_TOP),
    (BOE, FOR_SUSPEND),
    (SOLDIER, FORETOLD),
];
