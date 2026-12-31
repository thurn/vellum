//! Dice that the player who rolled them pays to roll again, right after they landed
//! ([`Rewrite::PaidRerollOnce`]).
//!
//! Implements: none. The parent module declares the rule these optional modifiers follow.
//!
//! The dice that effects ignore are gone by then, and nothing has added to a result yet or triggered
//! on one. Only what a die comes up as last is settled.

use vellum_card::{
    Ability, Limit, ManaCost, ObjectAbility, Prompt, Purpose, Replaced, Replacement, Rewrite,
};
use vellum_kernel::UnsignedNumber as _;

use super::landed::{Landed, SEPARATE, naturals, next_source};
use crate::bitboard::Bitboard;
use crate::casting::payment;
use crate::continuous::layers;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::is_for;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::chance::may_choose;
use crate::replacement::event::ReplacementKind;
use crate::replacement::{self};

/// The entries of the run's record kept free for what comes with a choice of dice: its end, and how
/// the mana is paid.
const SPARE: usize = 4;

/// An ability that lets the player who rolled pay to roll dice again.
#[derive(Clone, Copy)]
struct Reroll<L: Layout> {
    slot: L::Slot,
    ability: ObjectAbility,
    rule: &'static Ability,
    generic: u8,
}

impl<L: Layout> Landed<L> {
    /// The player who rolled may pay to roll any of their dice again, where a permanent of theirs says
    /// so ([CR 706.2b]): "First, consider any effects that modify the result of a die roll by rerolling
    /// that die." Of several permanents they choose which to use next, and each may roll again what
    /// another did.
    ///
    /// [CR 706.2b]: https://yawgatog.com/resources/magic-rules/#R7062b
    pub(super) fn reroll(&mut self, game: &mut Game<'_, L>) -> Result<(), Full> {
        if may_choose(game.table) {
            self.reroll_each(game)?;
        }
        Ok(())
    }

    #[cold]
    #[inline(never)]
    fn reroll_each(&mut self, game: &mut Game<'_, L>) -> Result<(), Full> {
        let mut declined: Vec<(L::Slot, ObjectAbility)> = Vec::new();
        loop {
            let mut open = rerolls(game, self.player)?;
            open.retain(|r| !declined.contains(&(r.slot, r.ability)));
            let slots: Vec<L::Slot> = open.iter().map(|r| r.slot).collect();
            let Some(next) = next_source(game, self.player, &slots)? else {
                break;
            };
            let next = open[next];
            let dice = self.dice_to_reroll(game, &next)?;
            if dice.is_empty() {
                declined.push((next.slot, next.ability));
                continue;
            }
            next.pay(game, self.player)?;
            let count = u16::try_from(dice.len()).map_err(|_| Full::here())?;
            let results = naturals(game, self.player, self.sides, (count, 0), false)?;
            for (die, natural) in dice.into_iter().zip(results) {
                self.dice[die].natural = natural;
            }
            self.order();
            crate::coverage::hit(next.rule);
            // What they would not use for the dice as they were, they may use for these.
            declined.clear();
        }
        Ok(())
    }

    /// The places of the dice that the player pays `with` to roll again, in order, or none where they
    /// decline. They take one after another, and of dice that show the same number any one is as good
    /// as another, so each number is offered once. Of more dice than a paused run could record one by
    /// one, an answer takes all that show the number, and a run that has recorded much already offers
    /// no more of them than it can still record.
    fn dice_to_reroll(&self, game: &mut Game<'_, L>, with: &Reroll<L>) -> Result<Vec<usize>, Full> {
        let numbers = |of: &[usize]| {
            let mut shown: Vec<usize> = Vec::new();
            for &die in of {
                if !(shown.iter()).any(|&other| self.dice[other].natural == self.dice[die].natural)
                {
                    shown.push(die);
                }
            }
            shown
        };
        let mut left: Vec<usize> = (0..self.dice.len()).collect();
        let room = game.sink.asking.room();
        let fits = |answers: usize, dice: usize| {
            answers + dice.min(usize::from(self.sides)) + SPARE <= room
        };
        let all = left.len();
        let together = all > SEPARATE || !fits(all, all) && fits(numbers(&left).len(), all);
        let mut answers = 0;
        let mut taken: Vec<usize> = Vec::new();
        while !left.is_empty() {
            let mut offered = numbers(&left);
            // Dice whose new results the record could not hold are left as they are.
            offered.retain(|&die| {
                let shows = |&&other: &&usize| self.dice[other].natural == self.dice[die].natural;
                let more = if together {
                    left.iter().filter(shows).count()
                } else {
                    1
                };
                fits(answers + 1, taken.len() + more)
            });
            if offered.is_empty() {
                break;
            }
            let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
            options.push(Opt::Done)?;
            for &die in &offered {
                options.push(Opt::Number(L::Count::from(self.dice[die].natural)))?;
            }
            let prompt = Prompt::new(Purpose::RerollDice)
                .cost(ManaCost::generic(with.generic))
                .count(u16::try_from(taken.len()).map_err(|_| Full::here())?);
            let d = Decision::options(self.player, DecisionKind::Mode, options, prompt)
                .about(Bitboard::single(with.slot));
            let answer = replacement::answer(game.state, game.sink, &d)?;
            let Some(Opt::Number(number)) = d.candidates.option(answer) else {
                break;
            };
            answers += 1;
            let number = number.to_u8_saturating();
            let mut found = false;
            left.retain(|&die| {
                let take = self.dice[die].natural == number && (together || !found);
                if take {
                    found = true;
                    taken.push(die);
                }
                !take
            });
        }
        taken.sort_unstable();
        Ok(taken)
    }
}

impl<L: Layout> Reroll<L> {
    /// `player` pays for it, activating mana abilities if they must ([CR 706.2a]): "If a modifier has
    /// an associated mana cost, the player who rolled has the chance to activate mana abilities before
    /// applying it." It is used up for the turn before the mana is paid, whatever paying it does.
    ///
    /// [CR 706.2a]: https://yawgatog.com/resources/magic-rules/#R7062a
    fn pay(&self, game: &mut Game<'_, L>, player: Seat) -> Result<(), Full> {
        (game.state).mark_limited_use(game.table, self.slot, Limit::OnceEachTurn, self.ability)?;
        let cost = ManaCost::generic(self.generic);
        payment::pay_apart(game, player, (self.slot, self.ability), self.rule, cost)
    }
}

/// The abilities with which `player` could pay to roll dice again now, in battlefield order. One used
/// this turn is not among them, though a permanent that returns is a new object with its own (see
/// CR 400.7), nor is one they lack the mana for (see [CR 118.3]): "A player can't pay a cost without having
/// the necessary resources to pay it fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
fn rerolls<L: Layout>(game: &mut Game<'_, L>, player: Seat) -> Result<Vec<Reroll<L>>, Full> {
    layers::refresh(game.state, game.table, game.sink)?;
    let (s, t) = (game.state(), game.table);
    let pick = |slot, _: &'static Ability, r: &'static Replacement| match *r {
        Replacement {
            replaces: Replaced::RollDie(players),
            rewrite: Rewrite::PaidRerollOnce(generic),
        } if is_for(&players, player, s.controller(slot)) => Some(generic),
        _ => None,
    };
    let mut open = Vec::new();
    for (slot, ability, rule, generic) in
        replacement::replacements(s, t, ReplacementKind::DieChoice, pick)
    {
        if !s.used_this_turn(t, slot, ability)
            && payment::payable_apart(s, t, player, ManaCost::generic(generic))?
        {
            open.push(Reroll {
                slot,
                ability,
                rule,
                generic,
            });
        }
    }
    Ok(open)
}
