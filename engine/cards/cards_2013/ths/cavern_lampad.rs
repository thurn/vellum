// Generated from the card store by `just card header`: notes go below the end marker.
//! Cavern Lampad {3}{B}
//! Enchantment Creature — Nymph, 2/2
//!
//! Bestow {5}{B} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that
//! share a color with it.)
//! Enchanted creature gets +2/+2 and has intimidate.
// End of the generated card header.
// Phase draft 6dc5a8657bc7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const FACE: Face = Printed::CavernLampad
    .keywords(Keywords::INTIMIDATE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::INTIMIDATE),
        ],
    })])
    .casting(&[CastingOption::Bestow(mana("{5}{B}"))]);

pub static CARD: CardDef = card(Card::CavernLampad, &[FACE, FACE.bestowed()]);
