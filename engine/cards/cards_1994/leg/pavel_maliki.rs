// Generated from the card store by `just card header`: notes go below the end marker.
//! Pavel Maliki {4}{B}{R}
//! Legendary Creature — Human, 5/3
//!
//! {B}{R}: Pavel Maliki gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 243bda55364a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PavelMaliki
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
