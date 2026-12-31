// Generated from the card store by `just card header`: notes go below the end marker.
//! Chariot of the Sun {3}
//! Artifact
//!
//! {2}, {T}: Until end of turn, target creature you control gains flying and has base toughness 1.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChariotOfTheSun
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::SetBaseToughness(&Amount::Fixed(1)),
                ],
                Duration::EndOfTurn,
            ))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
