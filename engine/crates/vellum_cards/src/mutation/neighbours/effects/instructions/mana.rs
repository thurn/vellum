//! Neighbours of instructions that add mana.

use vellum_card::Effect;

use super::{Kind, player_count};

/// Change the recipient or the amount, keeping the kind of mana and any spending deadline.
pub(super) fn neighbours(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    match *effect {
        Effect::AddManaOfKind {
            player,
            kind,
            amount,
        } => player_count(
            player,
            amount,
            |player, amount| Effect::AddManaOfKind {
                player,
                kind,
                amount,
            },
            add,
        ),
        Effect::AddManaUntilEndOfCombat {
            player,
            color,
            amount,
        } => player_count(
            player,
            amount,
            |player, amount| Effect::AddManaUntilEndOfCombat {
                player,
                color,
                amount,
            },
            add,
        ),
        Effect::AddManaOfOneColor { player, amount } => player_count(
            player,
            amount,
            |player, amount| Effect::AddManaOfOneColor { player, amount },
            add,
        ),
        Effect::AddManaInAnyCombination { player, amount } => player_count(
            player,
            amount,
            |player, amount| Effect::AddManaInAnyCombination { player, amount },
            add,
        ),
        _ => unreachable!("only instructions that add an amount of mana"),
    }
}
