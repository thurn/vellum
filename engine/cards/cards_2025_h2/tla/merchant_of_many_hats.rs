// Generated from the card store by `just card header`: notes go below the end marker.
//! Merchant of Many Hats {1}{B}
//! Creature — Human Peasant Ally, 2/2
//!
//! {2}{B}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 6e820bf0f28e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerchantOfManyHats
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{B}")))
        .in_graveyard()
        .effect(&return_to_hand(this()))])
    .card();
