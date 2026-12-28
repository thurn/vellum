// Generated from the card store by `just card header`: notes go below the end marker.
//! Orzhov Pontiff {1}{W}{B}
//! Creature — Human Cleric, 1/1
//!
//! Haunt (When this creature dies, exile it haunting target creature.)
//! When this creature enters or the creature it haunts dies, choose one —
//! • Creatures you control get +1/+1 until end of turn.
//! • Creatures you don't control get -1/-1 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ENTERS_OR_HAUNTED_DIES: Trigger = Trigger::ENTERS.also(&Trigger::HAUNTED_CREATURE_DIES);

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(
        &modify(
            permanents(creature_you_control()),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ),
        &[],
    ),
    Mode::new(
        &modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Whose(&Players::You)),
            ])),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ),
        &[],
    ),
]);

pub static CARD: CardDef = Printed::OrzhovPontiff
    .abilities(&[
        Ability::haunt(),
        Ability::triggered(&ENTERS_OR_HAUNTED_DIES)
            .in_zones(ZoneSet::BATTLEFIELD.union(ZoneSet::EXILE))
            .choosing(&MODAL),
    ])
    .card();
