//! What happens at once after damage is prevented: life gained, tokens created, cards exiled, or
//! damage a spell deals.
//!
//! Implements: none. Part of the prevention effects that its parent module applies.

use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Reason;
use crate::replacement::event::Recipient;
use crate::state::{CounterKind, ObjectRef, Zone};
use crate::zones::counters::{self, Putter};
use crate::zones::tokens::stack::split_one;
use vellum_kernel::Number as _;
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::reference::Permanent;

use super::{Cards, On, Prevented};
use crate::bitboard::Bitboard;
use crate::layout::Queue as _;
use crate::state::State;

/// `player` exiles `amount` cards from the top of their library, or all of it where it holds
/// fewer (see CR 615.12).
pub(super) fn exile_top<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    amount: L::Count,
) -> Result<(), Full> {
    let held = u32::try_from(game.state.library(player).len()).unwrap_or(u32::MAX);
    let count = u32::try_from(amount.to_u64()).unwrap_or(u32::MAX).min(held);
    let top = crate::zones::library::top(game.state, player, count);
    crate::zones::move_all_by(game, player, top, Zone::Exile, Reason::Effect)
}

/// Puts `amount` counters of `kind` in all on the tokens of the stack `tokens` for combat damage
/// that was prevented, `lethal` of which would have killed each: that many on each token it could
/// have killed, and the rest on one more, or on one of them where it could have killed them all.
#[cold]
#[inline(never)]
pub(super) fn spread_counters<L: Layout>(
    game: &mut Game<'_, L>,
    tokens: Permanent<L>,
    (kind, amount): (CounterKind, L::Count),
    lethal: u64,
    you: Seat,
) -> Result<(), Full> {
    let count = |n| L::Count::try_from_u64(n).ok_or_else(Full::here);
    let (stack, total) = (tokens.slot(), amount.to_u64());
    let size = game.state.multiplicity(stack);
    let killed = size.min(total / lethal);
    let rest = total - killed * lethal;
    // The groups of tokens that get counters, and how many each of a group gets.
    let mut groups = Vec::new();
    if rest > 0 {
        let one = split_one(game.state, game.sink, stack)?;
        let each = if killed == size { lethal } else { 0 };
        groups.push((one, each + rest));
    }
    let full = killed - u64::from(rest > 0 && killed == size);
    if full > 0 {
        let left = game.state.multiplicity(stack);
        let slot = if full < left {
            game.state.split_token_stack(game.sink, stack, full)?
        } else {
            stack
        };
        groups.push((slot, lethal));
    }
    for (slot, each) in groups {
        let token = game.state.permanent_at(slot);
        let token = token.expect("a token split from a stack on the battlefield");
        counters::add(game, token, kind, count(each)?, Putter::effect(you))?;
    }
    Ok(())
}

/// The controller of the permanent with the ability gains life equal to the damage prevented, even
/// if that permanent has left since.
pub(super) fn gain_life<L: Layout>(game: &mut Game<'_, L>, row: &Cards<L>) -> Result<(), Full> {
    let amount = row.amount.to_layout().ok_or_else(Full::here)?;
    by_the_permanent(game, row, |game| {
        crate::game::life::gain(game, row.you, amount)
    })
}

/// The controller of the permanent with the ability creates one `token` for each 1 damage
/// prevented, all at the same time, even if that permanent has left since.
pub(super) fn create_tokens<L: Layout>(
    game: &mut Game<'_, L>,
    row: &Cards<L>,
    token: vellum_card::AddedToken,
) -> Result<(), Full> {
    use crate::zones::tokens;
    let what = tokens::predefined(game.table, token.0);
    by_the_permanent(game, row, |game| {
        tokens::create(
            game,
            row.you,
            what,
            row.amount,
            tokens::TokenEntry::default(),
        )
        .map(|_| ())
    })
}

/// Does what follows for `row` as something the permanent with the ability causes.
fn by_the_permanent<L: Layout>(
    game: &mut Game<'_, L>,
    row: &Cards<L>,
    does: impl FnOnce(&mut Game<'_, L>) -> Result<(), Full>,
) -> Result<(), Full> {
    if let Some(by) = row.by {
        game.sink.enter_source(|| by);
    }
    let done = does(game);
    if row.by.is_some() {
        game.sink.leave();
    }
    done
}

/// The spell deals new damage immediately after the prevention (CR 615.5), and is itself the
/// source of that damage (see CR 120.7). The target was checked on resolution (see CR 608.2b).
/// A zone change makes it a new object (see CR 400.7), even if the same card is back.
#[allow(
    clippy::disallowed_methods,
    reason = "the shield identifies its printed rider"
)]
pub(super) fn offer_damage<L: Layout>(
    game: &mut Game<'_, L>,
    row: &Cards<L>,
    on: On<L>,
    target: ObjectRef<L>,
) -> Result<(), Full> {
    use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
    use vellum_card::{Prompt, Purpose};
    let Some(spell) = row.by else { return Ok(()) };
    if row.amount.is_zero() || !can_be_dealt(game.state, target) {
        return Ok(());
    }
    crate::coverage::hit(&game.table.def(on.card).face(on.face).abilities[on.ability.index()]);
    let mut options = L::Queue::<Opt<L>, OPTIONS>::default();
    options.push(Opt::Yes)?;
    options.push(Opt::No)?;
    let count = u16::try_from(row.amount.to_u64()).unwrap_or(u16::MAX);
    let choice = Decision::options(
        row.you,
        DecisionKind::YesNo,
        options,
        Prompt::new(Purpose::MayDamage).count(count),
    )
    .about(Bitboard::single(target.slot));
    let answer = crate::replacement::answer(game.state, game.sink, &choice)?;
    if choice.candidates.option(answer) == Some(Opt::Yes) {
        spell_deals(game, spell, Recipient::Permanent(target), row.amount)?;
    }
    Ok(())
}

/// Whether damage can be dealt to `target`: it is on the battlefield as the object it was, and a
/// creature, a planeswalker or a battle now (see CR 120.1).
fn can_be_dealt<L: Layout>(s: &State<L>, target: ObjectRef<L>) -> bool {
    use vellum_card::Types;
    let dealt = Types::CREATURE.union(Types::PLANESWALKER);
    s.permanent(target).is_some()
        && s.derived(target.slot)
            .types
            .intersects(dealt.union(Types::BATTLE))
}

/// Has `spell` deal its damage after the original event (CR 615.5). Even when several sources
/// dealt that damage, this hit triggers on its own.
fn spell_deals<L: Layout>(
    game: &mut Game<'_, L>,
    spell: ObjectRef<L>,
    to: Recipient<L>,
    amount: L::Count,
) -> Result<(), Full> {
    let together = game.state.deals_at_once();
    game.state.set_dealing_at_once(false);
    game.sink.enter_source(|| spell);
    // Another shield may prevent part of this, and what it does comes after the rest is dealt.
    let mut prevented = Prevented::while_replacing(game.state);
    let kept = prevented.as_mut();
    let result = crate::combat::damage::dealt(game, spell, to, amount, false, false, kept);
    game.sink.leave();
    game.state.set_dealing_at_once(together);
    result?;
    prevented.map_or(Ok(()), |prevented| prevented.put(game))
}

/// "If damage is prevented this way, [this] deals that much damage to any target", or "to that source's
/// controller": the spell deals it to its second target or that player with no choice for anyone (see CR 615.5). The target was checked as the
/// spell resolved, so protection from being targeted gained since changes nothing. A permanent that
/// has left, or a player who has left the game, is dealt none.
#[allow(
    clippy::disallowed_methods,
    reason = "the shield identifies its printed rider"
)]
pub(super) fn deal_prevented<L: Layout>(
    game: &mut Game<'_, L>,
    row: &Cards<L>,
    on: Option<On<L>>,
    to: Recipient<L>,
) -> Result<(), Full> {
    let dealt = match to {
        Recipient::Permanent(target) => can_be_dealt(game.state, target),
        Recipient::Player(player) => game.state.players().contains(player),
    };
    let Some(spell) = row.by.filter(|_| dealt) else {
        return Ok(());
    };
    if let Some(on) = on {
        crate::coverage::hit(&game.table.def(on.card).face(on.face).abilities[on.ability.index()]);
    }
    spell_deals(game, spell, to, row.amount)
}
