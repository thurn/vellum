//! "You may discard a card or sacrifice a land" and "you may discard a card or pay {2}" as an
//! effect resolves, and "unless that player sacrifices a creature or pays 3 life": one question
//! over the ways to pay.
//!
//! Implements: none. Pays one shape of the optional cost that the payment module declares.

use std::cell::Cell;

use vellum_card::{Ability, Chosen, Cost, CostAction, CostPart, Effect, Filter};
use vellum_kernel::UnsignedNumber as _;

use crate::actions::discard;
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::continuous::rule_change;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::Evaluate as _;
use crate::game::life;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::mana;
use crate::replacement::event::Event;
use crate::state::{Zone, ZoneKey};

/// The ways to pay that `ability` offers as it resolves, which the numbers of its
/// [`Purpose::MayPayEither`] question are the places of; none where it offers no such choice.
pub fn offered_costs(ability: &'static Ability) -> &'static [Cost] {
    let offered = Cell::new(&[][..]);
    for effect in ability.data_effects() {
        effect.any(&|instruction| {
            let costs = if let Effect::MayPay { cost, .. } = instruction
                && let [CostPart::OneOf(costs)] = cost.parts()
            {
                Some(*costs)
            } else if let Effect::Unless { cost, .. } = instruction {
                discard_or_mana_ways(cost)
                    .or_else(|| cost.sacrifice_or_life().map(|(ways, _)| ways))
                    .or_else(|| life_or_mana_ways(cost))
                    .or_else(|| cost.mana_choice())
            } else {
                None
            };
            if let Some(costs) = costs {
                offered.set(costs);
                return true;
            }
            false
        });
    }
    // Ward's cost is the ability's own, which its effect reads ([`StackEffect::Ward`]).
    //
    // [`StackEffect::Ward`]: vellum_card::StackEffect::Ward
    if offered.get().is_empty() {
        return discard_or_mana_ways(ability.cost()).unwrap_or(&[]);
    }
    offered.get()
}

/// The two ways of "discard a card or pay {2}", where `cost` is that choice.
fn discard_or_mana_ways(cost: &Cost) -> Option<&'static [Cost]> {
    cost.discard_or_mana()?;
    match cost.parts() {
        [CostPart::OneOf(ways)] => Some(ways),
        _ => None,
    }
}

/// The two ways of "pay {1} or 1 life", where `cost` is that choice.
fn life_or_mana_ways(cost: &Cost) -> Option<&'static [Cost]> {
    cost.life_or_mana()?;
    match cost.parts() {
        [CostPart::OneOf(ways)] => Some(ways),
        _ => None,
    }
}

/// The objects of `player` that pay `cost`: cards in hand to discard, or permanents to sacrifice.
/// None for mana.
fn able<L: Layout>(run: &mut Run<'_, '_, L>, player: Seat, cost: &Cost) -> Bitboard<L::Slot> {
    let [CostPart::Chosen(action, chosen)] = cost.parts() else {
        return Bitboard::EMPTY;
    };
    // "Spells and abilities your opponents control can't cause you to discard cards"
    // (see CR 118.3).
    let t = run.scene().t;
    let you = run.you();
    if *action == CostAction::Sacrifice {
        // `sacrificed_by` applies the rule about sacrifices itself.
        return super::sacrificing::sacrificed_by(run, player, chosen);
    }
    if rule_change::cant_cause_discard(run.state(), t, player, you) {
        return Bitboard::EMPTY;
    }
    let (game, resolution) = run.resolving();
    let words = resolution.words(game);
    let hand = game
        .state
        .only_cards(game.state.zone(ZoneKey::Of(player, Zone::Hand)));
    (chosen.filter).select(game.state, game.table, hand, player, &words)
}

/// `player` pays one of `costs`, each a discard, a sacrifice, mana or life, or none: they are
/// asked which ([`Purpose::MayPayEither`]), or to decline. A way is offered only where it can be
/// paid, and a player who can pay none is not asked (see CR 118.3). After choosing a discard or a
/// sacrifice they pick the object, and after choosing the mana they pay it, with no second
/// question. The outcome records whether they paid, for a following "if you do" or "when you
/// do".
#[cold]
#[inline(never)]
pub(in crate::casting::payment) fn may_pay_either<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    costs: &'static [Cost],
) -> Result<Outcome<L>, Stop> {
    let none = Bitboard::EMPTY;
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for (way, cost) in (0u8..).zip(costs) {
        let payable = if let [CostPart::Life(n)] = cost.parts() {
            let game = run.game();
            life::can_pay_total(game.state, game.table, player, L::Life::from(*n))
        } else if cost.parts().is_empty() {
            let game = run.game();
            let paying =
                mana::Paying::NOTHING.with_colorless(mana::has_colorless_symbol(&cost.mana));
            crate::casting::color_for_life::payable(
                game.state, game.table, player, cost.mana, none, paying,
            )?
        } else {
            !able(run, player, cost).is_empty()
        };
        if payable {
            list.push(Opt::Number(L::Count::from(way)))?;
        }
    }
    if list.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    list.push(Opt::Done)?;
    let prompt = Prompt::new(Purpose::MayPayEither);
    let decision = Decision::options(player, DecisionKind::Mode, list, prompt);
    let (game, resolution) = run.resolving();
    let answer = resolution.answer(game, &decision)?;
    let Some(Opt::Number(way)) = decision.candidates.option(answer) else {
        return Ok(Outcome::NOTHING);
    };
    let cost = &costs[usize::from(way.to_u8_saturating())];
    let [CostPart::Chosen(action, chosen)] = cost.parts() else {
        let (game, resolution) = run.resolving();
        if let [CostPart::Life(n)] = cost.parts() {
            life::pay(game, player, L::Life::from(*n))?;
        } else {
            super::super::pay(game, resolution, player, cost.mana)?;
        }
        game.sink.note(Event::ResolutionPayment {
            player,
            item: resolution.entry.clone(),
        });
        return Ok(Outcome {
            did: true,
            ..Outcome::NOTHING
        });
    };
    let objects = able(run, player, cost);
    let filter = described(costs, chosen);
    let (game, resolution) = run.resolving();
    let picked = if *action == CostAction::Sacrifice {
        let prompt = Prompt::new(Purpose::Sacrifice).most(1);
        let slot = resolution.described_by(filter, |resolution| {
            choices::pick(game, resolution, player, objects, prompt)
        })?;
        // One of a stack of like tokens.
        let slot = crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?;
        let picked = Bitboard::single(slot);
        super::pay_while_resolving(game, resolution, (*action, chosen), player, picked)?;
        picked
    } else {
        let card = resolution.described_by(filter, |resolution| {
            discard::choose_one_of(game, resolution, player, objects)
        })?;
        discard::as_cost(game, Bitboard::single(card), |game| {
            discard::discard_chosen(game, resolution, player, card)
        })?;
        Bitboard::single(card)
    };
    Ok(Outcome {
        did: true,
        ..Outcome::of(picked, 1)?
    })
}

/// The filter that the pick for `chosen` names. An instruction keeps one filter for its
/// questions, the first of `costs` that accepts only some objects; the pick for another way
/// names none.
fn described(costs: &[Cost], chosen: &Chosen) -> Filter {
    let kept = costs.iter().find_map(|cost| match cost.parts() {
        [CostPart::Chosen(_, Chosen { filter, .. })] if *filter != Filter::Any => Some(*filter),
        _ => None,
    });
    if kept == Some(chosen.filter) {
        chosen.filter
    } else {
        Filter::Any
    }
}
