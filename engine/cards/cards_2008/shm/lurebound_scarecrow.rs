// Generated from the card store by `just card header`: notes go below the end marker.
//! Lurebound Scarecrow {3}
//! Artifact Creature — Scarecrow, 4/4
//!
//! As this creature enters, choose a color.
//! When you control no permanents of the chosen color, sacrifice this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LureboundScarecrow
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Chosen(ChosenKind::Color),
                yours(),
            ]))),
            Comparison::Equal,
            Amount::Fixed(0),
        )))
        .effect(&sacrifice(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCARECROW: &str = Card::LureboundScarecrow;

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling of 2008-05-01: "If you control a Lurebound Scarecrow but no color was chosen for
        // it ..., the trigger condition will have an undefined value in it. It'll never trigger, so
        // you won't have to sacrifice the Scarecrow."
        Scenario::new("a copy of Lurebound Scarecrow with no chosen color is not sacrificed")
            .interaction(&[Card::Mirrorweave])
            .battlefield(
                P0,
                &[
                    Prop::GreenCreature,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[SCARECROW, Card::Mirrorweave])
            .actions(&[
                ME.casts(SCARECROW),
                Resolve,
                ME.chooses_color(Colors::GREEN),
                // You control a green creature, so nothing triggers yet.
                stack(0),
                ME.casts(Card::Mirrorweave),
                ME.targets(SCARECROW),
                Resolve,
                stack(1),
                // The green creature is now a colorless copy that chose no color, so the Scarecrow
                // that chose green is the only one whose ability triggers.
                Resolve,
                ME.controls(SCARECROW, 1),
                THEM.controls(SCARECROW, 1),
            ]),
    ];
}
