// Generated from the card store by `just card header`: notes go below the end marker.
//! Sythis, Harvest's Hand {G}{W}
//! Legendary Enchantment Creature — Nymph, 1/2
//!
//! Whenever you cast an enchantment spell, you gain 1 life and draw a card.
// End of the generated card header.
// Phase draft c2ad0833c61c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SythisHarvestsHand
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ENCHANTMENT),
    ))
    .effect(&sequence(&[gain_life(you(), 1), draw(you(), 1)]))])
    .card();
