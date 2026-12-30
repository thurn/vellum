//! The question which type of mana a mana ability adds, asked where its controller chooses among
//! several, and its answer.
//!
//! Implements: none. Asks for a type of mana (see CR 106.1b).

use vellum_kernel::chosen::ChosenValue;

use crate::bitboard::Bitboard;
use crate::card::{ChosenKind, ManaColor, Prompt};
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::table::GameTable;

use super::solver::lowest_kind;

/// Asks `player` for one of `kinds`, a bit for each [`ManaColor`], of the mana that the permanent in
/// `slot` makes. Colors alone are asked for as any choice of a color is. Colorless is no color (see
/// CR 105.1), so a choice with it among the types lists each as the mana it is.
pub(crate) fn question<L: Layout>(
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    kinds: u8,
    prompt: Prompt,
) -> Result<Decision<L>, Full> {
    if kinds & (1 << ManaColor::Colorless.index()) == 0 {
        return crate::interpret::catalog::decision_among(
            t,
            player,
            ChosenKind::Color,
            prompt,
            Bitboard::single(slot),
            |n| kinds & (1 << n) != 0,
        );
    }
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for (k, &color) in ManaColor::ALL.iter().enumerate() {
        if kinds & (1 << k) != 0 {
            list.push(Opt::Mana { slot, color })?;
        }
    }
    Ok(
        Decision::options(player, DecisionKind::ChooseObject, list, prompt)
            .about(Bitboard::single(slot)),
    )
}

/// The type of mana that `answer` to [`question`] names.
pub(super) fn answered<L: Layout>(answer: Option<Opt<L>>) -> ManaColor {
    match answer {
        Some(Opt::Mana { color, .. }) => color,
        other => {
            let ChosenValue::Color(colors) =
                crate::interpret::catalog::value(ChosenKind::Color, other)
            else {
                unreachable!("a mana type among the offered types");
            };
            ManaColor::ALL[lowest_kind(colors.0)]
        }
    }
}
