// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghostblade Eidolon {2}{W}
//! Enchantment Creature — Spirit, 1/1
//!
//! Bestow {5}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Double strike (This creature deals both first-strike and regular combat damage.)
//! Enchanted creature gets +1/+1 and has double strike.
// End of the generated card header.
// Provisional (unread dfa755730fb2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::GhostbladeEidolon
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
        ],
    })])
    .casting(&[CastingOption::Bestow(mana("{5}{W}"))]);

pub static CARD: CardDef = card(Card::GhostbladeEidolon, &[FACE, FACE.bestowed()]);
