// Generated from the card store by `just card header`: notes go below the end marker.
//! Grizzlegom, Hurloon Hero {5}{R}{G}
//! Legendary Creature — Minotaur Warrior, 4/4
//!
//! Rulebreaker — A deck with this commander can have any land cards.
//! Whenever Grizzlegom attacks, create a 1/1 white Soldier creature token for each Plains you
//! control. Draw a card for each Island you control. Each opponent loses 1 life for each Swamp you
//! control. Put a +1/+1 counter on Grizzlegom for each Mountain you control. You gain 1 life for
//! each Forest you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Grizzlegom, Hurloon Hero
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::GrizzlegomHurloonHero
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::Rulebreaker(Rulebreaker::AnyLands)),
        whenever_attacks(&sequence(&[
            create_tokens_arriving(
                you(),
                &SOLDIER,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Plains),
                    Filter::Whose(&Players::You),
                ]))),
                Arrival::NONE,
            ),
            Effect::Draw {
                player: you(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Island),
                    Filter::Whose(&Players::You),
                ]))),
            },
            Effect::LoseLife {
                player: each_opponent(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Whose(&Players::You),
                ]))),
            },
            Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Mountain),
                    Filter::Whose(&Players::You),
                ]))),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Whose(&Players::You),
                ]))),
            },
        ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::Stop, Join::Stop, Join::Stop, Join::Stop])
        .refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
