// Generated from the card store by `just card header`: notes go below the end marker.
//! Hot Dog Cart {3}
//! Artifact
//!
//! When this artifact enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft acb552d34202: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::HotDogCart
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card()
    .creating(&[&FOOD]);
