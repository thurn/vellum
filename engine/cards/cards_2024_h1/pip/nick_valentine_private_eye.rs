// Generated from the card store by `just card header`: notes go below the end marker.
//! Nick Valentine, Private Eye {2}{U}
//! Legendary Artifact Creature — Synth Detective, 2/2
//!
//! Nick Valentine can't be blocked except by artifact creatures.
//! Whenever Nick Valentine or another artifact creature you control dies, you may investigate. (To
//! investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
// End of the generated card header.
// Provisional (unread eca4bd3c99ec, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::NickValentinePrivateEye
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::OnlyMatching(&Filter::Types(Types::ARTIFACT)),
        )),
        Ability::triggered(&TRIGGER_0).effect(&may(you(), &investigate())),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
