// Generated from the card store by `just card header`: notes go below the end marker.
//! Tam, Observant Sequencer {2}{G}{U}
//! Legendary Creature — Gorgon Wizard, 4/3
//!
//! Landfall — Whenever a land you control enters, Tam becomes prepared. (While it's prepared, you
//! may cast a copy of its spell. Doing so unprepares it.)
//!
//! Deep Sight {G}{U}
//! Sorcery
//!
//! You draw a card and gain 1 life.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const PREPARE: Effect = Effect::SetPrepared {
    objects: this(),
    prepared: true,
};

pub static CARD: CardDef = card_with_shape(
    Card::TamObservantSequencerDeepSight,
    PrintedShape::TamObservantSequencer,
    &[
        Printed::TamObservantSequencer.abilities(&[Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::A(Filter::All(&[land(), yours()])),
        ))
        .landfall()
        .effect(&PREPARE)]),
        Printed::DeepSight.abilities(&[
            Ability::spell().effect(&sequence(&[draw(you(), 1), gain_life(you(), 1)]))
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Tam is prepared by a land you control entering")
                .battlefield(P0, &[Card::TamObservantSequencerDeepSight])
                .hand(P0, &[Card::Forest])
                .actions(&[
                    ME.plays(Card::Forest),
                    Resolve,
                    ME.has(Zone::Exile, "Deep Sight", 1),
                ]),
        ];
}
