// Generated from the card store by `just card header`: notes go below the end marker.
//! Craterclaw Colossus {4}{R}{R}{R}
//! Artifact Creature — Beast Construct, 5/5
//!
//! Haste
//! When this creature enters, creatures you control gain trample and get +X/+0 until end of turn,
//! where X is the number of artifacts you control.
// End of the generated card header.
// Provisional (unread 757052eb31ff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CraterclawColossus
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Fixed(0),
                    PtSigns::Plus,
                ),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
