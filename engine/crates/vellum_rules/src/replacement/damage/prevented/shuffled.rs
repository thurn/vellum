//! Permanents shuffled into their owners' libraries for damage that an ability prevented: "prevent
//! that damage and that creature's owner shuffles it into their library"
//! ([`Rewrite::PreventAndShuffleIntoLibrary`]).
//!
//! Implements: none. Part of the prevention effects that its parent module applies.
//!
//! [`Rewrite::PreventAndShuffleIntoLibrary`]: vellum_card::Rewrite::PreventAndShuffleIntoLibrary

use std::num::NonZeroU64;

use vellum_kernel::Number as _;

use super::follow_ups::dealt_tokens;
use super::{Prevented, lethal_to_each};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Reason;
use crate::state::{ObjectRef, Zone};

/// A permanent that would be dealt the damage of a permanent with the ability.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Away<L: Layout> {
    /// The permanent with the ability, and its controller as it applied.
    by: (ObjectRef<L>, Seat),
    /// The permanent to shuffle away, and its owner, who shuffles even if it has left by then
    /// (see CR 701.24c).
    on: ObjectRef<L>,
    owner: Seat,
    /// All the damage it would be dealt, and how much is lethal to each token of a stack
    /// ([`super::Row::lethal`]): only the tokens that would be dealt some are shuffled away.
    amount: L::Count,
    lethal: Option<NonZeroU64>,
}

impl<L: Layout> Prevented<L> {
    /// Has the owner of `on`, which the permanent in `by` would deal the damage `p`, shuffle it into
    /// their library once all the damage dealt at the same time has been dealt.
    pub(in super::super) fn shuffle_away(
        &mut self,
        game: &Game<'_, L>,
        by: L::Slot,
        on: ObjectRef<L>,
        p: &super::super::Damage<L>,
    ) -> Result<(), Full> {
        let s = game.state();
        let Some(owner) = s.object(on.slot).owner() else {
            return Ok(());
        };
        let amount = crate::combat::stacks::scale_damage::<L>(p.amount, self.tokens);
        let lethal = lethal_to_each(game, p);
        if let Some(away) = self.shuffled.iter_mut().find(|away| away.on == on) {
            away.amount = away.amount.checked_add(amount).ok_or_else(Full::here)?;
            away.lethal = away.lethal.min(lethal);
            return Ok(());
        }
        self.shuffled.push(Away {
            by: (s.object_ref(by), s.controller(by)),
            on,
            owner,
            amount,
            lethal,
        });
        Ok(())
    }
}

/// Puts the permanents of `shuffled` into their owners' libraries, all at once as the damage they
/// were to be dealt was (see [CR 510.2]), and then has each of those owners shuffle once, in turn
/// order. One that has left the battlefield stays where it is, and its owner shuffles all the same
/// (see [CR 701.24c]): "If an effect would cause a player to shuffle one or more specific objects into a
/// library, that library is shuffled even if none of those objects are in the zone they're expected
/// to be in or an effect causes all of those objects to be moved to another zone or remain in their
/// current zone."
///
/// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
/// [CR 701.24c]: https://yawgatog.com/resources/magic-rules/#R70124c
pub(super) fn put<L: Layout>(game: &mut Game<'_, L>, shuffled: &[Away<L>]) -> Result<(), Full> {
    let Some(first) = shuffled.first() else {
        return Ok(());
    };
    let (mut moving, mut owners) = (Bitboard::EMPTY, PlayerSet::NOBODY);
    for away in shuffled {
        owners.insert(away.owner);
        let Some(permanent) = game.state.permanent(away.on) else {
            continue;
        };
        if let Some(lethal) = away.lethal {
            for (token, _) in dealt_tokens(game, permanent, away.amount, lethal.get())? {
                moving.insert(token.slot());
            }
        } else {
            moving.insert(permanent.slot());
        }
    }
    let (by, you) = first.by;
    game.sink.enter_source(|| by);
    let done = shuffle_in(game, you, moving, owners);
    game.sink.leave();
    done
}

/// Moves `moving` to their owners' libraries for `you`, and has `owners` shuffle.
fn shuffle_in<L: Layout>(
    game: &mut Game<'_, L>,
    you: Seat,
    moving: Bitboard<L::Slot>,
    owners: PlayerSet,
) -> Result<(), Full> {
    if !moving.is_empty() {
        crate::zones::move_all_by(game, you, moving, Zone::Library, Reason::Effect)?;
    }
    let libraries = if game.state.shares_zones() {
        1
    } else {
        usize::MAX
    };
    for player in game.state.players_in_turn_order(owners).take(libraries) {
        crate::actions::shuffle::shuffle(game, player)?;
    }
    Ok(())
}
