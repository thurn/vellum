// Generated from the card store by `just card header`: notes go below the end marker.
//! Everybody Lives! {1}{W}
//! Instant
//!
//! All creatures gain hexproof and indestructible until end of turn. Players gain hexproof until
//! end of turn. Players can't lose life this turn and players can't lose the game or win the game
//! this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EverybodyLives
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(creature()),
            &[Modification::AddKeywords(
                Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        ),
        change_rule(
            &RuleChange {
                players: Players::EachPlayer,
                what: Governed::Player(PlayerRules::HEXPROOF),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ),
        change_rule(
            &RuleChange {
                players: Players::EachPlayer,
                what: Governed::Player(PlayerRules::CANT_LOSE_LIFE),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ),
        change_rule(
            &RuleChange {
                players: Players::EachPlayer,
                what: Governed::Player(
                    PlayerRules::CANT_LOSE_GAME.union(PlayerRules::CANT_WIN_GAME),
                ),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Stop, Join::And])])
    .card();
