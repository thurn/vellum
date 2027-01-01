// Generated from the card store by `just card header`: notes go below the end marker.
//! Windswift Slice {2}{G}
//! Instant
//!
//! Target creature you control deals damage equal to its power to target creature you don't
//! control. Create a number of 1/1 green Elf Warrior creature tokens equal to the amount of excess
//! damage dealt this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static CARD: CardDef = Printed::WindswiftSlice
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&yours()),
            ])),
        ])
        .effect(&sequence(&[
            Effect::Damage(DamageInstruction::DealDamageFrom {
                from: target(),
                to: &Recipients::Permanents(nth_target(1)),
                amount: Amount::Power(target()),
            }),
            create_tokens_arriving(
                you(),
                &ELF_WARRIOR,
                Amount::ExcessDamage(nth_target(1)),
                Arrival::NONE,
            ),
        ]))])
    .card()
    .creating(&[&ELF_WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
