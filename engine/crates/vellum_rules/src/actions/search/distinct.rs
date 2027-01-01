//! Which cards of a search go together: those with different names, and those that each fill a place
//! of their own.
//!
//! Implements: none. The search belongs to the parent module.

use crate::bitboard::Bitboard;
use crate::card::{Prompt, Stop};
use crate::game::Game;
use crate::ids::{Seat, SlotId};
use crate::interpret::choices;
use crate::layout::Layout;
use crate::resolution::Resolution;

/// Adds cards of `found` to `chosen` until it has `n`, or the searcher stops, each with a name
/// none of those chosen has. See [CR 201.2b]: "Those objects have different names only if each
/// of them has at least one name and no two objects in that group have a name in common."
/// Both halves of a split card are compared.
///
/// [CR 201.2b]: https://yawgatog.com/resources/magic-rules/#R2012b
pub(in crate::actions) fn with_different_names<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    found: Bitboard<L::Slot>,
    mut chosen: Bitboard<L::Slot>,
    n: u32,
    prompt: Prompt,
) -> Result<Bitboard<L::Slot>, Stop> {
    while game.state.unstacked(chosen).count() < n {
        let left = (found & !chosen).filter(|candidate| {
            let names = game.state.copiable(candidate).names(game.table);
            !chosen.any(|old| {
                names
                    .into_iter()
                    .flatten()
                    .any(|name| game.state.has_name(game.table, old, name))
            })
        });
        if left.is_empty() {
            break;
        }
        let remaining = u16::try_from(n - game.state.unstacked(chosen).count()).unwrap_or(u16::MAX);
        let Some(next) =
            choices::pick_or_end(game, resolution, player, left, prompt.most(remaining))?
        else {
            break;
        };
        chosen.insert(next);
    }
    Ok(chosen)
}

/// Adds cards of `found` to `chosen` until it has `n`, or the searcher stops, each with a power
/// that differs from that of every card chosen.
pub(super) fn with_different_powers<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    found: Bitboard<L::Slot>,
    mut chosen: Bitboard<L::Slot>,
    n: u32,
    prompt: Prompt,
) -> Result<Bitboard<L::Slot>, Stop> {
    while game.state.unstacked(chosen).count() < n {
        let left = (found & !chosen).filter(|candidate| {
            !chosen.any(|old| {
                !crate::casting::targets::different::differ(
                    game.state,
                    game.table,
                    vellum_card::Quality::Power,
                    candidate,
                    old,
                )
            })
        });
        if left.is_empty() {
            break;
        }
        let remaining = u16::try_from(n - game.state.unstacked(chosen).count()).unwrap_or(u16::MAX);
        let Some(next) =
            choices::pick_or_end(game, resolution, player, left, prompt.most(remaining))?
        else {
            break;
        };
        chosen.insert(next);
    }
    Ok(chosen)
}

/// Whether each card of `chosen` and `more` can fill a place of its own: a different one of
/// `groups`, each the cards that pass one of the search's descriptions.
pub(crate) fn each_fills_a_place<S: SlotId>(
    groups: &[Bitboard<S>],
    chosen: Bitboard<S>,
    more: S,
) -> bool {
    fn place<S: SlotId>(groups: &[Bitboard<S>], cards: &[S], taken: u32) -> bool {
        let Some((&card, rest)) = cards.split_first() else {
            return true;
        };
        groups.iter().enumerate().any(|(i, group)| {
            taken & (1 << i) == 0 && group.contains(card) && place(groups, rest, taken | (1 << i))
        })
    }
    let mut cards = vec![more];
    let mut rest = chosen;
    while let Some(card) = rest.min(|slot| slot) {
        rest.remove(card);
        cards.push(card);
    }
    place(groups, &cards, 0)
}
