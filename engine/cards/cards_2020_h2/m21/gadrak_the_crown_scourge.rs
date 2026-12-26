// Generated from the card store by `just card header`: notes go below the end marker.
//! Gadrak, the Crown-Scourge {2}{R}
//! Legendary Creature — Dragon, 5/4
//!
//! Flying
//! Gadrak can't attack unless you control four or more artifacts.
//! At the beginning of your end step, create a Treasure token for each nontoken creature that died
//! this turn. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::GadrakTheCrownScourge
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
            &create_tokens_arriving(
                you(),
                &TREASURE,
                Amount::Tally(
                    Players::EachPlayer,
                    Tally::ZoneMoves(ZoneMoves::died(&Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Token),
                    ]))),
                    Span::ThisTurn,
                ),
                Arrival::NONE,
            ),
        ),
    ])
    .card()
    .creating(&[&TREASURE]);
