// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawnhart Wardens {1}{G}{W}
//! Creature — Human Warlock, 3/3
//!
//! Vigilance
//! Coven — At the beginning of combat on your turn, if you control three or more creatures with
//! different powers, creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 7f242aa6a4aa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawnhartWardens
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Distinct(
                    Quality::Power,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .coven()
            .effect(&modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
