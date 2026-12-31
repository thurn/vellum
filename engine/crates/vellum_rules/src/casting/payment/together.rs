//! What several players may each give so that an effect does not happen to them: "each opponent
//! discards two cards unless they discard a nonland card". Every player makes their choices in
//! turn order, and then what they chose happens at once (see [CR 101.4]).
//!
//! Implements: none. Pays the costs of an effect, whose rule the parent module declares.
//!
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014

use vellum_card::{Chosen, Cost, CostAction, CostPart, Effect, Measure};

use crate::actions::{discard, sacrifice};
use crate::bitboard::Bitboard;
use crate::card::{Part, Prompt, Purpose, Stop};
use crate::continuous::rule_change;
use crate::filter::Filter;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Run, choices};
use crate::layout::Layout;
use crate::resolution::Resolution;
use crate::state::Zone;

use super::has_left;

/// A cost of an [`Effect::Unless`] whose objects are chosen before any player gives theirs.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Given {
    /// The sacrifice of this many permanents the filter accepts.
    Sacrifice(Filter, u8),
    /// The discard of one card the filter accepts.
    Discard(Filter),
}

impl Given {
    /// What `cost` has a player give, if it is a sacrifice or a discard and nothing else.
    pub(crate) fn of(cost: Cost) -> Option<Given> {
        if !cost.mana.is_zero() {
            return None;
        }
        match cost.parts() {
            [
                CostPart::Chosen(
                    CostAction::Sacrifice,
                    Chosen {
                        zone: Zone::Battlefield,
                        filter,
                        other: false,
                        measure: Measure::Count(n),
                    },
                ),
            ] if *n > 0 => Some(Given::Sacrifice(*filter, *n)),
            [
                CostPart::Chosen(
                    CostAction::Discard,
                    Chosen {
                        zone: Zone::Hand,
                        filter,
                        other: false,
                        measure: Measure::Count(1),
                    },
                ),
            ] => Some(Given::Discard(*filter)),
            _ => None,
        }
    }

    /// Asks `player` whether to give this so that `effect` does not happen, and returns the
    /// objects they chose, none of them in `chosen`, or `None` if they give nothing.
    pub(crate) fn choose<L: Layout>(
        self,
        run: &mut Run<'_, '_, L>,
        effect: &'static Effect,
        player: Seat,
        chosen: Bitboard<L::Slot>,
    ) -> Result<Option<Bitboard<L::Slot>>, Stop> {
        match self {
            Given::Sacrifice(filter, n) => choose_unless_sacrifices(run, player, filter, n, chosen),
            Given::Discard(_) if has_left(run.state(), player) => Ok(None),
            Given::Discard(filter) => {
                let card = super::choose_unless_discards(run, effect, player, filter, chosen)?;
                Ok(card.map(Bitboard::single))
            }
        }
    }
}

/// The cards `player` chooses to discard to `effect`, which they gave nothing to avoid, if it is
/// a discard by that player: a choice of theirs like the others, made before the next player's
/// and among the cards not `chosen` already.
/// `None` for any other effect.
pub(crate) fn choose_consequence<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &'static Effect,
    player: Seat,
    chosen: Bitboard<L::Slot>,
) -> Result<Option<Bitboard<L::Slot>>, Stop> {
    match super::discards_of(run, effect, player)? {
        Some(n) => {
            let (game, resolution) = run.resolving();
            discard::choose_cards(game, resolution, player, n.into(), chosen).map(Some)
        }
        None => Ok(None),
    }
}

/// Offers a sacrifice only if the player can pay ([CR 118.3]): "A player can't pay
/// a cost without having the necessary resources to pay it fully." Returns the chosen
/// permanents without sacrificing them yet, so callers that ask multiple players in turn
/// order (see [CR 101.4]) can collect every choice against the same battlefield before
/// sacrificing them simultaneously. The question is the sacrifice's own, a yes or no
/// ([`Part::Whether`]) about the permanents a yes picks among, as Arena asks "Sacrifice
/// two permanents?" over Decline and a count of those picked.
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
fn choose_unless_sacrifices<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    filter: Filter,
    n: u8,
    excluded: Bitboard<L::Slot>,
) -> Result<Option<Bitboard<L::Slot>>, Stop> {
    if has_left(run.state(), player)
        || rule_change::cant_cause_sacrifice(run.state(), run.scene().t, player, run.you())
    {
        return Ok(None);
    }
    let state = run.state();
    let controlled = state
        .in_zone(Zone::Battlefield)
        .filter(|slot| state.controller(slot) == player)
        & !excluded;
    let controlled = run.sacrificable(controlled);
    let candidates = super::either::accepted(run, player, filter, controlled);
    let (game, resolution) = run.resolving();
    if n > 1 {
        return choose_unless_sacrifices_several(game, resolution, player, candidates, n);
    }
    let prompt = Prompt::new(Purpose::Sacrifice).most(1);
    let Some(slot) = choices::may_pick(game, resolution, player, candidates, prompt)? else {
        return Ok(None);
    };
    let slot = crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?;
    Ok(Some(Bitboard::single(slot)))
}

/// Offers and immediately performs the sacrifice of an [`Effect::Unless`] for one player.
#[cold]
#[inline(never)]
pub(super) fn unless_sacrifices<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    filter: Filter,
    n: u8,
) -> Result<bool, Stop> {
    let Some(chosen) = choose_unless_sacrifices(run, player, filter, n, Bitboard::EMPTY)? else {
        return Ok(false);
    };
    let permanents = run.state().permanents_in(chosen);
    sacrifice::sacrifice_all_by(run, permanents)?;
    Ok(true)
}

/// Offers and immediately performs a blight cost of an [`Effect::Unless`] or ward trigger
/// (see [CR 701.68a]): "To 'blight N' means to put N -1/-1 counters on a creature you control."
/// A player who controls no creature that can receive -1/-1 counters can't pay the cost
/// (see [CR 702.21a], see [CR 118.3]).
///
/// [CR 701.68a]: https://yawgatog.com/resources/magic-rules/#R70168a
/// [CR 702.21a]: https://yawgatog.com/resources/magic-rules/#R70221a
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(super) fn unless_blights<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    n: u8,
) -> Result<bool, Stop> {
    if has_left(run.state(), player) {
        return Ok(false);
    }
    let (game, resolution) = run.resolving();
    let (s, t) = (game.state(), game.table());
    let candidates: Bitboard<L::Slot> = s.permanents().slots().filter(|slot| {
        s.controller(slot) == player
            && s.types(t, slot).contains(vellum_card::Types::CREATURE)
            && !rule_change::permanent_cant_get_counters(
                s,
                t,
                slot,
                crate::state::CounterKind::MinusOne,
            )
    });
    let prompt = Prompt::new(Purpose::Blight).count(u16::from(n)).most(1);
    let Some(slot) = choices::may_pick(game, resolution, player, candidates, prompt)? else {
        return Ok(false);
    };
    let slot = crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?;
    let creature = game
        .state
        .permanent_at(slot)
        .expect("a creature on the battlefield");
    // Blighting to pay ward is a cost, not an effect (see CR 701.68a).
    crate::zones::counters::add(
        game,
        creature,
        crate::state::CounterKind::MinusOne,
        n.into(),
        crate::zones::counters::Putter::other(player),
    )?;
    Ok(true)
}

/// Chooses `n` of `candidates`, more than one, to sacrifice all at once as one cost
/// (see CR 701.21a): asked only when `player` has that many (CR 118.3), as a yes or no about
/// the candidates, then a pick of each.
#[cold]
#[inline(never)]
fn choose_unless_sacrifices_several<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    candidates: Bitboard<L::Slot>,
    n: u8,
) -> Result<Option<Bitboard<L::Slot>>, Stop> {
    let prompt = Prompt::new(Purpose::Sacrifice).most(n.into());
    let whether = prompt.part(Part::Whether);
    if game.state.each_token(candidates).count() < u64::from(n)
        || !choices::yes_no(game, resolution, player, whether, candidates)?
    {
        return Ok(None);
    }
    // Each pick takes one token of a stack, and the rest of the stack stays to be picked.
    let mut chosen = Bitboard::EMPTY;
    for _ in 0..n {
        let left = candidates & !chosen;
        let slot = choices::pick(game, resolution, player, left, prompt)?;
        chosen.insert(crate::zones::tokens::stack::split_one(
            game.state, game.sink, slot,
        )?);
    }
    Ok(Some(chosen))
}
