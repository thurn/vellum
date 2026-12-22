// Generated from the card store by `just card header`: notes go below the end marker.
//! Halo Scarab {2}
//! Artifact Creature — Insect, 2/1
//!
//! {2}, Exile this card from your graveyard: Create a Treasure token. (It's an artifact with "{T},
//! Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Phase draft 674786b884de: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::HaloScarab
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::This(CostAction::Exile)]))
            .in_graveyard()
            .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&TREASURE]);
