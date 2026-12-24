// Generated from the card store by `just card header`: notes go below the end marker.
//! Pride of the Road {3}{W}
//! Creature — Zombie Cat Warrior, 2/5
//!
//! Vigilance
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! Max speed — At the beginning of combat on your turn, target creature or Vehicle you control
//! gains double strike until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrideOfTheRoad
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::start_your_engines(),
        Ability::max_speed(
            Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
                .target(&TargetSpec::permanent(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Subtype(Subtype::Vehicle),
                    ]),
                    yours(),
                ])))
                .effect(&modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                    Duration::EndOfTurn,
                )),
        ),
    ])
    .card();
