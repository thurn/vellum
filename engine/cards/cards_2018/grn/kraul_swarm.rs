// Generated from the card store by `just card header`: notes go below the end marker.
//! Kraul Swarm {4}{B}
//! Creature — Insect Warrior, 4/1
//!
//! Flying
//! {2}{B}, Discard a creature card: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread d94bbbfb88b0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KraulSwarm
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{B}"),
        &[CostPart::discard(Filter::Types(Types::CREATURE))],
    ))
    .in_graveyard()
    .effect(&return_to_hand(this()))])
    .card();
