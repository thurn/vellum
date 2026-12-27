// Generated from the card store by `just card header`: notes go below the end marker.
//! Hanweir Watchkeep {2}{R}
//! Creature — Human Warrior Werewolf, 1/5
//!
//! Defender
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Bane of Hanweir
//! Creature — Werewolf, 5/5
//!
//! This creature attacks each combat if able.
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HanweirWatchkeep,
    PrintedShape::HanweirWatchkeep,
    &[
        Printed::HanweirWatchkeep
            .keywords(Keywords::DEFENDER)
            .abilities(&[Ability::triggered(&Trigger::step(
                TurnStep::Upkeep,
                Players::EachPlayer,
            ))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&transform(this()))]),
        Printed::BaneOfHanweir.abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::MustAttack(Objects::This),
                when: When::AsUsual,
            }),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
                .only_if(&Condition::Compare(
                    Amount::Most(
                        Players::EachPlayer,
                        &Amount::Tally(Players::You, Tally::SpellsCast, Span::LastTurn),
                    ),
                    Comparison::AtLeast,
                    Amount::Fixed(2),
                ))
                .effect(&transform(this())),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
