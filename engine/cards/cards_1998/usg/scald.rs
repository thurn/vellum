// Generated from the card store by `just card header`: notes go below the end marker.
//! Scald {1}{R}
//! Enchantment
//!
//! Whenever a player taps an Island for mana, this enchantment deals 1 damage to that player.
// End of the generated card header.
// Provisional (unread 7c4d5005bc7c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Scald
    .abilities(&[Ability::triggered(&Trigger::tapped_for_mana(
        vellum_card::Subject::A(Filter::Subtype(Subtype::Island)),
        Players::EachPlayer,
    ))
    .effect(&deal_damage_to(that_player(), 1))])
    .card();
