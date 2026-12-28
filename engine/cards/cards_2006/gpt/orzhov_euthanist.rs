// Generated from the card store by `just card header`: notes go below the end marker.
//! Orzhov Euthanist {2}{B}
//! Creature — Human Assassin, 2/2
//!
//! Haunt (When this creature dies, exile it haunting target creature.)
//! When this creature enters or the creature it haunts dies, destroy target creature that was dealt
//! damage this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ENTERS_OR_HAUNTED_DIES: Trigger = Trigger::ENTERS.also(&Trigger::HAUNTED_CREATURE_DIES);

pub static CARD: CardDef = Printed::OrzhovEuthanist
    .abilities(&[
        Ability::haunt(),
        Ability::triggered(&ENTERS_OR_HAUNTED_DIES)
            .in_zones(ZoneSet::BATTLEFIELD.union(ZoneSet::EXILE))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::DealtDamageThisTurn,
            ])))
            .effect(&destroy(target())),
    ])
    .card();
