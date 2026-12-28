// Generated from the card store by `just card header`: notes go below the end marker.
//! Compulsive Research {2}{U}
//! Sorcery
//!
//! Target player draws three cards. Then that player discards two cards unless they discard a land
//! card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CompulsiveResearch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            draw(target_player(), 3),
            unless(
                &discard(target_player(), 2),
                target_player(),
                Cost::of_parts(&[CostPart::discard(Filter::Types(Types::LAND))]),
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
