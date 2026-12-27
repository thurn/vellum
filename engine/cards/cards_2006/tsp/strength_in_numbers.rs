// Generated from the card store by `just card header`: notes go below the end marker.
//! Strength in Numbers {1}{G}
//! Instant
//!
//! Until end of turn, target creature gains trample and gets +X/+X, where X is the number of
//! attacking creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrengthInNumbers
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Attacking,
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Attacking,
                    ]))),
                    PtSigns::Plus,
                ),
            ],
            Duration::EndOfTurn,
        ))])
    .wordings(&[Wording::of(0).with_duration_first().joined(&[Join::And])])
    .card();
