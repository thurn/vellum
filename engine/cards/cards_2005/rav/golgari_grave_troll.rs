// Generated from the card store by `just card header`: notes go below the end marker.
//! Golgari Grave-Troll {4}{G}
//! Creature — Troll Skeleton, 0/0
//!
//! This creature enters with a +1/+1 counter on it for each creature card in your graveyard.
//! {1}, Remove a +1/+1 counter from this creature: Regenerate this creature.
//! Dredge 6 (If you would draw a card, you may mill six cards instead. If you do, return this card
//! from your graveyard to your hand.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GolgariGraveTroll
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )),
        )),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .effect(&regenerate(this())),
        Ability::replacing(&Replacement::dredge(6)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
