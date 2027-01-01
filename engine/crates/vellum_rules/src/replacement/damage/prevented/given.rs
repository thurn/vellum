//! Permanents that change hands for damage that their own ability prevented: "prevent that damage and
//! an opponent of your choice gains control of it" ([`Rewrite::PreventAndGiveToOpponent`]).
//!
//! Implements: none. Part of the prevention effects that its parent module applies.
//!
//! [`Rewrite::PreventAndGiveToOpponent`]: vellum_card::Rewrite::PreventAndGiveToOpponent

use std::num::NonZeroU64;

use vellum_card::ChosenKind;
use vellum_kernel::Number as _;
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::stacks::TokenMultiplicity as _;

use super::follow_ups::dealt_tokens;
use super::{Prevented, lethal_to_each};
use crate::bitboard::Bitboard;
use crate::card::ObjectAbility;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::entering::choose;
use crate::state::ObjectRef;
use crate::zones::tokens::stack::apart;

/// A permanent that would be dealt damage and has the ability.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Given<L: Layout> {
    /// The permanent and its ability, which gives it away once for all the damage dealt at one time.
    on: ObjectRef<L>,
    ability: ObjectAbility,
    /// Its controller as the ability applied, who chooses the opponent.
    you: Seat,
    /// All the damage it would be dealt, and how much is lethal to each token of a stack
    /// ([`super::Row::lethal`]): only the tokens that would be dealt some change hands.
    amount: L::Count,
    lethal: Option<NonZeroU64>,
}

impl<L: Layout> Prevented<L> {
    /// Has an opponent gain control of the permanent `on`, whose `ability` applied to the damage `p`,
    /// once all the damage dealt at the same time has been dealt.
    pub(in super::super) fn give_away(
        &mut self,
        game: &Game<'_, L>,
        (on, ability): (L::Slot, ObjectAbility),
        p: &super::super::Damage<L>,
    ) -> Result<(), Full> {
        let s = game.state();
        let (on, you) = (s.object_ref(on), s.controller(on));
        let amount = crate::combat::stacks::scale_damage::<L>(p.amount, self.tokens);
        let lethal = lethal_to_each(game, p);
        if let Some(given) = (self.given.iter_mut()).find(|g| (g.on, g.ability) == (on, ability)) {
            given.amount = given.amount.checked_add(amount).ok_or_else(Full::here)?;
            given.lethal = given.lethal.min(lethal);
            return Ok(());
        }
        self.given.push(Given {
            on,
            ability,
            you,
            amount,
            lethal,
        });
        Ok(())
    }
}

/// Gives each permanent of `given` that is still on the battlefield to the opponent its controller
/// chooses. That happens at once, even while a spell or ability is resolving (see CR 615.5), so
/// more damage that it deals later is dealt under the new controller. Each token of a stack is a
/// permanent of its own, for which another opponent may be chosen.
pub(super) fn put<L: Layout>(game: &mut Game<'_, L>, given: &[Given<L>]) -> Result<(), Full> {
    for each in given {
        let Some(permanent) = game.state.permanent(each.on) else {
            continue;
        };
        let mut stacks = Bitboard::EMPTY;
        if let Some(lethal) = each.lethal {
            for (token, _) in dealt_tokens(game, permanent, each.amount, lethal.get())? {
                stacks.insert(token.slot());
            }
        } else {
            stacks.insert(permanent.slot());
        }
        let several = L::Multiplicity::SUPPORTED && game.state.opponents_of(each.you).count() > 1;
        for stack in stacks.one_per_stack().sorted(|slot| slot) {
            let mut tokens = Bitboard::single(stack);
            if several {
                tokens = apart(game.state, game.sink, tokens, u64::MAX)?;
            }
            for one in tokens.one_per_stack().sorted(|slot| slot) {
                give(game, one, each.you)?;
            }
        }
    }
    Ok(())
}

/// Has the opponent that `you` choose gain control of the permanent in `slot`. A player with one
/// opponent isn't asked.
fn give<L: Layout>(game: &mut Game<'_, L>, slot: L::Slot, you: Seat) -> Result<(), Full> {
    let chosen = choose::player(game.state, game.sink, slot, you, ChosenKind::Opponent)?;
    let Some(ChosenValue::Player(opponent)) = chosen else {
        return Ok(());
    };
    let Some(permanent) = game.state.permanent_at(slot) else {
        return Ok(());
    };
    let by = game.state.object_ref(slot);
    game.sink.enter_source(|| by);
    let done = crate::continuous::control::give_for_good(game, permanent, opponent);
    game.sink.leave();
    done
}
