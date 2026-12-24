// Generated from the card store by `just card header`: notes go below the end marker.
//! Cauldron Familiar {B}
//! Creature — Cat, 1/1
//!
//! When this creature enters, each opponent loses 1 life and you gain 1 life.
//! Sacrifice a Food: Return this card from your graveyard to the battlefield.
// End of the generated card header.
// Phase draft 31608cac6ab2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CauldronFamiliar
    .abilities(&[
        when_enters(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Food,
        ))]))
        .in_graveyard()
        .effect(&return_to_battlefield(this())),
    ])
    .card();
