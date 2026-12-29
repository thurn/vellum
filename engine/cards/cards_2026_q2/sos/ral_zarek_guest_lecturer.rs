// Generated from the card store by `just card header`: notes go below the end marker.
//! Ral Zarek, Guest Lecturer {1}{B}{B}
//! Legendary Planeswalker — Ral, loyalty 3
//!
//! +1: Surveil 2.
//! −1: Any number of target players each discard a card.
//! −2: Return target creature card with mana value 3 or less from your graveyard to the
//! battlefield.
//! −7: Flip five coins. Target opponent skips their next X turns, where X is the number of coins
//! that came up heads.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target opponent skips their next turn", once for each heads: the skips wait one behind the
/// other, so each takes a turn of its own.
static SKIP_A_TURN: Effect = Effect::Keyword(&KeywordEffect::NextTime(NextTime::SkipTurn(
    target_player(),
)));

pub static CARD: CardDef = Printed::RalZarekGuestLecturer
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&surveil(you(), 2)),
        Ability::activated(Cost::loyalty(-1))
            .target(&TargetSpec::player().range(0, u8::MAX))
            .effect(&discard(target_player(), 1)),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::Number(3)),
            ])))
            .effect(&return_to_battlefield(target())),
        Ability::activated(Cost::loyalty(-7))
            .target(&TargetSpec::opponent())
            .effect(&Effect::flip_coins(&CoinFlips::count_heads(
                5,
                &do_times(&Amount::ThatMany, &SKIP_A_TURN),
            ))),
    ])
    .card();
