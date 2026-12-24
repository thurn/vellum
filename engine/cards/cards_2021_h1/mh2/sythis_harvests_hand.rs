// Generated from the card store by `just card header`: notes go below the end marker.
//! Sythis, Harvest's Hand {G}{W}
//! Legendary Enchantment Creature — Nymph, 1/2
//!
//! Whenever you cast an enchantment spell, you gain 1 life and draw a card.
// End of the generated card header.
// Provisional (unread c2ad0833c61c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SythisHarvestsHand
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ENCHANTMENT),
    ))
    .effect(&sequence(&[gain_life(you(), 1), draw(you(), 1)]))])
    .card();
