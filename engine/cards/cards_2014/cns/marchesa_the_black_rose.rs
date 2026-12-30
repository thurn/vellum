// Generated from the card store by `just card header`: notes go below the end marker.
//! Marchesa, the Black Rose {1}{U}{B}{R}
//! Legendary Creature — Human Wizard, 3/3
//!
//! Dethrone (Whenever this creature attacks the player with the most life or tied for most life,
//! put a +1/+1 counter on it.)
//! Other creatures you control have dethrone.
//! Whenever a creature you control with a +1/+1 counter on it dies, return that card to the
//! battlefield under your control at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        with_counter(CounterKind::PlusOne),
    ])),
);

pub static CARD: CardDef = Printed::MarchesaTheBlackRose
    .abilities(&[
        Ability::DETHRONE,
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&TRIGGER_0)
            .effect(&delay_with(3, Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &put_onto_battlefield(&PutOnto {
                objects: carried_object(),
                under: Some(you()),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ),
    ])
    .wordings(&[Wording::of(2).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Card)),
    ])])
    .grants(&[Ability::DETHRONE])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
