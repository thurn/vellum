// Generated from the card store by `just card header`: notes go below the end marker.
//! Exhumer Thrull {5}{B}
//! Creature — Thrull, 3/3
//!
//! Haunt (When this creature dies, exile it haunting target creature.)
//! When this creature enters or the creature it haunts dies, return target creature card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ENTERS_OR_HAUNTED_DIES: Trigger = Trigger::ENTERS.also(&Trigger::HAUNTED_CREATURE_DIES);

pub static CARD: CardDef = Printed::ExhumerThrull
    .abilities(&[
        Ability::haunt(),
        Ability::triggered(&ENTERS_OR_HAUNTED_DIES)
            .in_zones(ZoneSet::BATTLEFIELD.union(ZoneSet::EXILE))
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::CREATURE),
                yours(),
            ])))
            .effect(&return_to_hand(target())),
    ])
    .card();
