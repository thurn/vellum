//! "If it's the first combat phase of the turn" and "if it's the first end step of the turn"
//! ([`vellum_card::Condition::FirstOfTurn`]) on abilities that add another, and a Vehicle "crewed
//! by" a creature this turn ([`vellum_card::Filter::CrewedByThisThisTurn`]).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const GLOVE: &str = names::GENJI_GLOVE;
const BALTHIER: &str = names::BALTHIER_AND_FRAN;
const YSHTOLA: &str = names::YSHTOLA_RHUL;

/// A Vehicle with crew 1 and no other ability, 4/3, or 5/4 with Balthier and Fran.
const VEHICLE: &str = names::SLEEK_SCHOONER;
/// Draws a card as it enters.
const HARPER: &str = names::ROVING_HARPER;
const CREATURE: &str = props::VANILLA.card;

/// The creature attacks, deals its damage twice, untaps and attacks again in the additional
/// combat, where the ability doesn't trigger.
pub const ONE_MORE_COMBAT: &[Scenario] =
    &[
        Scenario::new("Genji Glove adds one combat and doesn't trigger in it")
            .battlefield(
                P0,
                &[
                    GLOVE,
                    CREATURE,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                ],
            )
            .actions(&[
                ME.activates(GLOVE, 2),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CREATURE),
                stack(1),
                Resolve,
                ME.tapped(CREATURE, 0),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(16),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CREATURE),
                stack(0),
                ME.tapped(CREATURE, 1),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(12),
            ]),
    ];

/// The Vehicle that Balthier and Fran crewed attacks in both combats, and the ability triggers
/// in the first alone. A Vehicle crewed by another creature doesn't make it trigger.
pub const CREWED_BY: &[Scenario] = &[
    Scenario::new("Balthier and Fran crew a Vehicle and pay for one more combat")
        .interaction(&[VEHICLE])
        .battlefield(
            P0,
            &[
                BALTHIER,
                VEHICLE,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::FOREST,
            ],
        )
        .actions(&[
            ME.activates(VEHICLE, 0),
            Resolve,
            ME.tapped(BALTHIER, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VEHICLE),
            stack(1),
            Resolve,
            ME.yes(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(15),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VEHICLE),
            stack(0),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(10),
        ]),
    Scenario::new("a Vehicle crewed by another creature is not crewed by Balthier and Fran")
        .interaction(&[VEHICLE])
        .battlefield(
            P0,
            &[
                BALTHIER,
                VEHICLE,
                CREATURE,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::FOREST,
            ],
        )
        .actions(&[
            ME.activates(VEHICLE, 0),
            ME.picks(CREATURE),
            // Balthier and Fran could be tapped too, though the crew cost needs no more power.
            ME.done_picking(),
            Resolve,
            ME.tapped(BALTHIER, 0),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VEHICLE),
            ME.done_attacking(),
            stack(0),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
        ]),
];

/// The ability triggers in both end steps, and adds one only in the first.
pub const ONE_MORE_END_STEP: &[Scenario] =
    &[
        Scenario::new("Y'shtola Rhul returns a creature in two end steps and adds no third")
            .interaction(&[HARPER])
            .battlefield(P0, &[YSHTOLA, HARPER])
            .library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
            .library(P1, &[names::ISLAND, names::ISLAND])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.passes(),
                ME.targets(HARPER),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                ME.passes(),
                ME.targets(HARPER),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                advance_to(2, TurnStep::Upkeep),
                ME.has_cards(Zone::Hand, 2),
                ME.controls(HARPER, 1),
            ]),
    ];

/// The player who takes the extra cards of a combat is the one dealt the damage: Vaan's
/// controller exiles the top card of that player's library.
pub const DAMAGED_PLAYER: &[Scenario] = &[
    Scenario::new("two Rogues' damage exiles one card, which Vaan's controller casts")
        .interaction(&[names::EXILED_BOGGART, names::VENERABLE_MONK])
        .battlefield(
            P0,
            &[
                VAAN,
                names::EXILED_BOGGART,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .library(P1, &[names::VENERABLE_MONK, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VAAN),
            ME.attacks_with(names::EXILED_BOGGART),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, names::VENERABLE_MONK),
            // The Monk, and the ability of casting a spell its caster doesn't own above it.
            stack(2),
            Resolve,
            ME.pt(VAAN, 3, 3),
            ME.pt(names::EXILED_BOGGART, 3, 3),
            Resolve,
            ME.controls(names::VENERABLE_MONK, 1),
            ME.controls(TREASURE, 0),
            THEM.life(16),
        ]),
    Scenario::new("a land can't be cast, so Vaan makes a Treasure")
        .battlefield(P0, &[VAAN])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VAAN),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            THEM.has(Zone::Exile, names::ISLAND, 1),
            ME.controls(TREASURE, 1),
        ]),
];

const VAAN: &str = names::VAAN_STREET_THIEF;
const TREASURE: &str = "Treasure Token";

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GLOVE, ONE_MORE_COMBAT),
    (BALTHIER, CREWED_BY),
    (YSHTOLA, ONE_MORE_END_STEP),
    (VAAN, DAMAGED_PLAYER),
];
