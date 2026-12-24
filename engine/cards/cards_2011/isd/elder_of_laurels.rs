// Generated from the card store by `just card header`: notes go below the end marker.
//! Elder of Laurels {2}{G}
//! Creature — Human Advisor, 2/3
//!
//! {3}{G}: Target creature gets +X/+X until end of turn, where X is the number of creatures you
//! control.
// End of the generated card header.
// Phase draft 6c3f56053b1b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElderOfLaurels
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{G}")))
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
