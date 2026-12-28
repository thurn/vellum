// Generated from the card store by `just card header`: notes go below the end marker.
//! Graven Dominator {4}{W}{W}
//! Creature — Gargoyle, 4/4
//!
//! Flying
//! Haunt (When this creature dies, exile it haunting target creature.)
//! When this creature enters or the creature it haunts dies, each other creature has base power and
//! toughness 1/1 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ENTERS_OR_HAUNTED_DIES: Trigger = Trigger::ENTERS.also(&Trigger::HAUNTED_CREATURE_DIES);

pub static CARD: CardDef = Printed::GravenDominator
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::haunt(),
        Ability::triggered(&ENTERS_OR_HAUNTED_DIES)
            .in_zones(ZoneSet::BATTLEFIELD.union(ZoneSet::EXILE))
            .effect(&modify(
                Objects::Other(&permanents(Filter::Types(Types::CREATURE))),
                &[Modification::SetBasePt(
                    &Amount::Fixed(1),
                    &Amount::Fixed(1),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
