// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Collector {3}{B}{B}
//! Creature — Vampire, 3/4
//!
//! Flying
//! Whenever a creature dealt damage by this creature this turn dies, return that card to the
//! battlefield under your control.
//! Morph {B}{B}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DAMAGED_CREATURE_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DealtDamageByThisThisTurn,
    ])),
);

pub static CARD: CardDef = Printed::SoulCollector
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&DAMAGED_CREATURE_DIES).effect(&put_onto_battlefield(
            &onto_battlefield_under(Objects::TriggeredOnIn(Zone::Graveyard), you()),
        )),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{B}{B}{B}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
