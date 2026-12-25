// Generated from the card store by `just card header`: notes go below the end marker.
//! Torch the Tower {R}
//! Instant
//!
//! Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
//! Torch the Tower deals 2 damage to target creature or planeswalker. If this spell was bargained,
//! instead it deals 3 damage to that permanent and you scry 1.
//! If a permanent dealt damage by Torch the Tower would die this turn, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const fn damage(amount: u8) -> Effect {
    Effect::DealDamage {
        to: Recipients::Permanents(target()),
        amount: Amount::Fixed(amount as _),
    }
}

pub static CARD: CardDef = Printed::TorchTheTower
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(
            Types::CREATURE.union(Types::PLANESWALKER),
        )))
        .effect(&sequence(&[
            if_else(
                Condition::Paid(CastingKind::Bargain),
                &const { damage(3) },
                &const { damage(2) },
            ),
            // After the damage, so that "those" is the permanent that was dealt it, and before
            // the scry, which would be the instruction before.
            exile_instead_if_dies_this_turn(those()),
            if_then(Condition::Paid(CastingKind::Bargain), &scry(you(), 1)),
        ]))])
    .casting(&[CastingOption::Bargain])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
