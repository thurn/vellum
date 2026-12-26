// Generated from the card store by `just card header`: notes go below the end marker.
//! April O'Neil, Live on the Scene {1}{U}
//! Legendary Creature — Human Detective, 2/1
//!
//! Whenever a Mutant, Ninja, or Turtle you control enters, investigate. (Create a Clue token. It's
//! an artifact with "{2}, Sacrifice this token: Draw a card.")
//! Partner—Character select
// End of the generated card header.
// Provisional (unread c9b63d2455df, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::AnyOf(&[
        Filter::All(&[
            Filter::Subtype(Subtype::Mutant),
            Filter::Whose(&Players::You),
        ]),
        Filter::All(&[
            Filter::Subtype(Subtype::Ninja),
            Filter::Whose(&Players::You),
        ]),
        Filter::All(&[
            Filter::Subtype(Subtype::Turtle),
            Filter::Whose(&Players::You),
        ]),
    ])),
);

pub static CARD: CardDef = Printed::AprilOneilLiveOnTheScene
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&investigate()),
        Ability::commander_keyword(CommanderKeyword::PartnerVariant("Character select")),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
