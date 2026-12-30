//! Combat damage dealt to a stack of tokens that block together: which of them it is marked on.
//!
//! Implements: none. The damage module declares CR 120.

use vellum_card::Keywords;
use vellum_kernel::reference::Permanent;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::as_counters::deals_counters;
use super::records;
use crate::combat::stacks;
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::Layout;
use crate::state::ObjectRef;
use crate::table::Capability;

/// A stack of tokens dealt damage by a source with infect or wither, and how many -1/-1
/// counters each token gets in place of marked damage.
pub(super) type CountersOn<L> = Option<(Permanent<L>, <L as Layout>::Count)>;

/// The event of damage dealt to a stack of tokens, the tokens that were dealt it, and the
/// counters they get in place of it.
pub(super) type MarkedOnStack<L> = (vellum_kernel::event::Event<L>, Permanent<L>, CountersOn<L>);

/// Marks `amount` combat damage on a stacked creature (`multiplicity > 1`) by killing
/// `min(M, D / T)` tokens (or `min(M, D)` with deathtouch): peels the killed tokens into a doomed
/// stack with lethal damage marked while leaving the `M - killed` survivors undamaged. If `D` is
/// nonzero but less than one token's toughness, peels 1 token to carry the nonlethal damage.
/// From a source with infect or wither (`keywords`, see [`deals_counters`]) no damage is
/// marked: the last value names the stack that gets -1/-1 counters instead and how many each
/// token gets, which [`as_counters::damage_counters`] puts on it. The second value is the
/// stack of the tokens that were dealt the damage.
#[cold]
#[inline(never)]
pub(super) fn mark_stacked_blocker_damage<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    to: Permanent<L>,
    amount: L::Count,
    combat: bool,
    keywords: Keywords,
) -> Result<MarkedOnStack<L>, Full> {
    let slot = to.slot();
    let mult = game.state.multiplicity(slot);
    let deathtouch = keywords.contains(Keywords::DEATHTOUCH);
    let lethal_per_token = stacks::lethal_per_token(game.state(), game.table, slot, deathtouch);
    let total = amount.to_u64();
    let killed = mult.min(total / lethal_per_token);
    let (target, marked) = if killed == mult {
        (
            to,
            L::Count::try_from_u64(lethal_per_token).expect("lethal damage fits Large::Count"),
        )
    } else if killed > 0 {
        let doomed_slot = game.state.split_token_stack(game.sink, slot, killed)?;
        let doomed = game
            .state
            .permanent_at(doomed_slot)
            .expect("peeled doomed stack");
        (
            doomed,
            L::Count::try_from_u64(lethal_per_token).expect("lethal damage fits Large::Count"),
        )
    } else {
        let damaged_slot = game.state.split_token_stack(game.sink, slot, 1)?;
        let damaged = game
            .state
            .permanent_at(damaged_slot)
            .expect("peeled damaged token");
        (damaged, amount)
    };
    if game.table.can(Capability::ReadsDamageTaken) {
        (game.state).remember_damage_taken(target.slot(), marked)?;
    }
    if game.table.can(Capability::DamageTakenFrom) {
        records::note_damage_taken_from(game.state, source, target.slot(), marked)?;
    }
    records::note_damager(game, source, target.slot())?;
    let mut counters = None;
    let mut event = if deals_counters(keywords) {
        counters = Some((target, marked));
        game.state
            .damage_as_counters(source, target, marked, combat, deathtouch)?
    } else if deathtouch {
        game.state
            .mark_deathtouch_damage(source, target, marked, combat)?
    } else {
        game.state.mark_damage(source, target, marked, combat)?
    };
    if let vellum_kernel::event::Event::Damage {
        amount: ref mut event_amount,
        ..
    } = event
    {
        *event_amount = amount;
    }
    Ok((event, target, counters))
}

/// The most that one token of the stack `to` is dealt of the `amount` that
/// [`mark_stacked_blocker_damage`] gives the stack: lethal damage to each token in turn, and to the
/// last one what is left, if the damage reaches it.
#[cold]
#[inline(never)]
pub(super) fn most_on_one_token<L: Layout>(
    game: &Game<'_, L>,
    to: Permanent<L>,
    amount: L::Count,
    keywords: Keywords,
) -> u64 {
    let slot = to.slot();
    let tokens = game.state.multiplicity(slot);
    let deathtouch = keywords.contains(Keywords::DEATHTOUCH);
    let lethal = stacks::lethal_per_token(game.state, game.table, slot, deathtouch);
    let total = amount.to_u64();
    total
        .saturating_sub(lethal.saturating_mul(tokens.saturating_sub(1)))
        .max(total.min(lethal))
}
