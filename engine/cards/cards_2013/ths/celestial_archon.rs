// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestial Archon {3}{W}{W}
//! Enchantment Creature — Archon, 4/4
//!
//! Bestow {5}{W}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Flying, first strike
//! Enchanted creature gets +4/+4 and has flying and first strike.
// End of the generated card header.
// Provisional (unread b5ce02e1fad3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::CelestialArchon
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[
            Modification::ModifyPt(4, 4),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::FIRST_STRIKE)),
        ],
    })])
    .casting(&[CastingOption::Bestow(mana("{5}{W}{W}"))]);

pub static CARD: CardDef = card(Card::CelestialArchon, &[FACE, FACE.bestowed()]);
