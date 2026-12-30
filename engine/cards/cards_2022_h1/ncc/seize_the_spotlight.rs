// Generated from the card store by `just card header`: notes go below the end marker.
//! Seize the Spotlight {2}{R}
//! Sorcery
//!
//! Each opponent chooses fame or fortune. For each player who chose fame, gain control of a
//! creature that player controls until end of turn. Untap those creatures and they gain haste until
//! end of turn. For each player who chose fortune, you draw a card and create a Treasure token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const FAME: Players = Players::WithNumber(NumberRank::Chose(0));
const FORTUNE: Players = Players::WithNumber(NumberRank::Chose(1));

pub static CARD: CardDef = Printed::SeizeTheSpotlight
    .abilities(&[Ability::spell().effect(&Effect::collect_options(
        Players::EachOpponent,
        Players::EachOpponent,
        &["fame", "fortune"],
        &[
            sequence(&[
                Effect::Choice(ChoiceEffect::ChooseOneForEachPlayer {
                    players: FAME,
                    among: creature(),
                    prompt: Prompt::new(Purpose::Choose).most(1),
                }),
                modify(those(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(those()),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ]),
            sequence(&[
                Effect::Draw {
                    player: you(),
                    count: Amount::PlayerCount(FORTUNE),
                },
                create_tokens_arriving(
                    you(),
                    &TREASURE,
                    Amount::PlayerCount(FORTUNE),
                    Arrival::NONE,
                ),
            ]),
        ],
    ))])
    .card()
    .creating(&[&TREASURE]);
