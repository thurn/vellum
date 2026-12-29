// Generated from the card store by `just card header`: notes go below the end marker.
//! Augusta, Order Returned {2}{W}
//! Legendary Creature — Spirit Advisor, 1/3
//!
//! Flying, vigilance
//! Whenever Augusta attacks, each player exiles a card from their graveyard. When one or more
//! nonland cards are exiled this way, put that many +1/+1 counters on target attacking creature.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILE_ONE: Effect = sequence(&[
    choose(
        that_player(),
        cards_in(Zone::Graveyard, &that_player(), Filter::Any),
        Prompt::new(Purpose::Choose)
            .most(1)
            .places(Place::Exile, Place::None),
    ),
    exile(those()),
]);

const NONLAND_EXILED: Objects = Objects::Matching(&Objects::Those, nonland());

pub static CARD: CardDef = Printed::AugustaOrderReturned
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            for_each_player(Players::EachPlayer, &EXILE_ONE),
            reflexive_carrying(
                Condition::Is(Objects::Those, nonland()),
                1,
                &Amount::Count(&NONLAND_EXILED),
            ),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Carried,
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
