// Generated from the card store by `just card header`: notes go below the end marker.
//! Outcaster Trailblazer {2}{G}
//! Creature — Human Druid, 4/2
//!
//! When this creature enters, add one mana of any color.
//! Whenever another creature you control with power 4 or greater enters, draw a card.
//! Plot {2}{G} (You may pay {2}{G} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Phase draft d91d6aae7ea7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_least(4),
    ])),
);

pub static CARD: CardDef = Printed::OutcasterTrailblazer
    .abilities(&[
        when_enters(&add_mana_of_one_color(you(), Amount::Fixed(1))),
        Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
        Ability::plot(mana("{2}{G}")),
    ])
    .card();
