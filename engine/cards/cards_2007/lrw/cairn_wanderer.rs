// Generated from the card store by `just card header`: notes go below the end marker.
//! Cairn Wanderer {4}{B}
//! Creature — Shapeshifter, 4/4
//!
//! Changeling (This card is every creature type.)
//! As long as a creature card with flying is in a graveyard, this creature has flying. The same is
//! true for fear, first strike, double strike, deathtouch, haste, landwalk, lifelink, protection,
//! reach, trample, shroud, and vigilance.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const IN_GRAVEYARDS: LentFrom = LentFrom::Graveyards(creature());

/// The keywords it names besides protection, which is borrowed with its qualities.
const NAMED: Keywords = Keywords::FLYING
    .union(Keywords::FEAR)
    .union(Keywords::FIRST_STRIKE)
    .union(Keywords::DOUBLE_STRIKE)
    .union(Keywords::DEATHTOUCH)
    .union(Keywords::HASTE)
    .union(Keywords::ANY_LANDWALK)
    .union(Keywords::LIFELINK)
    .union(Keywords::REACH)
    .union(Keywords::TRAMPLE)
    .union(Keywords::SHROUD)
    .union(Keywords::VIGILANCE);

pub static CARD: CardDef = Printed::CairnWanderer
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[
            Modification::BorrowKeywords {
                keywords: NAMED,
                from: &IN_GRAVEYARDS,
            },
            Modification::BorrowProtection(&IN_GRAVEYARDS),
        ],
    })])
    .card();
