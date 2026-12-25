// Generated from the card store by `just card header`: notes go below the end marker.
//! Kjeldoran Javelineer {W}
//! Creature — Human Soldier, 1/2
//!
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! {T}: This creature deals damage equal to the number of age counters on it to target attacking or
//! blocking creature.
// End of the generated card header.
// Provisional (unread 3762ee94e418, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KjeldoranJavelineer
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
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
                amount: Amount::Counters(Objects::This, CounterKind::Age),
            }),
    ])
    .card();
