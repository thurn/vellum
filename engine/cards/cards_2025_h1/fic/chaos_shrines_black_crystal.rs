// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaos Shrine's Black Crystal {3}{B}
//! Legendary Artifact
//!
//! Whenever a nontoken creature you control dies, exile it.
//! At the beginning of your upkeep, you may put a creature card exiled with Chaos Shrine's Black
//! Crystal onto the battlefield under your control with a finality counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ChaosShrinesBlackCrystal
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&exile_linked(that_card_from_your_graveyard())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_choose(
                you(),
                matching(&exiled_with_this(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: Some(Players::You),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
