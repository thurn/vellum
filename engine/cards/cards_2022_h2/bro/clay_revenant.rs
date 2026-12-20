// Generated from the card store by `just card header`: notes go below the end marker.
//! Clay Revenant {1}
//! Artifact Creature — Golem, 1/2
//!
//! This creature enters tapped.
//! {2}{B}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 92b1144d3ca5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClayRevenant
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::mana(mana("{2}{B}")))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();
