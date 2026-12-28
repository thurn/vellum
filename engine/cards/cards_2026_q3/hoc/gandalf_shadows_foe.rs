// Generated from the card store by `just card header`: notes go below the end marker.
//! Gandalf, Shadow's Foe {5}{U}{U}
//! Legendary Creature — Avatar Wizard, 3/4
//!
//! Vigilance
//! When Gandalf enters, exile up to three target lands you control, then return them to the
//! battlefield tapped under their owner's control.
//! Landfall — Whenever a land you control enters, draw a card and put a +1/+1 counter on Gandalf.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GandalfShadowsFoe
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to(
                3,
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                exile(target()),
                put_onto_battlefield(&PutOnto {
                    tapped: true,
                    ..onto_battlefield(those())
                }),
            ])),
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&sequence(&[
                draw(you(), 1),
                add_counters(this(), CounterKind::PlusOne, 1),
            ])),
    ])
    .wordings(&[
        Wording::of(0)
            .joined(&[Join::Then])
            .refers(&[(1, Reference::It)]),
        Wording::of(1).joined(&[Join::And]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
