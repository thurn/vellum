// Generated from the card store by `just card header`: notes go below the end marker.
//! Turret Ogre {3}{R}
//! Creature — Ogre Warrior, 4/3
//!
//! Reach (This creature can block creatures with flying.)
//! When this creature enters, if you control another creature with power 4 or greater, this
//! creature deals 2 damage to each opponent.
// End of the generated card header.
// Provisional (unread df4be8582935, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TurretOgre
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    power_at_least(4),
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(2),
        })])
    .card();
