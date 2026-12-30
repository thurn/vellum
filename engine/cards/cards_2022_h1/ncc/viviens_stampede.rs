// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivien's Stampede {4}{G}{G}
//! Sorcery
//!
//! Each creature you control gains vigilance, trample, and melee until end of turn. (Whenever a
//! creature with melee attacks, it gets +1/+1 until end of turn for each opponent you attacked this
//! combat.)
//! At the beginning of the next main phase this turn, draw a card for each player who was dealt
//! combat damage this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Each player who was dealt combat damage this turn.
const PLAYERS_HIT: Amount = Amount::PlayersWho(
    Players::EachPlayer,
    &Condition::Compare(
        Amount::Tally(Players::You, Tally::CombatDamageTaken, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ),
);

pub static CARD: CardDef = Printed::ViviensStampede
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[
                    Modification::AddKeywords(Keywords::VIGILANCE.union(Keywords::TRAMPLE)),
                    Modification::grant(0),
                ],
                Duration::EndOfTurn,
            ),
            delay(1),
        ])),
        Ability::triggered(&Trigger::main_phase(Players::EachPlayer).next_this_turn()).effect(
            &Effect::Draw {
                player: you(),
                count: PLAYERS_HIT,
            },
        ),
    ])
    .grants(&[Ability::MELEE])
    .card();
