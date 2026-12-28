//! Activating an outlet to pay a cost while a spell or ability resolves.
//!
//! Implements: none. Carries out an outlet's activation during a payment (CR 605.3a).

use crate::bitboard::Bitboard;
use crate::card::{ManaColor, ObjectAbility};
use crate::decision::Opt;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::mana::{self, Made, Paying};
use crate::profile::Payment;
use crate::resolution::Resolution;
use crate::state::FirstColors;
use crate::zones::tokens::stack::split_one;
use vellum_kernel::layout::PaymentCost;

use super::picks::forced_pick;
use super::{
    Keeps, color_decision, color_of, colors, evidence, outcome_keeping, paid_whole, pick_decision,
    takes, ways,
};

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
            next
        } else {
            let d = pick_decision(&ways, player, able, paid);
            let c = resolution.answer(game, &d)?;
            d.candidates.object(c).expect("an answer among the objects")
        };
        paid.insert(split_one(game.state, game.sink, next)?);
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
