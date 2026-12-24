// Generated from the card store by `just card header`: notes go below the end marker.
//! Conifer Wurm {4}{G}
//! Snow Creature — Wurm, 4/4
//!
//! Trample
//! {3}{G}: This creature gets +X/+X until end of turn, where X is the number of snow permanents you
//! control.
// End of the generated card header.
// Phase draft 45d57985ddf9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConiferWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{G}")))
        .where_x()
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::SNOW),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::SNOW),
                ]))),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
