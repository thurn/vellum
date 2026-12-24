// Generated from the card store by `just card header`: notes go below the end marker.
//! Chromanticore {W}{U}{B}{R}{G}
//! Enchantment Creature — Manticore, 4/4
//!
//! Bestow {2}{W}{U}{B}{R}{G} (If you cast this card for its bestow cost, it's an Aura spell with
//! enchant creature. It becomes a creature again if it's not attached.)
//! Flying, first strike, vigilance, trample, lifelink
//! Enchanted creature gets +4/+4 and has flying, first strike, vigilance, trample, and lifelink.
// End of the generated card header.
// Phase draft e447f7f5d2df: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const FACE: Face = Printed::Chromanticore
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::FLYING)
            .union(Keywords::LIFELINK)
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[
            Modification::ModifyPt(4, 4),
            Modification::AddKeywords(
                Keywords::FLYING
                    .union(Keywords::FIRST_STRIKE)
                    .union(Keywords::VIGILANCE)
                    .union(Keywords::TRAMPLE)
                    .union(Keywords::LIFELINK),
            ),
        ],
    })])
    .casting(&[CastingOption::Bestow(mana("{2}{W}{U}{B}{R}{G}"))]);

pub static CARD: CardDef = card(Card::Chromanticore, &[FACE, FACE.bestowed()]);
