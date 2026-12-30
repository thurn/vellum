//! The operands of an instruction that adds mana.

use super::Operands;
use crate::ManaGain;

/// The expressions `gain` holds.
pub(super) const fn held(gain: &ManaGain) -> Operands<'_> {
    match gain {
        ManaGain::Choice { player, .. } | ManaGain::Product { player, .. } => {
            Operands::of_players(player)
        }
        ManaGain::OfKind {
            player,
            amount: count,
            ..
        }
        | ManaGain::Kept {
            player,
            amount: count,
            ..
        }
        | ManaGain::KeptRestricted {
            player,
            amount: count,
            ..
        }
        | ManaGain::OfOneColor {
            player,
            amount: count,
            ..
        }
        | ManaGain::InAnyCombination {
            player,
            amount: count,
            ..
        } => Operands::of_players(player).amount(count),
        ManaGain::RestrictedCombination { player, amount, .. }
        | ManaGain::KeptRestrictedCombination { player, amount, .. } => {
            Operands::of_players(player).amount(amount)
        }
        ManaGain::TwoColors(mana) => Operands::of_players(&mana.player),
        ManaGain::InAnyCombinationOf(mana) => Operands::of_players(&mana.player)
            .objects(&mana.colors_of)
            .amount(&mana.count),
        ManaGain::KeptInColors(mana) => Operands::of_players(&mana.player).amount(&mana.amount),
    }
}
