// Generated from the card store by `just card header`: notes go below the end marker.
//! Bower Passage {1}{G}
//! Enchantment
//!
//! Creatures with flying can't block creatures you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BowerPassage
    .abilities(&[Ability::rule_change(&blocked_by(
        permanents(creature_you_control()),
        BlockedBy::Matching(&Filter::Keywords(Keywords::FLYING)),
    ))])
    .card();
