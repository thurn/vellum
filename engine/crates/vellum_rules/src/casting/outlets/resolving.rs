//! Activating an outlet to pay a cost while a spell or ability resolves.
//!
//! Implements: none. Carries out an outlet's activation during a payment (CR 605.3a).

use crate::bitboard::Bitboard;
use crate::card::{ManaColor, ManaCost, ObjectAbility, Part, Prompt, Purpose};
use crate::decision::{OPTIONS, Opt};
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _, index};
use crate::mana::{self, Made, Paying, Plans};
use crate::profile::Payment;
use crate::resolution::Resolution;
use crate::state::{FirstColors, State};
use crate::zones::tokens::answered;
use crate::zones::tokens::stack::split_one;
use vellum_kernel::Number as _;
use vellum_kernel::layout::PaymentCost;

use super::picks::forced_pick;
use super::{
    Found, Keeps, color_decision, color_of, colors, evidence, is_outlet, manual_options_keeping,
    outcome_keeping, paid_life, paid_whole, pick_decision, step_options, takes, ways,
};
use crate::casting::mana_payment;

/// Asks `player` for the objects and the colors of the outlet that ability `outlet.1` of the
/// permanent in `outlet.0` is, each leaving `remaining` payable, and activates it. `paying` is
/// what the resolving payment is for. It isn't read from the stack, which the resolving entry
/// has left and which may hold nothing.
pub(super) fn activate_resolving<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    (slot, ability): (L::Slot, ObjectAbility),
    remaining: PaymentCost<L>,
    paying: Paying<L>,
    keeps: Keeps<'_, L>,
) -> crate::card::Flow {
    let t = game.table;
    let payment = game.state.profile().payment;
    let greedy = payment == Payment::Greedy;
    let mut paid = Bitboard::EMPTY;
    let o = loop {
        let none = Bitboard::EMPTY;
        let ways = ways(game.state, t, player, slot, ability, paid, none, paying);
        if let Some((o, n)) = evidence::collecting(&ways) {
            let options = evidence::options(game.state, t, player, o, n, paid, remaining, keeps)?;
            let option = if let Some(option) = evidence::forced(options.as_slice(), greedy) {
                option
            } else {
                let d = mana::outlet_evidence(player, n, options);
                let c = resolution.answer(game, &d)?;
                d.candidates.option(c).expect("an answer among the options")
            };
            let Opt::Object(next) = option else {
                break *o;
            };
            paid.insert(next);
            continue;
        }
        if let Some(o) = paid_whole(&ways, paid, false) {
            break *o;
        }
        let able = takes(game.state, t, &ways, paid, remaining, keeps)?;
        let next = if let Some(next) = forced_pick(game.state, &ways, able, paid, greedy) {
            split_one(game.state, game.sink, next)?
        } else {
            let d = pick_decision(&ways, player, able, paid);
            let c = resolution.answer(game, &d)?;
            answered::object(game.state, game.sink, &d, c)?.expect("an answer among the objects")
        };
        paid.insert(next);
    };
    let mut first = FirstColors::NONE;
    let made = loop {
        if o.printed.is_for_chosen_player() {
            let (s, sink) = (&*game.state, &mut *game.sink);
            break super::payees::choose(s, t, sink, player, &o, paid, remaining, keeps)?;
        }
        let colors = colors(game.state, t, &o, paid, first, remaining, keeps)?;
        let color = if greedy || colors.is_power_of_two() {
            ManaColor::ALL[colors.trailing_zeros() as usize]
        } else {
            let d = color_decision(t, player, colors, Bitboard::single(slot))?;
            let c = resolution.answer(game, &d)?;
            color_of(d.candidates.option(c))
        };
        if let Some(made) = Made::chosen(o.printed, first, color) {
            break made;
        }
        first = first.with(color);
    };
    let product = if payment == Payment::Manual {
        None
    } else {
        outcome_keeping(game.state, t, &o, paid, made, remaining, keeps)?
            .expect("an offered outlet has an outcome that pays the cost")
            .0
    };
    let (s, sink) = (&mut *game.state, &mut *game.sink);
    sink.enter_action(player);
    let done = mana::activate_outlet(s, t, sink, slot, ability, paid, made, product);
    sink.leave();
    done?;
    Ok(())
}

/// `player` pays `cost` while a spell or ability resolves ([`super::payment::pay`]), where
/// they control an outlet: by hand under [`Payment::Manual`], else by plan, with the outlets
/// and the mana abilities of the permanents they could sacrifice among the options. Each
/// option keeps the rest payable, so the loop ends with the cost paid.
pub(in crate::casting) fn pay_resolving<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cost: PaymentCost<L>,
    paying: Paying<L>,
) -> Result<[L::Mana; mana::KINDS], crate::card::Stop> {
    let (t, none) = (game.table, Bitboard::EMPTY);
    let payment = game.state.profile().payment;
    let greedy = payment == Payment::Greedy;
    let mut remaining = cost;
    let mut spent = [L::Mana::ZERO; mana::KINDS];
    loop {
        let mut plans = Plans::default();
        let matched = crate::continuous::rule_change::as_paid(game.state, t, player, remaining)?;
        let keeps = |after: &State<L>, left: PaymentCost<L>| {
            let printed = crate::continuous::rule_change::unpaid(remaining, matched, left);
            let cost = crate::continuous::rule_change::as_paid(after, t, player, printed)?;
            mana::payable(after, t, player, cost, Bitboard::EMPTY, paying)
        };
        let mut as_paid = matched;
        let option = if payment == Payment::Manual {
            if remaining.is_zero() {
                return Ok(spent);
            }
            let options =
                manual_options_keeping(game.state, t, player, matched, none, paying, &keeps)?;
            let step = Prompt::new(Purpose::Mana).cost(remaining.prompt_cost());
            crate::interpret::choices::pay(game, resolution, player, options.as_slice(), step)?
        } else {
            plans =
                mana::plans_matching(game.state, t, player, &mut as_paid, none, paying, |cost| {
                    mana::plans(game.state, t, game.sink, player, cost, none, greedy, paying)
                })?;
            let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
            for i in 0..plans.len() {
                options.push(Opt::Plan(index::<L>(i)))?;
            }
            if !greedy || options.is_empty() {
                step_options(
                    game.state,
                    t,
                    player,
                    matched,
                    none,
                    paying,
                    &keeps,
                    Found::All(&mut options),
                )?;
                paid_life::options(game.state, t, player, matched, &keeps, &mut options)?;
            }
            if let Some(option) = mana_payment::taken_alone(game.state, t, &options, greedy) {
                option
            } else {
                let step = Prompt::new(Purpose::Mana)
                    .cost(cost.prompt_cost())
                    .part(Part::Plan);
                crate::interpret::choices::pay(game, resolution, player, options.as_slice(), step)?
            }
        };
        let (s, sink) = (&mut *game.state, &mut *game.sink);
        if let Opt::Plan(i) = option {
            let plan = plans.get(i.into()).expect("an offered plan");
            sink.enter_action(player);
            let paid = mana::pay(s, t, sink, player, as_paid, Bitboard::EMPTY, plan, paying);
            sink.leave();
            let paid = paid?;
            for (total, &n) in spent.iter_mut().zip(&paid) {
                *total = total.checked_add(n).ok_or(crate::fixed::Full::here())?;
            }
            return Ok(spent);
        }
        if let Opt::Activate { slot, ability } = option
            && is_outlet(s, t, slot, ability)
        {
            let game = &mut *game;
            let outlet = (slot, ability);
            activate_resolving(game, resolution, player, outlet, matched, paying, &keeps)?;
        } else {
            let owed = if payment == Payment::Manual {
                matched
            } else {
                ManaCost::default()
            };
            let option = mana::ManualOption::from_opt(option).expect("a manual payment option");
            sink.enter_action(player);
            let left = mana::manual_pay(s, t, sink, player, owed, option, paying);
            sink.leave();
            let (unpaid, color) = left?;
            if let Some(color) = color {
                spent[color.index()] = spent[color.index()]
                    .checked_add(L::Mana::ONE)
                    .ok_or(crate::fixed::Full::here())?;
            }
            if payment == Payment::Manual {
                remaining = crate::continuous::rule_change::unpaid(remaining, matched, unpaid);
            }
        }
    }
}
