// Generated from the card store by `just card header`: notes go below the end marker.
//! Reverend Mother Jessica {2}{U}
//! Legendary Creature — Human Noble Advisor, 2/2
//!
//! Prowess, prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of
//! turn twice.)
//! Whenever Reverend Mother Jessica attacks, for each opponent, tap up to one target creature that
//! player controls with lesser power and goad it. (Until your next turn, that creature attacks each
//! combat if able and attacks a player other than you if able.)
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReverendMotherJessica
    .abilities(&[
        Ability::prowess(),
        Ability::prowess(),
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::stat(Stat::Power, Comparison::LessThan, StatValue::SourcePower),
                ]))
                .for_each_opponent(),
            )
            .effect(&sequence(&[Effect::Tap(target()), goad(target())])),
    ])
    .card();
