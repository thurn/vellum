// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunscour {5}{W}{W}
//! Sorcery
//!
//! You may exile two white cards from your hand rather than pay this spell's mana cost.
//! Destroy all creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sunscour
    .abilities(&[Ability::spell().effect(&destroy(permanents(creature())))])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::exile(
            2,
            Zone::Hand,
            Filter::Colors(Colors::WHITE),
        )],
    }])
    .card();
