// Generated from the card store by `just card header`: notes go below the end marker.
//! Alesha, Who Laughs at Fate {1}{B}{R}
//! Legendary Creature — Human Warrior, 2/2
//!
//! First strike
//! Whenever Alesha attacks, put a +1/+1 counter on it.
//! Raid — At the beginning of your end step, if you attacked this turn, return target creature card
//! with mana value less than or equal to Alesha's power from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AleshaWhoLaughsAtFate
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        whenever_attacks(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::AttackedThisTurn(you()))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::stat(
                        Stat::ManaValue,
                        Comparison::AtMost,
                        StatValue::SourcePower,
                    ),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
    ])
    .flavor_words(&[FlavorWord::new(1, "Raid")])
    .card();

