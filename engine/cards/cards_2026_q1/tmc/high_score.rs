// Generated from the card store by `just card header`: notes go below the end marker.
//! High Score {2}{G}
//! Enchantment
//!
//! If one or more +1/+1 counters would be put on a creature you control, that many plus one +1/+1
//! counters are put on it instead.
//! At the beginning of your end step, draw a card if you control a creature with the greatest power
//! among creatures on the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const HAS_THE_GREATEST: Condition = exists(&permanents(Filter::All(&[
    creature(),
    yours(),
    Filter::Stat {
        stat: Stat::Power,
        cmp: Comparison::AtLeast,
        value: StatValue::Amount(&Amount::Greatest(Stat::Power, &permanents(creature()))),
    },
])));

pub static CARD: CardDef = Printed::HighScore
    .abilities(&[
        Ability::replacing(&Replacement::counters_put(
            &Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            Some(CounterKind::PlusOne),
            false,
            Rewrite::Plus(1),
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&if_then(HAS_THE_GREATEST, &draw(you(), 1))),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("High Score draws when its creature ties for the greatest power")
                .battlefield(P0, &[Card::HighScore, Prop::Vanilla])
                .battlefield(P1, &[Prop::Vanilla])
                .actions(&[
                    ME.done_attacking(),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.has(Zone::Hand, Card::Island, 1),
                ]),
        ];
}
