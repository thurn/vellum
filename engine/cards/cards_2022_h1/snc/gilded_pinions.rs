// Generated from the card store by `just card header`: notes go below the end marker.
//! Gilded Pinions {2}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
//! Equipped creature has flying.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft f468434460ac: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::GildedPinions
    .abilities(&[
        when_enters(&create_tokens(you(), &TREASURE, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card()
    .creating(&[&TREASURE]);
