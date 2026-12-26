// Generated from the card store by `just card header`: notes go below the end marker.
//! Risen Reef {1}{G}{U}
//! Creature — Elemental, 1/1
//!
//! Whenever this creature or another Elemental you control enters, look at the top card of your
//! library. If it's a land card, you may put it onto the battlefield tapped. If you don't put the
//! card onto the battlefield, put it into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Elemental),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RisenReef
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&dig_choose(
        you(),
        1,
        &Choose {
            count: 1,
            up_to: false,
            filter: Filter::Any,
            to: PutTo::BattlefieldOrHand {
                tapped: true,
                only: Types::LAND,
                your_turn: false,
            },
            different: None,
        },
        LibraryRest::Top,
    ))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::It),
        (3, Reference::It),
        (4, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
