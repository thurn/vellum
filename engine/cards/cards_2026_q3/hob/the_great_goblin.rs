// Generated from the card store by `just card header`: notes go below the end marker.
//! The Great Goblin {1}{B/R}{B/R}
//! Legendary Creature — Goblin Noble, 3/2
//!
//! Whenever you put one or more counters on a Goblin, Orc, or Army you control, The Great Goblin
//! deals 2 damage to target opponent.
//! Whenever another Goblin, Orc, or Army you control dies, exile the top card of your library. You
//! may play it until the end of your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::counters_put(
    None,
    vellum_card::Subject::A(Filter::AnyOf(&[
        Filter::All(&[
            Filter::Subtype(Subtype::Goblin),
            Filter::Whose(&Players::You),
        ]),
        Filter::All(&[Filter::Subtype(Subtype::Orc), Filter::Whose(&Players::You)]),
        Filter::All(&[Filter::Subtype(Subtype::Army), Filter::Whose(&Players::You)]),
    ])),
)
.batched()
.whose(Players::You);
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::AnyOf(&[
        Filter::All(&[
            Filter::Subtype(Subtype::Goblin),
            Filter::Whose(&Players::You),
        ]),
        Filter::All(&[Filter::Subtype(Subtype::Orc), Filter::Whose(&Players::You)]),
        Filter::All(&[Filter::Subtype(Subtype::Army), Filter::Whose(&Players::You)]),
    ])),
);

pub static CARD: CardDef = Printed::TheGreatGoblin
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::opponent())
            .effect(&deal_damage_to(target_player(), 2)),
        Ability::triggered(&TRIGGER_1).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
