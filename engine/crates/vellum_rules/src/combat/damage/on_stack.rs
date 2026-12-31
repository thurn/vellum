//! Combat damage dealt to a stack of tokens that block together: which of them it is marked on.
//!
//! Implements: none. The damage module declares CR 120.

use vellum_card::Keywords;
use vellum_kernel::reference::Permanent;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::as_counters::deals_counters;
use super::records;
use super::shared_shield::ASKED_APART;
use super::{Recipient, source_abilities};
use crate::combat::stacks;
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::Layout;
use crate::replacement::Damage;
use crate::replacement::Preventable;
use crate::replacement::event::Dealers;
use crate::state::ObjectRef;
use crate::table::Capability;
use crate::zones::tokens::stack::split_one;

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
    (amount, dealers): (L::Count, vellum_kernel::event::Dealers<L>),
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
    if game.table.can(Capability::AddsUpDamageFrom) {
        records::note_damage_from_others(game.state, game.table, source, target.slot(), marked)?;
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
    if counters.is_none() && game.table.can(Capability::MarksDamageBySource) {
        // No token was dealt more by one source than each token of a stack that attacks deals.
        let one = L::Count::try_from_u64(dealers.each(total)).ok_or_else(Full::here)?;
        let marks = (marked.min(one), vellum_kernel::event::Dealers::ONE);
        records::note_marked_by(game.state, source, target.slot(), marks, combat)?;
    }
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

/// The damage of each source and how many tokens deal it to its assigned recipient.
pub(super) type CombatAssignment<L> = (ObjectRef<L>, Recipient<L>, <L as Layout>::Count, u64);

/// The combat damage a player may take is offered for each token hit, up to the same
/// stack size as noncombat damage. Assign the shares of each source before replacing
/// any of them, so a token can be asked about all its incoming damage at once.
/// See [CR 510.2](https://yawgatog.com/resources/magic-rules/#R5102): "all combat damage that's been assigned is dealt simultaneously."
pub(super) fn combat_shares<L: Layout>(
    game: &mut Game<'_, L>,
    assigned: impl Iterator<Item = CombatAssignment<L>>,
) -> Result<Vec<Damage<L>>, Full> {
    let mut apart: Vec<(ObjectRef<L>, Vec<ObjectRef<L>>)> = Vec::new();
    let mut shares = Vec::new();
    for (source, to, per_token, mult) in assigned {
        let total = stacks::scale_damage::<L>(per_token, mult);
        if total.is_zero() {
            continue;
        }
        let proposal = Damage {
            source,
            to,
            amount: total,
            dealers: Dealers::of(mult, per_token.to_u64()),
            combat: true,
            preventable: Preventable::Yes,
            shielded: false,
        };
        if let Recipient::Permanent(stack) = to
            && game.state().permanent(stack).is_some()
        {
            let already = apart.iter().position(|(of, _)| *of == stack);
            let separated = already.map_or(0, |at| apart[at].1.len() as u64);
            let tokens = game.state().multiplicity(stack.slot) + separated;
            if (2..=ASKED_APART).contains(&tokens) {
                let tokens = usize::try_from(tokens).expect("the prompt limit fits usize");
                let tokens_apart = match already {
                    Some(at) => &mut apart[at].1,
                    None => &mut apart.push_mut((stack, Vec::new())).1,
                };
                let (keywords, _) = source_abilities(game.state(), game.table(), source);
                let lethal = stacks::lethal_per_token(
                    game.state(),
                    game.table(),
                    stack.slot,
                    keywords.contains(Keywords::DEATHTOUCH),
                );
                let mut left = total.to_u64();
                for at in 0..tokens {
                    if left == 0 {
                        break;
                    }
                    let last = at + 1 == tokens;
                    let one = if last {
                        stack
                    } else if let Some(&one) = tokens_apart.get(at) {
                        one
                    } else {
                        let slot = split_one(game.state, game.sink, stack.slot)?;
                        let one = game.state().object_ref(slot);
                        tokens_apart.push(one);
                        one
                    };
                    let amount = if last { left } else { left.min(lethal) };
                    keep_share(
                        &mut shares,
                        Damage {
                            to: Recipient::Permanent(one),
                            ..proposal
                        },
                        per_token.to_u64(),
                        total.to_u64() - left,
                        amount,
                    );
                    left -= amount;
                }
                continue;
            }
        }
        shares.push(proposal);
    }
    Ok(shares)
}

/// A share can start partway through a source token's damage. Keep that part
/// separate so the remaining dealers still have their original per-token damage.
fn keep_share<L: Layout>(
    shares: &mut Vec<Damage<L>>,
    proposal: Damage<L>,
    each: u64,
    start: u64,
    amount: u64,
) {
    let mut keep = |amount, each, first| {
        shares.push(Damage {
            amount: L::Count::try_from_u64(amount).expect("part of the assigned damage"),
            dealers: Dealers::dividing(amount, each, first),
            ..proposal
        });
    };
    let offset = start % each;
    let head = if offset == 0 {
        0
    } else {
        amount.min(each - offset)
    };
    if head != 0 {
        keep(head, head, start / each);
    }
    if amount > head {
        keep(amount - head, each, (start + head) / each);
    }
}
