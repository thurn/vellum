// Generated from the card store by `just card header`: notes go below the end marker.
//! Gilded Pinions {2}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
//! Equipped creature has flying.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread f468434460ac, rulings, ui): `just set debt` says what is left to settle.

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
