// Generated from the card store by `just card header`: notes go below the end marker.
//! Kilnmouth Dragon {5}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Amplify 3 (As this creature enters, put three +1/+1 counters on it for each Dragon card you
//! reveal in your hand.)
//! Flying
//! {T}: This creature deals damage equal to the number of +1/+1 counters on it to any target.
// End of the generated card header.
// Provisional (unread 4f71c08896a0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::KilnmouthDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::amplify(3),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Counters(Objects::This, CounterKind::PlusOne),
            }),
    ])
    .card();
