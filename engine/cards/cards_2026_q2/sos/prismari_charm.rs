// Generated from the card store by `just card header`: notes go below the end marker.
//! Prismari Charm {U}{R}
//! Instant
//!
//! Choose one —
//! • Surveil 2, then draw a card.
//! • Prismari Charm deals 1 damage to each of one or two targets.
//! • Return target nonland permanent to its owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrismariCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&sequence(&[surveil(you(), 2), draw(you(), 1)]), &[]),
        Mode::new(
            &deal_damage_to_any_target(1),
            &[TargetSpec::any_target().range(1, 2)],
        ),
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            )],
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
