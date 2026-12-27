// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Haruspex {2}{B}
//! Creature — Human Wizard, 3/2
//!
//! Morph {B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
//! Whenever another nontoken creature you control dies, draw a card.
// End of the generated card header.
// Provisional (unread 74a7a985f089, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GrimHaruspex
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{B}")))])
    .card();
