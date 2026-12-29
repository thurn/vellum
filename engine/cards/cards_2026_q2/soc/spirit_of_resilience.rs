// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit of Resilience {2}{R}
//! Creature — Spirit Warrior, 2/2
//!
//! Whenever one or more cards leave your graveyard, put a +1/+1 counter on this creature, then you
//! may have this creature become a copy of an artifact or creature card from among those cards
//! until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritOfResilience
    .abilities(&[Ability::triggered(
        &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
    )
    .effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        may_copy_card_that_left(
            this(),
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
            Duration::EndOfTurn,
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
