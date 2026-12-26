// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctum of Shattered Heights {2}{R}
//! Legendary Enchantment — Shrine
//!
//! {1}, Discard a land card or Shrine card: Sanctum of Shattered Heights deals X damage to target
//! creature or planeswalker, where X is the number of Shrines you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanctumOfShatteredHeights
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::discard(Filter::AnyOf(&[
            Filter::Types(Types::LAND),
            Filter::Subtype(Subtype::Shrine),
        ]))],
    ))
    .where_x()
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::PLANESWALKER),
        ]),
    ))
    .effect(&Effect::DealDamage {
        to: Recipients::Permanents(target()),
        amount: Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Shrine),
            Filter::Whose(&Players::You),
        ]))),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
