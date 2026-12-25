// Generated from the card store by `just card header`: notes go below the end marker.
//! Return the Favor {R}{R}
//! Instant
//!
//! Spree (Choose one or more additional costs.)
//! + {1} — Copy target instant spell, sorcery spell, activated ability, or triggered ability. You
//!   may choose new targets for the copy.
//! + {1} — Change the target of target spell or ability with a single target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReturnTheFavor
    .abilities(&[Ability::modal(&Modal::spree(&[
        // The filter applies to spells only: every activated or triggered ability is legal.
        Mode::new(
            &copy_spell(target()),
            &[TargetSpec::one(
                TargetKind::SpellOrAbility,
                instant_or_sorcery(),
            )],
        )
        .costed(mana("{1}"), None),
        Mode::new(
            &Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChangeTheTarget,
            }),
            &[TargetSpec::spell_or_ability().with_a_single_target()],
        )
        .costed(mana("{1}"), None),
    ]))])
    .card();
