// Generated from the card store by `just card header`: notes go below the end marker.
//! Decorated Griffin {4}{W}
//! Creature — Griffin, 2/3
//!
//! Flying
//! {1}{W}: Prevent the next 1 combat damage that would be dealt to you this turn.
// End of the generated card header.
// Provisional (unread e416de767ad0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DecoratedGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&prevent_damage(
            Recipients::Players(Players::You),
            Prevention::Next(1),
            None,
            PreventSide::To,
            true,
        )),
    ])
    .card();
