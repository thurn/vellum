// Generated from the card store by `just card header`: notes go below the end marker.
//! Maelstrom Djinn {7}{U}
//! Creature — Djinn, 5/6
//!
//! Flying
//! Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, put two time counters on it and it gains vanishing. (At
//! the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice
//! it.)
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaelstromDjinn
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&sequence(&[
            add_counters(this(), CounterKind::Time, 2),
            modify(
                this(),
                &[Modification::grant(0), Modification::grant(1)],
                Duration::Indefinite,
            ),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(2, Reference::It)])])
    .grants(&[Ability::vanishing_upkeep(), Ability::vanishing_sacrifice()])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{U}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DJINN: &str = Card::MaelstromDjinn;
    const ISLAND: &str = Card::Island;
    const TURN_UP: Action = Action::TurnFaceUp {
        player: P0,
        card: DJINN,
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Maelstrom Djinn turned face up gains vanishing and is sacrificed")
            .hand(P0, &[DJINN])
            .battlefield(P0, &[ISLAND; 6])
            .library(P0, &[ISLAND; 4])
            .library(P1, &[ISLAND; 4])
            .actions(&[
                ME.casts_face(DJINN, FaceIx::DOWN),
                Resolve,
                TURN_UP,
                ME.counters(DJINN, CounterKind::Time, 0),
                Resolve,
                ME.counters(DJINN, CounterKind::Time, 2),
                advance_to(3, TurnStep::Upkeep),
                stack(1),
                Resolve,
                ME.counters(DJINN, CounterKind::Time, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(5, TurnStep::Upkeep),
                stack(1),
                Resolve,
                ME.controls(DJINN, 1),
                stack(1),
                Resolve,
                ME.has(Zone::Graveyard, DJINN, 1),
            ]),
        // Vanishing isn't part of what turning face down changes, and each time the Djinn is
        // turned face up it gains another. See CR 702.63c: "If a permanent has multiple
        // instances of vanishing, each works separately."
        Scenario::new(
            "Maelstrom Djinn keeps vanishing face down and gains a second when turned up again",
        )
        .interaction(&[Card::Ixidron])
        .hand(P0, &[DJINN])
        .battlefield(P0, &[ISLAND; 6])
        .library(P0, &[ISLAND; 6])
        .hand(P1, &[Card::Ixidron])
        .battlefield(P1, &[ISLAND; 5])
        .library(P1, &[ISLAND; 6])
        .actions(&[
            ME.casts_face(DJINN, FaceIx::DOWN),
            Resolve,
            TURN_UP,
            Resolve,
            ME.counters(DJINN, CounterKind::Time, 2),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(Card::Ixidron),
            Resolve,
            ME.face_down(DJINN, 1),
            advance_to(3, TurnStep::Upkeep),
            stack(1),
            Resolve,
            ME.counters(DJINN, CounterKind::Time, 1),
            TURN_UP,
            Resolve,
            ME.counters(DJINN, CounterKind::Time, 3),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(5, TurnStep::Upkeep),
            stack(2),
            Resolve,
            Resolve,
            ME.counters(DJINN, CounterKind::Time, 1),
            ME.controls(DJINN, 1),
        ]),
    ];
}
