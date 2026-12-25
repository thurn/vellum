// Generated from the card store by `just card header`: notes go below the end marker.
//! Projektor Inspector {2}{U}
//! Creature — Human Detective, 3/2
//!
//! Whenever this creature or another Detective you control enters and whenever a Detective you
//! control is turned face up, you may draw a card. If you do, discard a card.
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

/// "Whenever this creature or another Detective you control enters and whenever a Detective you
/// control is turned face up."
const DETECTIVE_ENTERS_OR_TURNS_UP: Trigger =
    Trigger::of(TriggerEvent::Enters, Subject::ThisOr(DETECTIVE_YOU_CONTROL))
        .also(&DETECTIVE_TURNED_UP);

pub static CARD: CardDef = Printed::ProjektorInspector
    .abilities(&[
        Ability::triggered(&DETECTIVE_ENTERS_OR_TURNS_UP).effect(&sequence(&[
            may(you(), &draw(you(), 1)),
            if_then(Condition::Did, &discard(you(), 1)),
        ])),
    ])
    .card();
