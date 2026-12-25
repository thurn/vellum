// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle of Wolf 359 {3}{B}{B}
//! Sorcery
//!
//! All nonartifact creatures get -X/-X until end of turn, where X is the number of artifact
//! creatures you control.
// End of the generated card header.
// Provisional (unread 2da55277f80d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattleOfWolf359
    .abilities(&[Ability::spell().where_x().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Types(Types::ARTIFACT)),
        ])),
        &[Modification::minus_pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
