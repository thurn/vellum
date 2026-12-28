// Generated from the card store by `just card header`: notes go below the end marker.
//! Shade's Breath {1}{B}
//! Instant
//!
//! Until end of turn, each creature you control becomes a black Shade and gains "{B}: This creature
//! gets +1/+1 until end of turn."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadesBreath
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::SetColors(Colors::BLACK),
            Modification::SetSubtype(Subtype::Shade),
            Modification::grant(0),
        ],
        Duration::EndOfTurn,
    ))])
    .grants(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
