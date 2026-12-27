// Generated from the card store by `just card header`: notes go below the end marker.
//! Retaliator Griffin {1}{R}{G}{W}
//! Creature — Griffin, 2/2
//!
//! Flying
//! Whenever a source an opponent controls deals damage to you, you may put that many +1/+1 counters
//! on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::RetaliatorGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::deals_damage_to(
        Subject::A(Filter::Whose(&Players::EachOpponent)),
        Players::You,
        false,
    ))
    .effect(&may(
        you(),
        &Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Carried,
        },
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GRIFFIN: &str = Card::RetaliatorGriffin;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        // An instant is a source though it is no permanent.
        Scenario::new("Retaliator Griffin counts damage from an opponent's instant")
            .interaction(&[BOLT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[GRIFFIN])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                Resolve,
                Resolve,
                ME.yes(),
                ME.life(17),
                ME.counters(GRIFFIN, CounterKind::PlusOne, 3),
            ]),
    ];
}
