// Generated from the card store by `just card header`: notes go below the end marker.
//! Gilded Assault Cart {1}{R}{R}
//! Artifact — Vehicle, 5/1
//!
//! Trample
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
//! Sacrifice two Treasures: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 23ee0c24d343, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GildedAssaultCart
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::crew(2),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(
            Filter::Subtype(Subtype::Treasure),
            2,
        )]))
        .in_graveyard()
        .effect(&return_to_hand(this())),
    ])
    .card();
