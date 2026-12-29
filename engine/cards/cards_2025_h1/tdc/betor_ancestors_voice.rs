// Generated from the card store by `just card header`: notes go below the end marker.
//! Betor, Ancestor's Voice {2}{W}{B}{G}
//! Legendary Creature — Spirit Dragon, 3/5
//!
//! Flying, lifelink
//! At the beginning of your end step, put a number of +1/+1 counters on up to one other target
//! creature you control equal to the amount of life you gained this turn. Return up to one target
//! creature card with mana value less than or equal to the amount of life you lost this turn from
//! your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BetorAncestorsVoice
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .targeting(&[
                TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
                TargetSpec::up_to_one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::stat(
                            Stat::ManaValue,
                            Comparison::AtMost,
                            StatValue::Amount(&Amount::Tally(
                                Players::You,
                                Tally::LifeLost,
                                Span::ThisTurn,
                            )),
                        ),
                    ]),
                ),
            ])
            .effect(&sequence(&[
                Effect::AddCounters {
                    objects: nth_target(0),
                    kind: CounterKind::PlusOne,
                    count: Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                },
                return_to_battlefield(nth_target(1)),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
