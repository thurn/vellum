// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread Tiller {1}{B}{G}
//! Artifact Creature — Scarecrow, 2/4
//!
//! When this creature enters, put a -1/-1 counter on target creature.
//! Whenever a creature with a -1/-1 counter on it dies, you may put a land card from your hand or
//! graveyard onto the battlefield tapped.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

// Provisional: `just set debt` says what is left to settle.

use crate::prelude::*;

const DYING_WITH_MINUS_ONE: Trigger = Trigger::of(
    TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        with_counter(CounterKind::MinusOne),
    ])),
);

const PUT_LAND_TAPPED: Effect = Effect::Choice(ChoiceEffect::PutTappedFromEither {
    player: Players::You,
    filter: Filter::Types(Types::LAND),
    zones: ZoneSet::HAND.union(ZoneSet::GRAVEYARD),
});

pub static CARD: CardDef = Printed::DreadTiller
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::MinusOne, 1)),
        Ability::triggered(&DYING_WITH_MINUS_ONE).effect(&PUT_LAND_TAPPED),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
