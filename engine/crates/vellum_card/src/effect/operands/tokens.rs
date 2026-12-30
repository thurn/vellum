//! The operands of an instruction that creates tokens.

use super::Operands;
use crate::effect::{Arrival, Attacking, Effect, Players};

/// The expressions `effect` holds.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "`Effect::operands` sends only these here"
)]
pub(super) const fn held(effect: &Effect) -> Operands<'_> {
    match effect {
        Effect::CreateTokens {
            player,
            count,
            arrival:
                Arrival {
                    attacking: None | Some(Attacking::WhatCostAttacked),
                    ..
                },
            ..
        } => Operands::of_players(player).amount(count),
        Effect::CreateTokens {
            player,
            count,
            arrival:
                Arrival {
                    attacking: Some(Attacking::ThatPlayer),
                    ..
                },
            ..
        } => Operands {
            others: Some(&Players::ThatPlayer),
            ..Operands::of_players(player).amount(count)
        },
        Effect::CreateTokens {
            player,
            count,
            arrival:
                Arrival {
                    attacking: Some(Attacking::Players(attacking)),
                    ..
                },
            ..
        } => Operands {
            others: Some(attacking.players()),
            ..Operands::of_players(player).amount(count)
        },
        Effect::CreateTokensOfEach { player, count, .. } => {
            Operands::of_players(player).amount(count)
        }
        Effect::CreateCopies {
            player,
            of: objects,
            count,
            arrival:
                Arrival {
                    attacking: Some(Attacking::ThatPlayer),
                    ..
                },
            ..
        } => Operands {
            others: Some(&Players::ThatPlayer),
            ..Operands::of_players(player).objects(objects).amount(count)
        },
        Effect::CreateCopies {
            player,
            of: objects,
            count,
            arrival:
                Arrival {
                    attached_to: Some(host),
                    ..
                },
            ..
        } => Operands {
            to: Some(host),
            ..Operands::of_players(player).objects(objects).amount(count)
        },
        Effect::CreateCopies {
            player,
            of: objects,
            count,
            ..
        } => Operands::of_players(player).objects(objects).amount(count),
        _ => panic!("asked only of its own instructions"),
    }
}
