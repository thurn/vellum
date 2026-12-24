// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellkite Igniter {5}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying, haste
//! {1}{R}: This creature gets +X/+0 until end of turn, where X is the number of artifacts you
//! control.
// End of the generated card header.
// Phase draft 94ac313d2b5c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HellkiteIgniter
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{R}")))
        .where_x()
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
