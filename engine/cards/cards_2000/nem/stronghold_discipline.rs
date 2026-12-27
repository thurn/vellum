// Generated from the card store by `just card header`: notes go below the end marker.
//! Stronghold Discipline {2}{B}{B}
//! Sorcery
//!
//! Each player loses 1 life for each creature they control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrongholdDiscipline
    .abilities(&[Ability::spell().effect(&for_each_player(
        each_player(),
        &Effect::LoseLife {
            player: that_player(),
            amount: Amount::Times(
                1,
                &Amount::Count(&permanents_controlled_by(
                    &Players::ThatPlayer,
                    Filter::Types(Types::CREATURE),
                )),
            ),
        },
    ))])
    .card();
