// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystal Chimes {3}
//! Artifact
//!
//! {3}, {T}, Sacrifice this artifact: Return all enchantment cards from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (unread 03a643e9c14d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrystalChimes
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &return_to_hand(cards_in(
                Zone::Graveyard,
                &you(),
                Filter::Types(Types::ENCHANTMENT),
            )),
        ),
    ])
    .card();
