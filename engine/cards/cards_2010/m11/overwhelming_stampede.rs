// Generated from the card store by `just card header`: notes go below the end marker.
//! Overwhelming Stampede {3}{G}{G}
//! Sorcery
//!
//! Until end of turn, creatures you control gain trample and get +X/+X, where X is the greatest
//! power among creatures you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OverwhelmingStampede
    .abilities(&[Ability::spell().where_x().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::AddKeywords(Keywords::TRAMPLE),
            Modification::pt_by(
                &Amount::Greatest(
                    Stat::Power,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                &Amount::Greatest(
                    Stat::Power,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                PtSigns::Plus,
            ),
        ],
        Duration::EndOfTurn,
    ))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
