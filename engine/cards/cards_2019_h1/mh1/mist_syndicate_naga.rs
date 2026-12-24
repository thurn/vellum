// Generated from the card store by `just card header`: notes go below the end marker.
//! Mist-Syndicate Naga {2}{U}
//! Creature — Snake Ninja, 3/1
//!
//! Ninjutsu {2}{U} ({2}{U}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! Whenever this creature deals combat damage to a player, create a token that's a copy of this
//! creature.
// End of the generated card header.
// Provisional (unread d496e6e657f5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistSyndicateNaga
    .abilities(&[
        Ability::ninjutsu(mana("{2}{U}")),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&create_copy(you(), this())),
    ])
    .card();
