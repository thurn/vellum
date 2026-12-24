// Generated from the card store by `just card header`: notes go below the end marker.
//! Khalni Garden
//! Land
//!
//! This land enters tapped.
//! When this land enters, create a 0/1 green Plant creature token.
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (unread 37c24fff254a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Khalni Garden
static PLANT: CardDef = Token::PlantToken.card();

pub static CARD: CardDef = Printed::KhalniGarden
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&create_tokens(you(), &PLANT, 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
    ])
    .card()
    .creating(&[&PLANT]);
