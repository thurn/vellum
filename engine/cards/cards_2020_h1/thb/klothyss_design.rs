// Generated from the card store by `just card header`: notes go below the end marker.
//! Klothys's Design {5}{G}
//! Sorcery
//!
//! Creatures you control get +X/+X until end of turn, where X is your devotion to green. (Each {G}
//! in the mana costs of permanents you control counts toward your devotion to green.)
// End of the generated card header.
// Provisional (unread 81ef542f7a2b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KlothyssDesign
    .abilities(&[Ability::spell().where_x().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::plus_pt_by(
            &Amount::Devotion {
                players: Players::You,
                colors: Colors::GREEN,
            },
            &Amount::Devotion {
                players: Players::You,
                colors: Colors::GREEN,
            },
        )],
        Duration::EndOfTurn,
    ))])
    .card();
