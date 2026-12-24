// Generated from the card store by `just card header`: notes go below the end marker.
//! Water Tribe Captain {2}{W}
//! Creature — Human Soldier Ally, 3/3
//!
//! {5}: Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread ac74899c5ca9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaterTribeCaptain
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
