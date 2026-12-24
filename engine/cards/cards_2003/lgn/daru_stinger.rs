// Generated from the card store by `just card header`: notes go below the end marker.
//! Daru Stinger {3}{W}
//! Creature — Soldier, 1/1
//!
//! Amplify 1 (As this creature enters, put a +1/+1 counter on it for each Soldier card you reveal
//! in your hand.)
//! {T}: This creature deals damage equal to the number of +1/+1 counters on it to target attacking
//! or blocking creature.
// End of the generated card header.
// Provisional (unread 69f22052895f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaruStinger
    .abilities(&[
        Ability::amplify(1),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Counters(Objects::This, CounterKind::PlusOne),
            }),
    ])
    .card();
