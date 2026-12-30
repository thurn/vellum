//! What replacement effects have a player do before a permanent explores or connives, and how
//! many times it explores.
//!
//! Implements: none. Applies replacement effects to exploring and conniving.

use vellum_card::{Ability, Filter, Replaced, Replacement, Rewrite};
use vellum_kernel::Number;

use crate::continuous::layers;
use crate::departed::explorer_matches;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::ReplacementKind;
use crate::state::ObjectRef;

/// Who scries, and how many cards, before `explorer` explores under the control of `player`
/// ([`Replacement::scries_before_exploring`]): the controller of each permanent with such an
/// effect, once for each (see [CR 614.5]): "A replacement effect doesn’t invoke itself repeatedly;
/// it gets only one opportunity to affect an event". Every one of them has the permanent explore
/// after its scry, so which applies first changes nothing and nobody is asked. One AND, and no
/// allocation, in a game with no such card.
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
#[inline]
pub(crate) fn scries_before_exploring<L: Layout>(
    game: &mut Game<'_, L>,
    explorer: ObjectRef<L>,
    player: Seat,
) -> Result<Vec<(Seat, u32)>, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::Explore) {
        return Ok(Vec::new());
    }
    before_acting(
        game,
        ReplacementKind::Explore,
        (explorer, player),
        |r| match *r {
            Replacement {
                replaces: Replaced::Explore(filter),
                rewrite: Rewrite::ScryFirst(n),
            } => Some((*filter, n)),
            _ => None,
        },
    )
    .map(|found| found.into_iter().map(|(seat, n, _)| (seat, n)).collect())
}

/// How many times `explorer` explores in place of once under the control of `player`
/// ([`Replacement::explores_twice`]): each such effect doubles the explores, since each applies
/// once to the event and to those that replace it (see CR 614.5). Every order has the same
/// result, so nobody is asked. One AND in a game with no card that replaces exploring.
#[inline]
pub(crate) fn explores<L: Layout>(
    game: &mut Game<'_, L>,
    explorer: ObjectRef<L>,
    player: Seat,
) -> Result<u32, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::Explore) {
        return Ok(1);
    }
    let found = before_acting(
        game,
        ReplacementKind::Explore,
        (explorer, player),
        |r| match *r {
            Replacement {
                replaces: Replaced::Explore(filter),
                rewrite: Rewrite::ExploreTwice,
            } => Some((*filter, 2u8)),
            _ => None,
        },
    )?;
    // More doublings than this would outlast any library.
    Ok(1 << found.len().min(8))
}

/// Who draws, and how many cards, before `conniver` connives under the control of `player`
/// ([`Replacement::draws_before_conniving`]), as [`scries_before_exploring`] says of exploring:
/// the controller of each permanent with such an effect, once for each, and for each token of a
/// stack. One AND, and no allocation, in a game with no such card.
#[inline]
pub(crate) fn draws_before_conniving<L: Layout>(
    game: &mut Game<'_, L>,
    conniver: ObjectRef<L>,
    player: Seat,
) -> Result<Vec<(Seat, L::Count)>, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::Connive) {
        return Ok(Vec::new());
    }
    let found = before_acting(
        game,
        ReplacementKind::Connive,
        (conniver, player),
        |r| match *r {
            Replacement {
                replaces: Replaced::Connive(filter),
                rewrite: Rewrite::DrawFirst(n),
            } => Some((*filter, n)),
            _ => None,
        },
    )?;
    (found.into_iter())
        .map(|(seat, n, tokens)| {
            let cards = u64::from(n).checked_mul(tokens);
            let cards = cards.and_then(L::Count::try_from_u64);
            Ok((seat, cards.ok_or_else(Full::here)?))
        })
        .collect()
}

/// The controller of each permanent whose effect of `kind` has them do something before `actor`
/// acts under the control of `player`, the number `read` finds in it, for a filter that accepts
/// `actor`, and how many tokens of a stack that permanent is, or 1.
#[cold]
#[inline(never)]
fn before_acting<L: Layout>(
    game: &mut Game<'_, L>,
    kind: ReplacementKind,
    (actor, player): (ObjectRef<L>, Seat),
    read: fn(&Replacement) -> Option<(Filter, u8)>,
) -> Result<Vec<(Seat, u32, u64)>, Full> {
    layers::refresh(game.state, game.table, game.sink)?;
    let (s, t) = (game.state(), game.table);
    let pick = |slot, _: &Ability, r: &Replacement| {
        let (filter, n) = read(r)?;
        let you = s.controller(slot);
        let words = s.words_of(slot);
        explorer_matches(s, t, filter, (actor, player), you, &words)
            .then(|| (you, u32::from(n), s.multiplicity(slot)))
    };
    let mut found = Vec::new();
    for (_, _, ability, first) in super::replacements(s, t, kind, pick) {
        crate::coverage::hit(ability);
        found.push(first);
    }
    Ok(found)
}
