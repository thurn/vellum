// Generated from the card store by `just card header`: notes go below the end marker.
//! Court of Ambition {2}{B}{B}
//! Enchantment
//!
//! When this enchantment enters, you become the monarch.
//! At the beginning of your upkeep, each opponent loses 3 life unless they discard a card. If
//! you're the monarch, instead each opponent loses 6 life unless they discard two cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DISCARD_ONE: [CostPart; 1] = [CostPart::discard(Filter::Any)];
static DISCARD_TWO: [CostPart; 1] = [CostPart::Chosen(
    CostAction::Discard,
    Chosen {
        zone: Zone::Hand,
        filter: Filter::Any,
        other: false,
        measure: Measure::Count(2),
    },
)];

pub static CARD: CardDef = Printed::CourtOfAmbition
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&if_else(
            Condition::Holds(Players::You, PlayerDesignation::Monarch),
            &for_each_player(
                each_opponent(),
                &unless(
                    &lose_life(that_player(), 6),
                    that_player(),
                    Cost::of_parts(&DISCARD_TWO),
                ),
            ),
            &for_each_player(
                each_opponent(),
                &unless(
                    &lose_life(that_player(), 3),
                    that_player(),
                    Cost::of_parts(&DISCARD_ONE),
                ),
            ),
        )),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
