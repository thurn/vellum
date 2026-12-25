// Generated from the card store by `just card header`: notes go below the end marker.
//! Revered Elder {2}{W}
//! Creature — Human Cleric, 1/2
//!
//! {1}: Prevent the next 1 damage that would be dealt to this creature this turn.
// End of the generated card header.
// Provisional (unread 275822f10dde, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReveredElder
    .abilities(&[Ability::activated(Cost::mana(mana("{1}")))
        .effect(&prevent_next_damage(Recipients::Permanents(this()), 1))])
    .card();
