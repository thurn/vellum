// Generated from the card store by `just card header`: notes go below the end marker.
//! Goma Fada Vanguard {1}{R}
//! Creature — Human Warrior, 2/2
//!
//! Whenever this creature attacks, target creature an opponent controls with power less than or
//! equal to the number of Warriors you control can't block this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WARRIORS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Warrior),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::GomaFadaVanguard
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                Filter::stat(
                    Stat::Power,
                    Comparison::AtMost,
                    StatValue::Amount(&WARRIORS),
                ),
            ]),
        ))
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Block(target()),
                when: When::Never,
            },
            Duration::EndOfTurn,
        ))])
    .card();
