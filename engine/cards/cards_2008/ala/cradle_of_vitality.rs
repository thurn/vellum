// Generated from the card store by `just card header`: notes go below the end marker.
//! Cradle of Vitality {3}{W}
//! Enchantment
//!
//! Whenever you gain life, you may pay {1}{W}. If you do, put a +1/+1 counter on target creature
//! for each 1 life you gained.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CradleOfVitality
    .abilities(&[Ability::triggered(&Trigger::YOU_GAIN_LIFE)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            may_pay(you(), mana("{1}{W}")),
            if_then(
                if_you_do(),
                &Effect::AddCounters {
                    objects: target(),
                    kind: CounterKind::PlusOne,
                    count: Amount::Carried,
                },
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
