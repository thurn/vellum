// Generated from the card store by `just card header`: notes go below the end marker.
//! Batroc the Leaper {1}{R}
//! Legendary Creature — Human Villain, 2/2
//!
//! Multikicker {2} (You may pay an additional {2} any number of times as you cast this spell.)
//! Batroc enters with a +1/+1 counter on him for each time he was kicked.
//! When Batroc enters, he deals damage equal to his power to each of up to X targets, where X is
//! the number of times he was kicked.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BatrocTheLeaper
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Paid(PaidAmount::TimesKicked),
        )),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_amount(
                &Amount::Paid(PaidAmount::TimesKicked),
                TargetKind::PermanentOrPlayer,
                TargetSpec::any_target().filter,
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::target(vellum_card::SpecIx::new(0)),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .casting(&[CastingOption::Multikicker(mana("{2}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
