// Generated from the card store by `just card header`: notes go below the end marker.
//! Water Whip {U}{U}
//! Sorcery — Lesson
//!
//! As an additional cost to cast this spell, waterbend {5}. (While paying a waterbend cost, you can
//! tap your artifacts and creatures to help. Each one pays for {1}.)
//! Return up to two target creatures to their owners' hands. Draw two cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaterWhip
    .additional_cost(&[CostPart::OneOf(&[Cost::of(
        ManaCost::generic(5),
        &[CostPart::waterbend(5)],
    )])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[return_to_hand(target()), draw(you(), 2)]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
