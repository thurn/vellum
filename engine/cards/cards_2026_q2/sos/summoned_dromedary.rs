// Generated from the card store by `just card header`: notes go below the end marker.
//! Summoned Dromedary {3}{W}
//! Creature — Spirit Camel, 4/3
//!
//! Vigilance
//! {1}{W}: Return this card from your graveyard to your hand. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 4e8c3f680294, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SummonedDromedary
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .as_a_sorcery()
        .in_graveyard()
        .effect(&return_to_hand(this()))])
    .card();
