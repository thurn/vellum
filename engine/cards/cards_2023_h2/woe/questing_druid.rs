// Generated from the card store by `just card header`: notes go below the end marker.
//! Questing Druid {1}{G}
//! Creature — Human Druid, 1/1
//!
//! Whenever you cast a spell that's white, blue, black, or red, put a +1/+1 counter on this
//! creature.
//!
//! Seek the Beast {1}{R}
//! Instant — Adventure
//!
//! Exile the top two cards of your library. Until your next end step, you may play those cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::QuestingDruid,
    PrintedShape::QuestingDruid,
    &[
        Printed::QuestingDruid.abilities(&[Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Colors(
                Colors::WHITE
                    .union(Colors::BLUE)
                    .union(Colors::BLACK)
                    .union(Colors::RED),
            ),
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1))]),
        Printed::SeekTheBeast.abilities(&[Ability::spell().effect(&sequence(&[
            exile(top_of_library(&Players::You, 2)),
            permit_cast(
                you(),
                those(),
                Duration::UntilYourNextEndStep,
                CastTerms::PLAIN.played(),
            ),
        ]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
