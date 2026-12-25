// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiteful Visions {2}{B/R}{B/R}
//! Enchantment
//!
//! At the beginning of each player's draw step, that player draws an additional card.
//! Whenever a player draws a card, this enchantment deals 1 damage to that player.
// End of the generated card header.
// Provisional (unread eac7a3db7fde, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpitefulVisions
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::EachPlayer))
            .effect(&draw(that_player(), 1)),
        Ability::triggered(&const { Trigger::draws(each_player()) })
            .effect(&deal_damage_to(that_player(), 1)),
    ])
    .card();
