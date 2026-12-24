// Generated from the card store by `just card header`: notes go below the end marker.
//! Ninja of the Deep Hours {3}{U}
//! Creature — Human Ninja, 2/2
//!
//! Ninjutsu {1}{U} ({1}{U}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! Whenever this creature deals combat damage to a player, you may draw a card.
// End of the generated card header.
// Provisional (unread 90600743278f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NinjaOfTheDeepHours
    .abilities(&[
        Ability::ninjutsu(mana("{1}{U}")),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();
