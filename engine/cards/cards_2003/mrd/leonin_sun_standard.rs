// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonin Sun Standard {2}
//! Artifact
//!
//! {1}{W}: Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 63c29c70e750, rulings, ui): `just set debt` says what is left to settle.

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
