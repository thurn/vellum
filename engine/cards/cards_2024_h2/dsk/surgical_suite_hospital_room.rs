// Generated from the card store by `just card header`: notes go below the end marker.
//! Surgical Suite {1}{W}
//! Enchantment — Room
//!
//! When you unlock this door, return target creature card with mana value 3 or less from your
//! graveyard to the battlefield.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Hospital Room {3}{W}
//! Enchantment — Room
//!
//! Whenever you attack, put a +1/+1 counter on target attacking creature.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = room(&doors(
    Card::SurgicalSuiteHospitalRoom,
    &halves(
        Printed::SurgicalSuite.abilities(&[when_unlocked(&return_to_battlefield(target()))
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                yours(),
                mana_value_at_most(3),
            ])))]),
        Printed::HospitalRoom.abilities(&[Ability::triggered(&Trigger::attack(Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1))]),
    ),
));
