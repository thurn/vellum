//! A sacrifice or a discard that a player gives so that an effect does not happen to them:
//! [`Effect::Unless`] with a choice between the two, [`Effect::LoseLifeUnlessEach`], which asks
//! it once for each of a number of times, and [`Effect::EachMayPay`], which has something happen
//! to those who gave nothing.
//!
//! Implements: none. Pays the costs of an effect, whose rule the parent module declares.
//!
//! The one question offers the permanents and the cards in hand together, and the end. A card
//! chosen is not revealed until it is discarded, so the pick is a hidden one
//! ([`choices::hidden_pick`], see CR 101.4). It is asked even when one object is offered,
//! since the player may always decline, and not at all when they have no permanent the cost
//! takes and no card in hand. Where a discard takes several cards, only a hand that holds as
//! many offers one, and the rest are chosen after the first.

use vellum_card::{
    Amount, Chosen, Cost, CostAction, CostPart, Effect, Filter, Measure, Players, Recipients,
};
use vellum_kernel::Number as _;

use crate::actions::{discard, sacrifice};
use crate::bitboard::Bitboard;
use crate::card::{Flow, Prompt, Purpose, Stop};
use crate::continuous::rule_change;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::game::life;
use crate::ids::Seat;
use crate::interpret::{Run, choices};
use crate::layout::Layout;
use crate::state::{Zone, ZoneKey};

use super::has_left;

/// Those of `from` that `filter` accepts for `player`, who pays the cost it describes. A filter
/// that names an object of the resolution, as "another nonland permanent" names the target it
/// leaves out, is read in the resolution's scene.
pub(super) fn accepted<L: Layout>(
    run: &Run<'_, '_, L>,
    player: Seat,
    filter: Filter,
    from: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    let scene = run.scene();
    if filter.compares_names() {
        return scene.passing_by_name(from, filter);
    }
    filter.select(run.state(), scene.t, from, player, &scene.words())
}

/// Asks `player` for one permanent to sacrifice or card to discard that one of `alternatives`
/// takes, none of them in `chosen`, as `prompt` says. None when they decline or have nothing
/// to be asked about. A token of a stack is chosen alone.
fn choose_either<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    alternatives: &[Cost],
    chosen: Bitboard<L::Slot>,
    prompt: Prompt,
) -> Result<Option<L::Slot>, Stop> {
    if rule_change::cant_cause_sacrifice(run.state(), run.scene().t, player, run.you()) {
        return Ok(None);
    }
    let state = run.state();
    let hand = state.only_cards(state.zone(ZoneKey::Of(player, Zone::Hand)));
    let controlled = state
        .in_zone(Zone::Battlefield)
        .filter(|slot| state.controller(slot) == player);
    // "Can't be sacrificed" (see CR 118.3).
    let controlled = run.sacrificable(controlled);
    let mut candidates = Bitboard::EMPTY;
    // The fewest cards in hand that a discard among them takes.
    let mut fewest = u32::MAX;
    for cost in alternatives {
        let [
            CostPart::Chosen(
                action,
                Chosen {
                    filter, measure, ..
                },
            ),
        ] = cost.parts()
        else {
            continue;
        };
        if *action == CostAction::Sacrifice {
            candidates |= accepted(run, player, *filter, controlled & !chosen);
            continue;
        }
        let takes = several(*measure);
        fewest = fewest.min(takes);
        let cards = accepted(run, player, *filter, hand & !chosen);
        // A player can't pay a cost without all of it (see CR 118.3).
        if run.state().unstacked(cards).count() >= takes {
            candidates |= cards;
        }
    }
    if candidates.is_empty() && run.state().unstacked(hand & !chosen).count() < fewest {
        return Ok(None);
    }
    let (game, resolution) = run.resolving();
    let Some(slot) = choices::hidden_pick(game, resolution, player, candidates, prompt)? else {
        return Ok(None);
    };
    if game.state.object(slot).zone() == Zone::Battlefield {
        return Ok(Some(crate::zones::tokens::stack::split_one(
            game.state, game.sink, slot,
        )?));
    }
    Ok(Some(slot))
}

/// How many cards a discard of `measure` takes.
fn several(measure: Measure) -> u32 {
    if let Measure::Count(n) = measure {
        u32::from(n)
    } else {
        1
    }
}

/// The cards `player` gives after `first`, a card of theirs, for a discard that takes several:
/// all of them, `first` among them.
fn rest_of_discard<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    alternatives: &[Cost],
    first: L::Slot,
) -> Result<Bitboard<L::Slot>, Stop> {
    let mut given = Bitboard::single(first);
    if run.state().object(first).zone() != Zone::Hand {
        return Ok(given);
    }
    let discard = alternatives.iter().find_map(|cost| match cost.parts() {
        [CostPart::Chosen(CostAction::Discard, chosen)] => Some(chosen),
        _ => None,
    });
    let Some(&Chosen {
        filter, measure, ..
    }) = discard
    else {
        return Ok(given);
    };
    while run.state().unstacked(given).count() < several(measure) {
        let state = run.state();
        let hand = state.only_cards(state.zone(ZoneKey::Of(player, Zone::Hand)));
        let left = accepted(run, player, filter, hand & !given);
        let (game, resolution) = run.resolving();
        given.insert(discard::choose_one_of(game, resolution, player, left)?);
    }
    Ok(given)
}

/// Discards the cards among `chosen`, then sacrifices the permanents among them. The rules do
/// both at once, so a replacement effect of a permanent sacrificed here still applies to the
/// cards discarded with it.
pub(crate) fn give_up<L: Layout>(
    run: &mut Run<'_, '_, L>,
    chosen: Bitboard<L::Slot>,
) -> Result<(), Stop> {
    let battlefield = run.state().in_zone(Zone::Battlefield);
    let mut hands = Bitboard::EMPTY;
    for player in run.in_turn_order(Players::EachPlayer) {
        hands |= run.state().zone(ZoneKey::Of(player, Zone::Hand));
    }
    discard::discard_batch(run, chosen & hands)?;
    let permanents = run.state().permanents_in(chosen & battlefield);
    if !permanents.is_empty() {
        sacrifice::sacrifice_all_by(run, permanents)?;
    }
    Ok(())
}

/// The sacrifice or discard of an [`Effect::Unless`] that takes either: whether `player` gave
/// one, so that `effect` does not happen.
#[cold]
#[inline(never)]
pub(super) fn unless_either<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &'static Effect,
    player: Seat,
    alternatives: &[Cost],
) -> Result<bool, Stop> {
    // The prompt says the life a decline loses, where that is what it does.
    let life = if let Effect::LoseLife {
        amount: Amount::Fixed(n),
        ..
    } = *effect
    {
        u16::from(n)
    } else {
        0
    };
    let prompt = Prompt::new(Purpose::SacrificeOrDiscard).most(1).count(life);
    let Some(slot) = choose_either(run, player, alternatives, Bitboard::EMPTY, prompt)? else {
        return Ok(false);
    };
    let given = rest_of_discard(run, player, alternatives, slot)?;
    discard::run_as_cost(run, given, |run| give_up(run, given))?;
    Ok(true)
}

/// [`Effect::LoseLifeUnlessEach`]: "For each [times], each [player] loses [life] life unless
/// that player [pays `cost`]." Each player in turn order makes every one of their choices,
/// never choosing an object twice; then all the sacrifices, discards and losses of life happen
/// (see [CR 101.4]): "Then the actions happen simultaneously." Each choice not made costs its
/// player `life` (see [CR 118.12a]): "[A player may do something else]. If [that player
/// doesn't], [do something]." A player loses all of theirs as one loss of life. `times` is
/// read as the ability resolves, and the objects chosen are kept only in this run of the
/// resolution, which a replay chooses again from its answers.
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
/// [CR 118.12a]: https://yawgatog.com/resources/magic-rules/#R11812a
#[cold]
#[inline(never)]
pub(crate) fn lose_life_unless_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    times: &'static Amount,
    life: u8,
    cost: Cost,
) -> Flow {
    let times = u64::try_from(run.scene().value(*times)?).unwrap_or(0);
    let alternatives: &[Cost] = if let [CostPart::OneOf(alternatives)] = cost.parts() {
        alternatives
    } else {
        std::slice::from_ref(&cost)
    };
    let mut chosen = Bitboard::EMPTY;
    let mut missed = [0u64; Seat::MAX];
    for player in run.in_turn_order(players) {
        if has_left(run.state(), player) {
            continue;
        }
        let mut given = 0;
        while given < times {
            let left = u16::try_from(times - given).unwrap_or(u16::MAX);
            let prompt = Prompt::new(Purpose::SacrificeOrDiscard)
                .most(left)
                .count(u16::from(life));
            let Some(slot) = choose_either(run, player, alternatives, chosen, prompt)? else {
                break;
            };
            chosen.insert(slot);
            given += 1;
        }
        missed[player as usize] = times - given;
    }
    run.game().sink.together();
    let done = act_at_once(run, players, chosen, life, &missed);
    run.game().sink.apart();
    done
}

/// [`Effect::EachMayPay`]: "Each [player] may [pay `cost`]. Then [`then_unpaid`]". Each player in
/// turn order chooses the one object they give, or nothing, against the same game; then every
/// sacrifice and discard happens (see [CR 101.4]): "Then the actions happen simultaneously." The
/// last instruction is carried out once, after them, with those who gave nothing as
/// [`Players::Unpaid`] (see [CR 118.12a]). A player who can give nothing is not asked and has not
/// paid, and one who has left the game is no longer a player to whom anything happens. An offer of
/// a sacrifice alone names nothing hidden, so it is asked as any optional sacrifice is
/// ([`sacrifice::optional_choice`]). Mana is paid as each player agrees to, before the next is
/// asked, and moves nothing that a later player's choice or the last instruction depends on.
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
/// [CR 118.12a]: https://yawgatog.com/resources/magic-rules/#R11812a
#[cold]
#[inline(never)]
pub(crate) fn each_may_pay<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    cost: Cost,
    then_unpaid: &'static Effect,
) -> Flow {
    // Whose permanents they are comes from the layer results.
    let game = run.game();
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    let alternatives: &[Cost] = if let [CostPart::OneOf(alternatives)] = cost.parts() {
        alternatives
    } else {
        std::slice::from_ref(&cost)
    };
    // The prompt says what a refusal costs, where that is damage to those who refuse.
    let damage = if let Effect::DealDamage {
        to: Recipients::Players(Players::Unpaid),
        amount,
    } = *then_unpaid
    {
        u16::try_from(run.scene().count_amount(amount)?).unwrap_or(u16::MAX)
    } else {
        0
    };
    let mut chosen = Bitboard::EMPTY;
    let mut unpaid = crate::PlayerSet::NOBODY;
    let discard_hand = matches!(cost.parts(), [CostPart::DiscardHand]);
    let you = run.you();
    for player in run.in_turn_order(players) {
        if has_left(run.state(), player) {
            continue;
        }
        if cost.parts().is_empty() {
            let (game, resolution) = run.resolving();
            let none = Bitboard::EMPTY;
            if !super::may_pay(game, resolution, player, cost.mana, super::UNLESS, none)? {
                unpaid.insert(player);
            }
            continue;
        }
        if discard_hand {
            let state = run.state();
            let hand = state.only_cards(state.zone(ZoneKey::Of(player, Zone::Hand)));
            if !hand.is_empty()
                && rule_change::cant_cause_discard(state, run.scene().t, player, you)
            {
                unpaid.insert(player);
            } else if crate::interpret::agrees(run, player)? {
                chosen |= hand;
            } else {
                unpaid.insert(player);
            }
            continue;
        }
        let prompt = Prompt::new(Purpose::SacrificeOrDiscard)
            .most(1)
            .count(damage);
        let given = if let [cost] = alternatives
            && let [CostPart::Chosen(CostAction::Sacrifice, Chosen { filter, other, .. })] =
                cost.parts()
        {
            sacrifice::optional_choice(run, player, *filter, *other)?
        } else {
            choose_either(run, player, alternatives, chosen, prompt)?
        };
        match given {
            Some(slot) => chosen.insert(slot),
            None => unpaid.insert(player),
        }
    }
    run.keep_unpaid(unpaid);
    run.noting_discards(|run| {
        run.game().sink.together();
        let given = discard::run_as_cost(run, chosen, |run| give_up(run, chosen));
        run.game().sink.apart();
        given?;
        Ok(crate::interpret::Outcome::acted_on(run.state(), chosen))
    })?;
    run.carry_out(then_unpaid)
}

/// What [`lose_life_unless_each`] does once every choice is made: the discards and sacrifices
/// of `chosen`, and `life` lost for each choice a player `missed`.
fn act_at_once<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    chosen: Bitboard<L::Slot>,
    life: u8,
    missed: &[u64; Seat::MAX],
) -> Flow {
    discard::run_as_cost(run, chosen, |run| give_up(run, chosen))?;
    for player in run.in_turn_order(players) {
        let amount = u64::from(life).saturating_mul(missed[player as usize]);
        if amount > 0 {
            let amount = L::Life::try_from_u64(amount).ok_or(Full::here())?;
            life::lose(run.game(), player, amount)?;
        }
    }
    Ok(())
}
