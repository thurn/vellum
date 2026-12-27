// Generated from the card store by `just card header`: notes go below the end marker.
//! Pathway Arrows {1}
//! Artifact — Equipment
//!
//! Equipped creature has "{2}, {T}: This creature deals 1 damage to target creature. If a colorless
//! creature is dealt damage this way, tap it."
//! Equip {2}
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COLORLESS_CREATURE: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colorless]);

pub static CARD: CardDef = Printed::PathwayArrows
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(1),
                },
                // "Those" are what was dealt damage.
                if_then(
                    Condition::Is(those(), COLORLESS_CREATURE),
                    &Effect::Tap(Objects::Those),
                ),
            ]))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
