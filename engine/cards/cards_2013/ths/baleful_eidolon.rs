// Generated from the card store by `just card header`: notes go below the end marker.
//! Baleful Eidolon {1}{B}
//! Enchantment Creature — Spirit, 1/1
//!
//! Bestow {4}{B} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! Enchanted creature gets +1/+1 and has deathtouch.
// End of the generated card header.
// Phase draft 0365f9a0b06d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const FACE: Face = Printed::BalefulEidolon
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::DEATHTOUCH),
        ],
    })])
    .casting(&[CastingOption::Bestow(mana("{4}{B}"))]);

pub static CARD: CardDef = card(Card::BalefulEidolon, &[FACE, FACE.bestowed()]);
