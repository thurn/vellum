// Generated from the card store by `just card header`: notes go below the end marker.
//! Jukai Preserver {3}{G}
//! Enchantment Creature — Human Druid, 3/3
//!
//! When this creature enters, put a +1/+1 counter on target creature you control.
//! Channel — {2}{G}, Discard this card: Put a +1/+1 counter on each of up to two target creatures
//! you control.
// End of the generated card header.
// Provisional (unread de55525ebb52, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JukaiPreserver
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::channel(mana("{2}{G}"))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
