// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonshaker Cavalry {5}{W}{W}{W}
//! Creature — Spirit Knight, 6/6
//!
//! Flying
//! When this creature enters, creatures you control gain flying and get +X/+X until end of turn,
//! where X is the number of creatures you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonshakerCavalry
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::AddKeywords(Keywords::FLYING),
                Modification::pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]))),
                    PtSigns::Plus,
                ),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
