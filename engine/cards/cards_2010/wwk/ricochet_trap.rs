// Generated from the card store by `just card header`: notes go below the end marker.
//! Ricochet Trap {3}{R}
//! Instant — Trap
//!
//! If an opponent cast a blue spell this turn, you may pay {R} rather than pay this spell's mana
//! cost.
//! Change the target of target spell with a single target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RicochetTrap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell().with_a_single_target())
        .effect(&Effect::OnStack(StackEffect::ChangeTargets {
            of: target(),
            how: TargetChange::ChangeTheTarget,
        }))])
    .casting(&[CastingOption::alternative_if(
        &Condition::CastSpellThisTurn(Players::EachOpponent, &Filter::Colors(Colors::BLUE)),
        mana("{R}"),
        &[],
    )])
    .card();
