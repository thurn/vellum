// Generated from the card store by `just card header`: notes go below the end marker.
//! Marath, Will of the Wild {R}{G}{W}
//! Legendary Creature — Elemental Beast, 0/0
//!
//! Marath enters with a number of +1/+1 counters on it equal to the amount of mana spent to cast
//! it.
//! {X}, Remove X +1/+1 counters from Marath: Choose one —
//! • Put X +1/+1 counters on target creature. X can't be 0.
//! • Marath deals X damage to any target. X can't be 0.
//! • Create an X/X green Elemental creature token. X can't be 0.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Seed Guardian
use vellum_card::{SizedTokens, SpecIx};

static ELEMENTAL: CardDef = Token::ElementalTokenG
    .abilities(&[Ability::sized_by_x()])
    .card();
static SIZED_ELEMENTAL: SizedTokens = SizedTokens {
    player: you(),
    token: &ELEMENTAL,
    count: Amount::Fixed(1),
    size: Amount::X,
};

pub static CARD: CardDef = Printed::MarathWillOfTheWild
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Paid(PaidAmount::ManaSpent(Objects::This)),
        )),
        Ability::activated_modal(
            Cost::of(mana("{X}"), &[CostPart::remove_x(CounterKind::PlusOne)]),
            &Modal::choose_one(&[
                Mode::new(
                    &Effect::AddCounters {
                        objects: target(),
                        kind: CounterKind::PlusOne,
                        count: Amount::X,
                    },
                    &[TargetSpec::permanent(Filter::Types(Types::CREATURE))],
                ),
                Mode::new(
                    &Effect::DealDamage {
                        to: Recipients::target(SpecIx::new(0)),
                        amount: Amount::X,
                    },
                    &[TargetSpec::any_target()],
                ),
                Mode::new(&Effect::CreateSizedTokens(&SIZED_ELEMENTAL), &[]),
            ]),
        )
        .x_not_zero(),
    ])
    .card()
    .creating(&[&ELEMENTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
