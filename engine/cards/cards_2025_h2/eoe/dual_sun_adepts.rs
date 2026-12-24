// Generated from the card store by `just card header`: notes go below the end marker.
//! Dual-Sun Adepts {2}{W}
//! Creature — Human Soldier, 2/2
//!
//! Double strike
//! {5}: Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 96350a483e06, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DualSunAdepts
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{5}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
