// Generated from the card store by `just card header`: notes go below the end marker.
//! Halo Scarab {2}
//! Artifact Creature — Insect, 2/1
//!
//! {2}, Exile this card from your graveyard: Create a Treasure token. (It's an artifact with "{T},
//! Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 674786b884de, rulings, ui): `just set debt` says what is left to settle.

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
