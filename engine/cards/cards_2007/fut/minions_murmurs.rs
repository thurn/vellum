// Generated from the card store by `just card header`: notes go below the end marker.
//! Minions' Murmurs {2}{B}{B}
//! Sorcery
//!
//! You draw X cards and you lose X life, where X is the number of creatures you control.
// End of the generated card header.
// Provisional (unread 063f4026db2b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinionsMurmurs
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        },
        Effect::LoseLife {
            player: you(),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        },
    ]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
