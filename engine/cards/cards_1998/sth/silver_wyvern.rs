// Generated from the card store by `just card header`: notes go below the end marker.
//! Silver Wyvern {3}{U}{U}
//! Creature — Drake, 4/3
//!
//! Flying
//! {U}: Change the target of target spell or ability that targets only this creature. The new
//! target must be a creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverWyvern
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{U}")))
        .target(&TargetSpec::one(
            TargetKind::SpellOrAbility,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::This),
                only: true,
            },
        ))
        .effect(&Effect::OnStack(StackEffect::ChangeTargets {
            of: target(),
            how: TargetChange::ChangeSingleTargetToAnotherCreature {
                must_target_this: true,
            },
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
