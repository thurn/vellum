// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellkite Punisher {5}{R}{R}
//! Creature — Dragon, 6/6
//!
//! Flying
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 55e16f97a517, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HellkitePunisher
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
