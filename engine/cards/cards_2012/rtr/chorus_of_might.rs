// Generated from the card store by `just card header`: notes go below the end marker.
//! Chorus of Might {3}{G}
//! Instant
//!
//! Until end of turn, target creature gets +1/+1 for each creature you control and gains trample.
// End of the generated card header.
// Provisional (unread a6bea696385a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChorusOfMight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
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
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
