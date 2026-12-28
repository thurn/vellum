// Generated from the card store by `just card header`: notes go below the end marker.
//! Solar Tide {4}{W}{W}
//! Sorcery
//!
//! Choose one —
//! • Destroy all creatures with power 2 or less.
//! • Destroy all creatures with power 3 or greater.
//! Entwine—Sacrifice two lands. (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SolarTide
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(permanents(Filter::All(&[creature(), power_at_most(2)]))),
            &[],
        ),
        Mode::new(
            &destroy(permanents(Filter::All(&[creature(), power_at_least(3)]))),
            &[],
        ),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{0}"),
        parts: &[CostPart::sacrifice_n(Filter::Types(Types::LAND), 2)],
    }])
    .card();
