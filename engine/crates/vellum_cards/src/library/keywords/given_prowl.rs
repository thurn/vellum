//! Scenarios for prowl that another card gives a spell, or turns on by giving the spell a creature
//! type.
//!
//! [CR 702.76a](https://yawgatog.com/resources/magic-rules/#R70276a): "“Prowl [cost]” means “You
//! may pay [cost] rather than pay this spell’s mana cost if a player was dealt combat damage this
//! turn by a source that, at the time it dealt that damage, was under your control and had any of
//! this spell’s creature types.”"

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

/// "Dinosaur spells you cast have prowl {2}{R}."
const VELOCIRAPTOR: &str = names::HUNTING_VELOCIRAPTOR;
/// A Dinosaur that costs {4}{R}{R}.
const HUNTERS: &str = names::SUN_CROWNED_HUNTERS;
/// A 2/2 that is every creature type and costs {1}{G}.
const CHANGELING: &str = names::WOODLAND_CHANGELING;
/// A Faerie Rogue with prowl {2}{U}, that draws a card if its prowl cost was paid.
const FAERIE: &str = names::LATCHKEY_FAERIE;
/// It makes its controller's creatures, creature spells and creature cards a chosen type too.
const ADAPTATION: &str = names::ARCANE_ADAPTATION;
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;

/// Casts `card` for the prowl cost it is given.
const fn prowls(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::NONE.with_keyed(0),
    }
}

/// Whether `card` can be cast from the hand now.
const fn castable(card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Hand,
        card,
        available,
    })
}

/// Hunting Velociraptor's "Dinosaur spells you cast have prowl {2}{R}."
pub const GIVEN: &[Scenario] = &[
    Scenario::new("a Dinosaur spell is cast for the prowl another card gives it")
        .interaction(&[HUNTERS])
        .battlefield(
            P0,
            &[
                VELOCIRAPTOR,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[HUNTERS])
        .actions(&[
            castable(HUNTERS, false),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VELOCIRAPTOR),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            prowls(HUNTERS),
            Resolve,
            ME.controls(HUNTERS, 1),
            ME.tapped(names::MOUNTAIN, 3),
        ]),
    // Grizzly Bears share a type with the changeling, which no Dinosaur's spell does.
    Scenario::new("a spell of every creature type is given prowl that any creature type turns on")
        .interaction(&[CHANGELING, HUNTERS])
        .battlefield(
            P0,
            &[
                VELOCIRAPTOR,
                BEARS,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[CHANGELING, HUNTERS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            castable(HUNTERS, false),
            prowls(CHANGELING),
            Resolve,
            ME.controls(CHANGELING, 1),
            ME.tapped(names::MOUNTAIN, 3),
        ]),
    // The damage was dealt while the Velociraptor was there, but nothing gives the spell prowl now.
    Scenario::new("a spell has the prowl another card gives it only while that card is there")
        .interaction(&[HUNTERS, BOLT])
        .battlefield(
            P0,
            &[
                VELOCIRAPTOR,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[HUNTERS, BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VELOCIRAPTOR),
            advance_to(1, TurnStep::PostcombatMain),
            castable(HUNTERS, true),
            ME.casts(BOLT),
            ME.targets(VELOCIRAPTOR),
            Resolve,
            ME.has(Zone::Graveyard, VELOCIRAPTOR, 1),
            castable(HUNTERS, false),
        ]),
];

/// Arcane Adaptation gives a creature type to the attacker, and to the card with prowl in the hand.
pub const TYPE_GIVEN: &[Scenario] =
    &[
        Scenario::new("a creature type that another card gives a spell turns its prowl on")
            .interaction(&[FAERIE])
            .battlefield(
                P0,
                &[
                    BEARS,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .hand(P0, &[ADAPTATION, FAERIE])
            .library(P0, &[names::ISLAND])
            .actions(&[
                advance_to(1, TurnStep::PrecombatMain),
                ME.casts(ADAPTATION),
                Resolve,
                ME.chooses_named("Bear"),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                Action::Cast {
                    player: P0,
                    card: FAERIE,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                ME.controls(FAERIE, 1),
                ME.tapped(names::ISLAND, 6),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
            ]),
    ];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] =
    &[(VELOCIRAPTOR, GIVEN), (ADAPTATION, TYPE_GIVEN)];
