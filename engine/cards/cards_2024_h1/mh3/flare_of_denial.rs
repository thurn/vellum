// Generated from the card store by `just card header`: notes go below the end marker.
//! Flare of Denial {1}{U}{U}
//! Instant
//!
//! You may sacrifice a nontoken blue creature rather than pay this spell's mana cost.
//! Counter target spell.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlareOfDenial
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::sacrifice(Filter::All(&[
            creature(),
            nontoken(),
            Filter::Colors(Colors::BLUE),
        ]))],
    }])
    .card();
