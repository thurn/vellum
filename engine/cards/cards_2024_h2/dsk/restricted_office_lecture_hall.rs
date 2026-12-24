// Generated from the card store by `just card header`: notes go below the end marker.
//! Restricted Office {2}{W}{W}
//! Enchantment — Room
//!
//! When you unlock this door, destroy all creatures with power 3 or greater.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Lecture Hall {5}{U}{U}
//! Enchantment — Room
//!
//! Other permanents you control have hexproof.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = room(&doors(
    Card::RestrictedOfficeLectureHall,
    &halves(
        Printed::RestrictedOffice.abilities(&[when_unlocked(&destroy(permanents(Filter::All(
            &[creature(), power_at_least(3)],
        ))))]),
        Printed::LectureHall.abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(yours())),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        })]),
    ),
));
