// Generated from the card store by `just card header`: notes go below the end marker.
//! The Lost and the Damned {1}{U}{R}
//! Enchantment
//!
//! Whenever a land you control enters from anywhere other than your hand or you cast a spell from
//! anywhere other than your hand, create a 3/3 red Spawn creature token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPAWN: CardDef = unprinted_token(
    "Spawn Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Spawn]),
    Colors::RED,
    Some((3, 3)),
)
.card();

const CASTS: Trigger = Trigger::casts_outside_hand(Players::You, Filter::Any);
const TRIGGER: Trigger = Trigger::of(
    vellum_card::TriggerEvent::EntersFromOutsideHand,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
)
.also(&CASTS);

pub static CARD: CardDef = Printed::TheLostAndTheDamned
    .abilities(&[Ability::triggered(&TRIGGER).effect(&create_tokens(you(), &SPAWN, 1))])
    .card()
    .creating(&[&SPAWN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
