// Generated from the card store by `just card header`: notes go below the end marker.
//! They Came from the Pipes {4}{U}
//! Enchantment
//!
//! When this enchantment enters, manifest dread twice. (To manifest dread, look at the top two
//! cards of your library. Put one onto the battlefield face down as a 2/2 creature and the other
//! into your graveyard. Turn it face up any time for its mana cost if it's a creature card.)
//! Whenever a face-down creature you control enters, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::FaceDown,
    ])),
);

pub static CARD: CardDef = Printed::TheyCameFromThePipes
    .abilities(&[
        when_enters(&sequence(&[manifest_dread(you()), manifest_dread(you())])),
        Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
