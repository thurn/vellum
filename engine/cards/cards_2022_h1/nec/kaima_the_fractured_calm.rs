// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaima, the Fractured Calm {2}{R}{G}
//! Legendary Creature — Spirit, 3/3
//!
//! At the beginning of your end step, goad each creature your opponents control that's enchanted by
//! an Aura you control. Put a +1/+1 counter on Kaima for each creature goaded this way. (Until your
//! next turn, the goaded creatures attack each combat if able and attack a player other than you if
//! able.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The creatures your opponents control that are enchanted by an Aura you control.
const ENCHANTED_BY_YOU: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
    Filter::EnchantedByYou,
]));

pub static CARD: CardDef = Printed::KaimaTheFracturedCalm
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            goad(ENCHANTED_BY_YOU),
            Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Count(&Objects::Those),
            },
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Only the creature enchanted by your Aura is goaded and counted")
                .interaction(&[Card::Rancor])
                .battlefield(P0, &[Card::KaimaTheFracturedCalm, Card::Forest])
                .hand(P0, &[Card::Rancor])
                .battlefield(P1, &[Card::GrizzlyBears, Card::EliteVanguard])
                .actions(&[
                    ME.casts(Card::Rancor),
                    ME.targets(Card::GrizzlyBears),
                    Resolve,
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.counters(Card::KaimaTheFracturedCalm, CounterKind::PlusOne, 1),
                ]),
        ];
}
