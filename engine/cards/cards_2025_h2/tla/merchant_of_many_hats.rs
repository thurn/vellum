// Generated from the card store by `just card header`: notes go below the end marker.
//! Merchant of Many Hats {1}{B}
//! Creature — Human Peasant Ally, 2/2
//!
//! {2}{B}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 6e820bf0f28e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerchantOfManyHats
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{B}")))
        .in_graveyard()
        .effect(&return_to_hand(this()))])
    .card();
