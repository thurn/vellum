// Generated from the card store by `just card header`: notes go below the end marker.
//! Radiant Lotus {6}
//! Artifact
//!
//! {T}, Sacrifice one or more artifacts: Choose a color. Target player adds three mana of the
//! chosen color for each artifact sacrificed this way. (Activate only as an instant.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Three mana ... for each artifact sacrificed this way".
const THREE_FOR_EACH_SACRIFICED: Amount =
    Amount::Times(3, &Amount::Count(&Objects::Paid(CostAction::Sacrifice)));

pub static CARD: CardDef = Printed::RadiantLotus
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice_at_least(Filter::Types(Types::ARTIFACT), 1),
    ]))
    .target(&TargetSpec::player())
    .effect(&choose_color_and_add_mana(
        target_player(),
        THREE_FOR_EACH_SACRIFICED,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
