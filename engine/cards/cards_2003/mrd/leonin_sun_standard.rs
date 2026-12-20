// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonin Sun Standard {2}
//! Artifact
//!
//! {1}{W}: Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 63c29c70e750: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeoninSunStandard
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
