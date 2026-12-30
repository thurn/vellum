// Generated from the card store by `just card header`: notes go below the end marker.
//! Losheel, Clockwork Scholar {2}{W}
//! Legendary Creature — Elephant Artificer, 2/4
//!
//! Prevent all combat damage that would be dealt to attacking artifact creatures you control.
//! Whenever one or more artifact creatures you control enter, draw a card. This ability triggers
//! only once each turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

const ARTIFACT_CREATURES: Filter = Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]);

static TO_ATTACKERS: DamageMatch = DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Permanents(permanents(Filter::All(&[
        Filter::Attacking,
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])))),
    combat: Some(true),
};

const ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(ARTIFACT_CREATURES),
)
.batched();

pub static CARD: CardDef = Printed::LosheelClockworkScholar
    .abilities(&[
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&TO_ATTACKERS),
            rewrite: Rewrite::PreventAll,
        }),
        Ability::triggered(&ENTERS)
            .triggers_once_each_turn()
            .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
