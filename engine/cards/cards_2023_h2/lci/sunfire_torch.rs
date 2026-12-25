// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunfire Torch {R}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 and has "Whenever this creature attacks, you may sacrifice Sunfire
//! Torch. When you do, this creature deals 2 damage to any target."
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunfireTorch
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0), Modification::grant(0)],
        }),
        Ability::equip(mana("{1}")),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .grants(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
        may(you(), &sacrifice(granter())),
        reflexive(Condition::Did, 2),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
