// Generated from the card store by `just card header`: notes go below the end marker.
//! Purphoros's Emissary {3}{R}
//! Enchantment Creature — Ox, 3/3
//!
//! Bestow {6}{R} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Enchanted creature gets +3/+3 and has menace.
// End of the generated card header.
// Provisional (unread fc9dbbe744da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::PurphorossEmissary
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[
            Modification::ModifyPt(3, 3),
            Modification::AddKeywords(Keywords::MENACE),
        ],
    })])
    .casting(&[CastingOption::Bestow(mana("{6}{R}"))]);

pub static CARD: CardDef = card(Card::PurphorossEmissary, &[FACE, FACE.bestowed()]);
