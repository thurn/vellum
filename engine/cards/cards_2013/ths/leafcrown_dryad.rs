// Generated from the card store by `just card header`: notes go below the end marker.
//! Leafcrown Dryad {1}{G}
//! Enchantment Creature — Nymph Dryad, 2/2
//!
//! Bestow {3}{G} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Reach
//! Enchanted creature gets +2/+2 and has reach.
// End of the generated card header.
// Phase draft c9ddc25340ad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const FACE: Face = Printed::LeafcrownDryad
    .keywords(Keywords::REACH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::REACH),
        ],
    })])
    .casting(&[CastingOption::Bestow(mana("{3}{G}"))]);

pub static CARD: CardDef = card(Card::LeafcrownDryad, &[FACE, FACE.bestowed()]);
