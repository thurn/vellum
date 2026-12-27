// Generated from the card store by `just card header`: notes go below the end marker.
//! Blazing Torch {1}
//! Artifact — Equipment
//!
//! Equipped creature can't be blocked by Vampires or Zombies.
//! Equipped creature has "{T}, Sacrifice Blazing Torch: Blazing Torch deals 2 damage to any
//! target."
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BlazingTorch
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::AttachedTo,
            BlockedBy::Matching(&Filter::AnyOf(&[
                Filter::Subtype(Subtype::Vampire),
                Filter::Subtype(Subtype::Zombie),
            ])),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .grants(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice_granter(),
    ]))
    .target(&TargetSpec::any_target())
    .effect(&damage_from(
        granter(),
        &Recipients::target(SpecIx::new(0)),
        Amount::Fixed(2),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
