// Generated from the card store by `just card header`: notes go below the end marker.
//! Perimeter Enforcer {1}{W}
//! Creature — Human Detective, 1/1
//!
//! Flying, lifelink
//! Whenever another Detective you control enters and whenever a Detective you control is turned
//! face up, this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const DETECTIVE_YOU_CONTROL: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Detective),
    Filter::Whose(&Players::You),
]);

/// "Whenever a Detective you control is turned face up."
const DETECTIVE_TURNED_UP: Trigger = Trigger::of(
    TriggerEvent::TurnedFaceUp,
    Subject::A(DETECTIVE_YOU_CONTROL),
);

/// "Whenever another Detective you control enters and whenever a Detective you control is
/// turned face up."
const DETECTIVE_ENTERS_OR_TURNS_UP: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::Another(DETECTIVE_YOU_CONTROL),
)
.also(&DETECTIVE_TURNED_UP);

pub static CARD: CardDef = Printed::PerimeterEnforcer
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&DETECTIVE_ENTERS_OR_TURNS_UP).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
