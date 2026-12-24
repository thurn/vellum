// Generated from the card store by `just card header`: notes go below the end marker.
//! Jazal Goldmane {2}{W}{W}
//! Legendary Creature — Cat Warrior, 4/4
//!
//! First strike (This creature deals combat damage before creatures without first strike.)
//! {3}{W}{W}: Attacking creatures you control get +X/+X until end of turn, where X is the number of
//! attacking creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JazalGoldmane
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{W}{W}")))
        .where_x()
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Attacking,
            ])),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                ]))),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
