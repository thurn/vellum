// Generated from the card store by `just card header`: notes go below the end marker.
//! Vesuvan Shapeshifter {3}{U}{U}
//! Creature — Shapeshifter, 0/0
//!
//! As this creature enters or is turned face up, you may choose another creature on the
//! battlefield. If you do, until this creature is turned face down, it becomes a copy of that
//! creature, except it has "At the beginning of your upkeep, you may turn this creature face down."
//! Morph {1}{U}
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VesuvanShapeshifter
    .abilities(&[
        Ability::replacing(&Replacement::become_copy_as_enters(
            &Filter::Types(Types::CREATURE),
            Some(ExceptIx::new(0)),
            Duration::UntilTurnedFaceDown,
        )),
        Ability::replacing(&Replacement::turned_face_up_as_copy(
            &Filter::Types(Types::CREATURE),
            Some(ExceptIx::new(0)),
        ))
        .in_paragraph_before(),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &turn_face_down(this()))),
    ])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{1}{U}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHAPESHIFTER: &str = Card::VesuvanShapeshifter;
    const ANGEL: &str = Card::SerraAngel;
    const CLONE: &str = Card::Clone;
    const ANTHEM: &str = Card::GloriousAnthem;
    const ENTITY: &str = Card::AquamorphEntity;
    const ISLAND: &str = Card::Island;

    const fn setup(name: &'static str) -> Scenario {
        Scenario::new(name)
            .library(P0, &[ISLAND; 3])
            .library(P1, &[ISLAND; 3])
    }

    pub const SCENARIOS: &[Scenario] = &[
        setup("Vesuvan Shapeshifter enters as a copy, turns face down and copies again")
            .hand(P0, &[SHAPESHIFTER])
            .battlefield(P0, &[ISLAND; 7])
            .battlefield(P1, &[ANGEL])
            .actions(&[
                ME.casts(SHAPESHIFTER),
                Resolve,
                ME.picks_up_to(ANGEL),
                ME.controls(ANGEL, 1),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.face_down(SHAPESHIFTER, 1),
                ME.controls(ANGEL, 0),
                Action::TurnFaceUp {
                    player: P0,
                    card: SHAPESHIFTER,
                },
                ME.picks_up_to(ANGEL),
                ME.controls(ANGEL, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(4, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(5, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.controls(ANGEL, 0),
                ME.face_down(SHAPESHIFTER, 1),
            ]),
        setup("Vesuvan Shapeshifter cast face down copies as it turns face up")
            .hand(P0, &[SHAPESHIFTER])
            .battlefield(P0, &[ISLAND; 5])
            .battlefield(P1, &[ANGEL])
            .actions(&[
                ME.casts_face(SHAPESHIFTER, FaceIx::DOWN),
                Resolve,
                ME.pt(SHAPESHIFTER, 2, 2),
                Action::TurnFaceUp {
                    player: P0,
                    card: SHAPESHIFTER,
                },
                ME.picks_up_to(ANGEL),
                ME.controls(ANGEL, 1),
            ]),
        setup("Vesuvan Shapeshifter that copies nothing is a 0/0 and dies")
            .hand(P0, &[SHAPESHIFTER])
            .battlefield(P0, &[ISLAND; 5])
            .battlefield(P1, &[ANGEL])
            .actions(&[
                ME.casts(SHAPESHIFTER),
                Resolve,
                ME.done_picking(),
                ME.has(Zone::Graveyard, SHAPESHIFTER, 1),
            ]),
        setup(
            "Vesuvan Shapeshifter takes the form an Aquamorph Entity it copies is turned up with",
        )
        .interaction(&[ENTITY])
        .hand(P0, &[SHAPESHIFTER])
        .battlefield(P0, &[ISLAND; 5])
        // A counter keeps the */* alive with no form chosen.
        .permanents(
            P1,
            &[Permanent::new(ENTITY).counters(CounterKind::PlusOne, 1)],
        )
        .actions(&[
            ME.casts_face(SHAPESHIFTER, FaceIx::DOWN),
            Resolve,
            Action::TurnFaceUp {
                player: P0,
                card: SHAPESHIFTER,
            },
            ME.picks_up_to(ENTITY),
            ME.chooses_form(1),
            ME.controls(ENTITY, 1),
            ME.pt(ENTITY, 1, 5),
        ]),
        setup(
            "Clone copying a Vesuvan Shapeshifter then Serra Angel stays a Vesuvan Shapeshifter when turned face down",
        )
        .interaction(&[CLONE, ANTHEM])
        .hand(P0, &[CLONE])
        .battlefield(P0, &[SHAPESHIFTER, ANTHEM, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[ANGEL])
        .actions(&[
            ME.casts(CLONE),
            Resolve,
            ME.picks_up_to(SHAPESHIFTER),
            ME.picks_up_to(ANGEL),
            ME.controls(ANGEL, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.yes(),
            ME.controls(ANGEL, 0),
            ME.face_down(CLONE, 1),
            Action::TurnFaceUp {
                player: P0,
                card: CLONE,
            },
            ME.done_picking(),
            ME.controls(SHAPESHIFTER, 2),
        ]),
    ];
}
