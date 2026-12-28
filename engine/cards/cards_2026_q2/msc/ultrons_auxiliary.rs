// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultron's Auxiliary {1}{B}
//! Artifact Creature — Robot Villain, 1/1
//!
//! Menace
//! Whenever another artifact is put into your graveyard from the battlefield or an artifact card is
//! put into your graveyard from anywhere other than the battlefield, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::Subject;

const ARTIFACT: Filter = Filter::Types(Types::ARTIFACT);
const ANOTHER_DIES: Trigger = Trigger::of(
    TriggerEvent::PutIntoGraveyard {
        from: Some(Zone::Battlefield),
    },
    Subject::Another(ARTIFACT),
)
.whose(Players::You);
const FROM_ELSEWHERE: Trigger = Trigger::put_into_graveyard_from(
    ZoneSet::ALL.without(ZoneSet::BATTLEFIELD),
    Subject::A(ARTIFACT),
)
.whose(Players::You);
static GROW: Effect = add_counters(this(), CounterKind::PlusOne, 1);

pub static CARD: CardDef = Printed::UltronsAuxiliary
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&ANOTHER_DIES).effect(&GROW),
        Ability::triggered(&FROM_ELSEWHERE)
            .effect(&GROW)
            .in_paragraph_before(),
    ])
    .card();
