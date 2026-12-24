// Generated from the card store by `just card header`: notes go below the end marker.
//! Seller of Songbirds {2}{W}
//! Creature — Human, 1/2
//!
//! When this creature enters, create a 1/1 white Bird creature token with flying.
// End of the generated card header.
// Provisional (unread e230bb1db702, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Seller of Songbirds
static BIRD: CardDef = Token::BirdToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SellerOfSongbirds
    .abilities(&[when_enters(&create_tokens(you(), &BIRD, 1))])
    .card()
    .creating(&[&BIRD]);
