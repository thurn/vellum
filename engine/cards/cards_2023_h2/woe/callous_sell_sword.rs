// Generated from the card store by `just card header`: notes go below the end marker.
//! Callous Sell-Sword {1}{B}
//! Creature — Human Soldier, 2/2
//!
//! This creature enters with a +1/+1 counter on it for each creature that died under your control
//! this turn.
//!
//! Burn Together {R}
//! Sorcery — Adventure
//!
//! Target creature you control deals damage equal to its power to any other target. Then sacrifice
//! it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = card_with_shape(
    Card::CallousSellSword,
    PrintedShape::CallousSellSword,
    &[
        Printed::CallousSellSword.abilities(&[Ability::replacing(
            &Replacement::enters_with_counters(
                CounterKind::PlusOne,
                &Amount::Tally(Players::You, Tally::CreaturesDied, Span::ThisTurn),
            ),
        )]),
        Printed::BurnTogether.abilities(&[Ability::spell()
            .targeting(&[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::any_target().distinct(),
            ])
            .effect(&sequence(&[
                Effect::Damage(DamageInstruction::DealDamageFrom {
                    from: target(),
                    to: &Recipients::target(SpecIx::new(1)),
                    amount: Amount::Power(target()),
                }),
                sacrifice(target()),
            ]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
