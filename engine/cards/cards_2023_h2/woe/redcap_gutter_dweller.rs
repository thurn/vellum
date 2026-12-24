// Generated from the card store by `just card header`: notes go below the end marker.
//! Redcap Gutter-Dweller {2}{R}{R}
//! Creature — Goblin Warrior, 3/3
//!
//! Menace
//! When this creature enters, create two 1/1 black Rat creature tokens with "This token can't
//! block."
//! At the beginning of your upkeep, you may sacrifice another creature. If you do, put a +1/+1
//! counter on this creature and exile the top card of your library. You may play that card this
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static RAT: CardDef = Token::RatToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

pub static CARD: CardDef = Printed::RedcapGutterDweller
    .keywords(Keywords::MENACE)
    .abilities(&[
        when_enters(&create_tokens(you(), &RAT, 2)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(you(), &sacrifice_another(you(), creature())),
            if_then(
                if_you_do(),
                &sequence(&[
                    add_counters(this(), CounterKind::PlusOne, 1),
                    exile(top_of_library(&you(), 1)),
                    permit_cast(
                        you(),
                        those(),
                        Duration::EndOfTurn,
                        CastTerms::PLAIN.played().worded_this_turn(),
                    ),
                ]),
            ),
        ])),
    ])
    .card()
    .creating(&[&RAT]);
