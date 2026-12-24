// Generated from the card store by `just card header`: notes go below the end marker.
//! Meathook Massacre II {X}{X}{B}{B}{B}{B}
//! Legendary Enchantment
//!
//! When Meathook Massacre II enters, each player sacrifices X creatures of their choice.
//! Whenever a creature you control dies, you may pay 3 life. If you do, return that card under your
//! control with a finality counter on it.
//! Whenever a creature an opponent controls dies, they may pay 3 life. If they don't, return that
//! card under your control with a finality counter on it.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::Subject;

static RETURN_IT: Effect = put_onto_battlefield(&PutOnto {
    objects: Objects::TriggeredOn,
    under: Some(Players::You),
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[(CounterKind::Finality, 1)],
    changed: &[],
    attacking_if: None,
});

pub static CARD: CardDef = Printed::MeathookMassacreIi
    .abilities(&[
        when_enters(&Effect::SacrificeChosen {
            player: Players::EachPlayer,
            filter: creature(),
            count: Amount::X,
            distinct_types: Types::NONE,
            other: false,
        }),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            Subject::A(creature_you_control()),
        ))
        .effect(&sequence(&[
            may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(3)])),
            if_then(if_you_do(), &RETURN_IT),
        ])),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            Subject::A(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ))
        .effect(&unless(
            &RETURN_IT,
            Players::ControllerOf(Objects::TriggeredOn),
            Cost::of(ManaCost::NONE, &[CostPart::Life(3)]),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
