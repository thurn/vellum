// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrench {W}
//! Artifact — Clue Equipment
//!
//! Equipped creature gets +1/+1 and has vigilance and "{3}, {T}: Tap target creature."
//! {2}, Sacrifice this Equipment: Draw a card.
//! Equip {2}
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Wrench
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
                Modification::grant(0),
            ],
        }),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
        Ability::equip(mana("{2}")),
    ])
    .grants(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
