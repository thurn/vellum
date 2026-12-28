// Generated from the card store by `just card header`: notes go below the end marker.
//! Test of Priorities {1}{U}
//! Instant
//!
//! Choose one —
//! • Power to Engines — Surveil 2, then draw a card.
//! • Power to Life Support — Exile target creature you control. Return that card to the battlefield
//! under its owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TestOfPriorities
    .abilities(&[
        Ability::modal(&Modal::choose_one(&[
            Mode::new(&sequence(&[surveil(you(), 2), draw(you(), 1)]), &[])
                .costed(ManaCost::NONE, Some("Power to Engines")),
            Mode::new(
                &sequence(&[exile(target()), delay_with(1, those())]),
                &[TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))],
            )
            .costed(ManaCost::NONE, Some("Power to Life Support")),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
