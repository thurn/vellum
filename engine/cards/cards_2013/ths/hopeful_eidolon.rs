// Generated from the card store by `just card header`: notes go below the end marker.
//! Hopeful Eidolon {W}
//! Enchantment Creature — Spirit, 1/1
//!
//! Bestow {3}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! Enchanted creature gets +1/+1 and has lifelink.
// End of the generated card header.
// Phase draft 6ead0abcc6e7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const FACE: Face = Printed::HopefulEidolon
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::LIFELINK),
        ],
    })])
    .casting(&[CastingOption::Bestow(mana("{3}{W}"))]);

pub static CARD: CardDef = card(Card::HopefulEidolon, &[FACE, FACE.bestowed()]);
