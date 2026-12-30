// Generated from the card store by `just card header`: notes go below the end marker.
//! Flametongue Yearling {R}{R}
//! Creature — Kavu, 2/1
//!
//! Multikicker {2} (You may pay an additional {2} any number of times as you cast this spell.)
//! This creature enters with a +1/+1 counter on it for each time it was kicked.
//! When this creature enters, it deals damage equal to its power to target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlametongueYearling
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Paid(PaidAmount::TimesKicked),
        )),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .casting(&[CastingOption::Multikicker(mana("{2}"))])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
