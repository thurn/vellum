//! The dice one player rolls at one time, from the throw to the results that everything else reads:
//! the rolls that an effect has its controller ignore, and how the player who rolled changes a result:
//! what they pay to raise or lower it, and the base power or toughness they exchange it with.
//!
//! Implements: none. The parent module declares the rule these optional and ordered modifiers follow.
//!
//! Every question here comes before a die is settled, so nothing has triggered on a roll that is
//! ignored or on a result that is about to change. The questions go through the run's record of
//! answers ([`crate::replacement::answer`]), so that dice rolled for a cost or as a permanent
//! enters can ask them too.

use vellum_card::{
    Ability, DieAdjustmentPayment, Limit, ObjectAbility, Players, Prompt, Purpose, Replaced,
    Replacement, Rewrite, Types,
};

use crate::bitboard::Bitboard;
use crate::chance;
use crate::continuous::{layers, rule_change};
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::is_for;
use crate::fixed::Full;
use crate::game::{Game, designations, life};
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::chance::{extra_dice_ignore_lowest, may_choose};
use crate::replacement::event::ReplacementKind;
use crate::replacement::{self, lasting};
use crate::zones::counters;
use vellum_kernel::Number as _;
use vellum_kernel::effects::{Continuous, LayerChange};
use vellum_kernel::store::Duration;

/// The most dice that a roll offers one by one to be ignored. Of more dice, each number is offered
/// once, since dice that show the same number are interchangeable.
pub(super) const SEPARATE: usize = 20;

/// Which dice of a roll its player keeps, beyond those that effects ignore.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kept {
    /// Every die, the highest first.
    All,
    /// The highest alone: "ignore all but the highest roll".
    Highest,
    /// Both of two dice, in the order they were rolled.
    PairInOrder,
}

/// One die that landed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Die {
    /// What it shows ([CR 706.2](https://yawgatog.com/resources/magic-rules/#R7062)): "the number
    /// indicated on the top face of the die before any modifiers is the natural result."
    pub(super) natural: u8,
    /// What its player added to that.
    change: i64,
}

impl Die {
    /// Its result, before what the instruction itself adds or subtracts.
    pub(super) fn result(self) -> i64 {
        i64::from(self.natural) + self.change
    }
}

/// The dice a player rolled at one time.
#[derive(Clone, Debug)]
pub(super) struct Landed<L: Layout> {
    pub(super) player: Seat,
    pub(super) sides: u8,
    kept: Kept,
    pub(super) dice: Vec<Die>,
    /// Who has yet to ignore one of the dice, in order, each with the card whose effect says so.
    /// One player may be named twice.
    ignoring: Vec<(Seat, L::Card)>,
}

/// `player` rolls `count` dice, one or more, with `sides` faces, and one more for each effect that
/// says so. The lowest are ignored here, before anybody chooses which other die to ignore: whichever
/// of the two came first, the same dice could be left.
pub(super) fn throw<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    (count, sides): (i64, u8),
    kept: Kept,
) -> Result<Landed<L>, Full> {
    let lowest = extra_dice_ignore_lowest(game, player)?;
    let ignoring = if may_choose(game.table) {
        who_ignores(game, player)?
    } else {
        Vec::new()
    };
    let count = u16::try_from(count).map_err(|_| Full::here())?;
    let rolled = u16::try_from(ignoring.len())
        .ok()
        .and_then(|more| count.checked_add(more))
        .ok_or_else(Full::here)?;
    let naturals = if ignoring.is_empty() && (count == 1 || kept == Kept::Highest) {
        let ignored = u8::try_from(count - 1 + u16::from(lowest)).unwrap_or(u8::MAX);
        vec![chance::roll(game.state, game.sink, player, sides, ignored)?]
    } else {
        let in_order = count == 1 || kept == Kept::PairInOrder;
        naturals(game, player, sides, (rolled, lowest), in_order)?
    };
    let mut landed = Landed {
        player,
        sides,
        kept,
        dice: (naturals.into_iter())
            .map(|natural| Die { natural, change: 0 })
            .collect(),
        ignoring,
    };
    landed.order();
    Ok(landed)
}

/// What `count` dice of `player` come up as, once the `ignored` lowest of that many more are gone: in
/// the order they were rolled where `in_order` says so. A paused run records no more numbers than there
/// are dice, nor more than a die has faces.
pub(super) fn naturals<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    sides: u8,
    (count, ignored): (u16, u8),
    in_order: bool,
) -> Result<Vec<u8>, Full> {
    let (s, sink) = (&mut *game.state, &mut *game.sink);
    if in_order || count <= u16::from(sides) {
        return chance::roll_in_order(s, sink, player, sides, count, ignored);
    }
    let faces = chance::roll_several(s, sink, player, sides, count, ignored)?;
    Ok(((1..=sides).zip(&faces).rev())
        .flat_map(|(result, &shown)| std::iter::repeat_n(result, usize::from(shown)))
        .collect())
}

impl<L: Layout> Landed<L> {
    /// Puts the dice highest first, unless the order they were rolled in is kept.
    pub(super) fn order(&mut self) {
        if self.kept != Kept::PairInOrder {
            vellum_kernel::sorting::by_key(&mut self.dice, |die| std::cmp::Reverse(die.result()));
        }
    }

    /// Each player whose effect says so chooses a die to ignore ([CR 706.6]): "that roll is
    /// considered to have never happened." They see every die that is left, and dice that show the
    /// same number are options of their own.
    ///
    /// [CR 706.6]: https://yawgatog.com/resources/magic-rules/#R7066
    pub(super) fn ignore(&mut self, game: &mut Game<'_, L>) -> Result<(), Full> {
        for (chooser, source) in std::mem::take(&mut self.ignoring) {
            let place = self.ignored(game, chooser, source)?;
            self.dice.remove(place);
        }
        if self.kept == Kept::Highest {
            self.dice.truncate(1);
        }
        Ok(())
    }

    /// The place of the die that `chooser` ignores.
    #[cold]
    #[inline(never)]
    fn ignored(
        &self,
        game: &mut Game<'_, L>,
        chooser: Seat,
        source: L::Card,
    ) -> Result<usize, Full> {
        let mut offered = Vec::new();
        for (place, die) in self.dice.iter().enumerate() {
            let shown = |&other: &usize| self.dice[other].natural == die.natural;
            if self.dice.len() <= SEPARATE || !offered.iter().any(shown) {
                offered.push(place);
            }
        }
        let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
        for &place in &offered {
            options.push(Opt::Number(L::Count::from(self.dice[place].natural)))?;
        }
        let prompt = Prompt::ignore_die(self.player);
        let mut d = Decision::options(chooser, DecisionKind::Mode, options, prompt);
        // The prompt points at the permanent that says to ignore a die, if it is still there.
        let (s, t) = (game.state(), game.table);
        let says_so = |&&slot: &&L::Slot| {
            s.controller(slot) == chooser && s.definition(slot).record(t).0 == source
        };
        if let Some(&slot) = s.battlefield().iter().find(says_so) {
            d = d.about(Bitboard::single(slot));
        }
        let chosen = replacement::answer(game.state, game.sink, &d)?;
        Ok(offered
            .get(usize::from(chosen.index()))
            .copied()
            .unwrap_or(0))
    }

    /// The player who rolled may change results, where a permanent of theirs says so
    /// ([CR 706.2a]): "Modifiers may be optional and/or have associated costs." `modifier` is what
    /// the instruction adds to each die, which the questions count in. Of several permanents they
    /// choose which to apply next ([CR 706.2b]): "the player who rolled chooses one to apply". Each
    /// may change a die once, and is paid for as it does, so that what is left decides whether it
    /// can change another. The exchanges follow ([`Landed::exchange_each`]).
    ///
    /// [CR 706.2a]: https://yawgatog.com/resources/magic-rules/#R7062a
    /// [CR 706.2b]: https://yawgatog.com/resources/magic-rules/#R7062b
    pub(super) fn adjust(&mut self, game: &mut Game<'_, L>, modifier: i64) -> Result<(), Full> {
        if may_choose(game.table) {
            self.adjust_each(game, modifier)?;
            self.exchange_each(game, modifier)?;
        }
        Ok(())
    }

    #[cold]
    #[inline(never)]
    fn adjust_each(&mut self, game: &mut Game<'_, L>, modifier: i64) -> Result<(), Full> {
        // What has changed which die, and what the player will not use for this roll.
        let mut changed: Vec<(usize, L::Slot, ObjectAbility)> = Vec::new();
        let mut declined: Vec<(L::Slot, ObjectAbility)> = Vec::new();
        loop {
            let mut open = modifiers(game, self.player, self.sides)?;
            open.retain(|m| {
                m.change != Change::Exchange
                    && !declined.contains(&(m.slot, m.ability))
                    && (0..self.dice.len()).any(|die| !changed.contains(&(die, m.slot, m.ability)))
            });
            let slots: Vec<L::Slot> = open.iter().map(|m| m.slot).collect();
            let Some(next) = next_source(game, self.player, &slots)? else {
                break;
            };
            let next = open[next];
            let used = |die: usize| changed.contains(&(die, next.slot, next.ability));
            // Dice that differ in nothing are one option.
            let mut offered: Vec<usize> = Vec::new();
            for die in (0..self.dice.len()).filter(|&die| !used(die)) {
                let marks = |of: usize| {
                    (changed.iter())
                        .filter(move |&&(die, ..)| die == of)
                        .map(|&(_, slot, ability)| (slot, ability))
                };
                if !(offered.iter())
                    .any(|&other| self.dice[other] == self.dice[die] && marks(other).eq(marks(die)))
                {
                    offered.push(die);
                }
            }
            let Change::Pay(payment) = next.change else {
                unreachable!("only what is paid for is open")
            };
            let raise = self.raise(&offered, modifier);
            let prompt = Prompt::adjust_die(payment, raise);
            let Some(die) = self.die_to_change(game, &next, &offered, modifier, prompt)? else {
                declined.push((next.slot, next.ability));
                continue;
            };
            let up = self.direction(game, &next, die, modifier)?;
            next.pay(game, self.player, payment)?;
            self.dice[die].change += if up { 1 } else { -1 };
            crate::coverage::hit(next.rule);
            changed.push((die, next.slot, next.ability));
        }
        self.order();
        Ok(())
    }

    /// Each permanent that exchanges a result may do so once for the whole roll, in the order the
    /// player picks. An exchange comes after every change by an amount, with [CR 706.2b]'s second step
    /// done: "consider any effects that modify the result of a die roll by increasing or decreasing
    /// that result by a specified amount."
    ///
    /// [CR 706.2b]: https://yawgatog.com/resources/magic-rules/#R7062b
    fn exchange_each(&mut self, game: &mut Game<'_, L>, modifier: i64) -> Result<(), Full> {
        let mut asked: Vec<(L::Slot, ObjectAbility)> = Vec::new();
        loop {
            let mut open = modifiers(game, self.player, self.sides)?;
            open.retain(|m| m.change == Change::Exchange && !asked.contains(&(m.slot, m.ability)));
            let slots: Vec<L::Slot> = open.iter().map(|m| m.slot).collect();
            let Some(next) = next_source(game, self.player, &slots)? else {
                break;
            };
            let next = open[next];
            asked.push((next.slot, next.ability));
            // Dice that differ in nothing are one option.
            let mut offered: Vec<usize> = Vec::new();
            for die in 0..self.dice.len() {
                if !(offered.iter()).any(|&other| self.dice[other] == self.dice[die]) {
                    offered.push(die);
                }
            }
            self.exchange(game, &next, &offered, modifier)?;
        }
        self.order();
        Ok(())
    }

    /// The player may exchange the result of one die of `offered` with the base power or the base
    /// toughness of the permanent `with` is on (see CR 701.12a): the result, with the `modifier` that
    /// the instruction adds, becomes the base power or toughness from now on, and what that was becomes
    /// the result. An effect that set it earlier, even for a turn alone, has an earlier timestamp (see
    /// CR 613.7), and counters and other changes stay on top of the new number (see CR 613.4c).
    fn exchange(
        &mut self,
        game: &mut Game<'_, L>,
        with: &Modifier<L>,
        offered: &[usize],
        modifier: i64,
    ) -> Result<(), Full> {
        let prompt = Prompt::new(Purpose::ExchangeDie).most(self.raise(offered, modifier));
        let Some(die) = self.die_to_change(game, with, offered, modifier, prompt)? else {
            return Ok(());
        };
        let (s, t) = (game.state(), game.table);
        let Some(permanent) = s.permanent_at(with.slot) else {
            return Ok(());
        };
        let card = s.copiable(with.slot).record(t).0;
        let base = [
            s.base_power(t, with.slot).to_i64(),
            s.base_toughness(t, with.slot).to_i64(),
        ];
        let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
        for stat in [0, 1] {
            options.push(Opt::Number(L::Count::from(stat)))?;
        }
        let prompt = Prompt::exchange_base_stat(base[0], base[1]);
        let d = Decision::options(self.player, DecisionKind::Mode, options, prompt)
            .about(Bitboard::single(with.slot));
        let toughness = replacement::answer(game.state, game.sink, &d)?.index() == 1;
        let result = self.dice[die].result() + modifier;
        let new = L::Pt::try_from_i64(result).ok_or_else(Full::here)?;
        let (change, old) = if toughness {
            (LayerChange::SetBaseToughness(new), base[1])
        } else {
            (LayerChange::SetBasePower(new), base[0])
        };
        let effect = Continuous::Layer(permanent, change);
        (game.state).start_effect(card, effect, Duration::Indefinite)?;
        layers::refresh(game.state, game.table, game.sink)?;
        designations::check_permanents(game.state, game.table, game.sink)?;
        self.dice[die].change += old - result;
        crate::coverage::hit(with.rule);
        Ok(())
    }

    /// What is added to each result of `offered` in a question about them ([`raised`]).
    fn raise(&self, offered: &[usize], modifier: i64) -> u16 {
        let results = offered.iter().map(|&die| self.dice[die].result());
        results.min().map_or(0, |lowest| raised(lowest + modifier))
    }

    /// The die of `offered` whose result the player uses `with` to change, or none. The most of
    /// `prompt` is what every option is raised by.
    fn die_to_change(
        &self,
        game: &mut Game<'_, L>,
        with: &Modifier<L>,
        offered: &[usize],
        modifier: i64,
        prompt: Prompt,
    ) -> Result<Option<usize>, Full> {
        let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
        options.push(Opt::Done)?;
        for &die in offered {
            let result = self.dice[die].result() + modifier;
            options.push(Opt::Number(number::<L>(result, prompt.most)?))?;
        }
        let d = Decision::options(self.player, DecisionKind::Mode, options, prompt)
            .about(Bitboard::single(with.slot));
        let chosen = replacement::answer(game.state, game.sink, &d)?;
        // The end comes first.
        Ok((usize::from(chosen.index()).checked_sub(1)).and_then(|i| offered.get(i).copied()))
    }

    /// Whether the player raises the result of `die`, or lowers it.
    fn direction(
        &self,
        game: &mut Game<'_, L>,
        with: &Modifier<L>,
        die: usize,
        modifier: i64,
    ) -> Result<bool, Full> {
        let result = self.dice[die].result() + modifier;
        // One below it is an answer too.
        let raise = raised(result - 1);
        let count = u16::try_from(result + i64::from(raise)).map_err(|_| Full::here())?;
        let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
        for up in [1, 0] {
            options.push(Opt::Number(L::Count::from(up)))?;
        }
        let prompt = Prompt::new(Purpose::DieDirection).count(count).most(raise);
        let d = Decision::options(self.player, DecisionKind::Mode, options, prompt)
            .about(Bitboard::single(with.slot));
        let chosen = replacement::answer(game.state, game.sink, &d)?;
        Ok(d.candidates.option(chosen) == Some(Opt::Number(L::Count::from(1))))
    }
}

/// What is added to `lowest` and every result asked about with it so that none is below 0.
fn raised(lowest: i64) -> u16 {
    u16::try_from(lowest.min(0).unsigned_abs()).unwrap_or(u16::MAX)
}

/// `result` as an option's number ([`raised`]).
fn number<L: Layout>(result: i64, raise: u16) -> Result<L::Count, Full> {
    (u64::try_from(result + i64::from(raise)).ok())
        .and_then(L::Count::try_from_u64)
        .ok_or_else(Full::here)
}

/// The players who each ignore one of the dice `player` is about to roll, for the effects that wait
/// for this roll ([`Replacement::extra_die_you_ignore`]), all of which end with it. The player who
/// chooses is the one who controlled the ability, whatever became of it, and where that player has
/// left the game, the next in turn order (see [CR 800.4h]): "If a rule requires a player who has left
/// the game to make a choice, the next player in turn order makes that choice." The later of two
/// players sees what the earlier one left, so the player who rolls puts them in order (see
/// [CR 616.1]): "the affected player chooses one to apply".
///
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
/// [CR 800.4h]: https://yawgatog.com/resources/magic-rules/#R8004h
#[cold]
#[inline(never)]
fn who_ignores<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
) -> Result<Vec<(Seat, L::Card)>, Full> {
    let mut waiting = Vec::new();
    while let Some((source, timestamp, chooser)) =
        lasting::next_roll(game.state(), game.table, player)
    {
        game.state.use_up_lasting_replacement(source, timestamp);
        let chooser = if game.state().players().contains(chooser) {
            chooser
        } else {
            game.state().next_player(chooser)
        };
        waiting.push((chooser, source));
    }
    let mut ordered = Vec::new();
    while let Some(&(first, _)) = waiting.first() {
        let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
        for &(chooser, _) in &waiting {
            if !options.as_slice().contains(&Opt::Player(chooser)) {
                options.push(Opt::Player(chooser))?;
            }
        }
        let next = if options.len() == 1 {
            first
        } else {
            let prompt = Prompt::new(Purpose::ChoosePlayer);
            let d = Decision::options(player, DecisionKind::ChooseObject, options, prompt);
            let answer = replacement::answer(game.state, game.sink, &d)?;
            match d.candidates.option(answer) {
                Some(Opt::Player(chosen)) => chosen,
                _ => first,
            }
        };
        let at = waiting.iter().position(|&(chooser, _)| chooser == next);
        ordered.push(waiting.remove(at.unwrap_or(0)));
    }
    Ok(ordered)
}

/// How an ability lets the player who rolled change a result.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Change {
    /// By 1, for a payment ([`Rewrite::AdjustDie`]).
    Pay(DieAdjustmentPayment),
    /// Exchanging it with a base power or toughness ([`Rewrite::ExchangeDieWithBasePt`]).
    Exchange,
}

/// An ability that lets the player who rolled change a result.
#[derive(Clone, Copy)]
struct Modifier<L: Layout> {
    slot: L::Slot,
    ability: ObjectAbility,
    rule: &'static Ability,
    change: Change,
    once_each_turn: bool,
}

impl<L: Layout> Modifier<L> {
    /// Whether `player` can use it now. A permanent that is no creature has no power or toughness to
    /// exchange (see CR 208.3). A payment must be one they can make (see [CR 118.3]): "A player can't
    /// pay a cost without having the necessary resources to pay it fully." One to be done once each
    /// turn is spent only by paying, and a permanent that returns is a new object with its own (see CR 400.7).
    ///
    /// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
    fn is_open(&self, game: &Game<'_, L>, player: Seat) -> bool {
        let (s, t) = (game.state(), game.table);
        if self.once_each_turn && s.used_this_turn(t, self.slot, self.ability) {
            return false;
        }
        match self.change {
            Change::Exchange => s.types(t, self.slot).contains(Types::CREATURE),
            Change::Pay(DieAdjustmentPayment::Life(n)) => life::can_pay(s, t, player, n),
            Change::Pay(DieAdjustmentPayment::RemoveCounter(kind)) => {
                !s.counters_of(self.slot, kind).is_zero()
                    && !rule_change::permanent_cant_remove_counters(s, t, self.slot, kind)
            }
        }
    }

    /// `player` makes its `payment`.
    fn pay(
        &self,
        game: &mut Game<'_, L>,
        player: Seat,
        payment: DieAdjustmentPayment,
    ) -> Result<(), Full> {
        let object = game.state().object_ref(self.slot);
        if self.once_each_turn {
            (game.state).mark_limited_use(
                game.table,
                self.slot,
                Limit::OnceEachTurn,
                self.ability,
            )?;
        }
        game.sink.enter_source(|| object);
        let paid = match payment {
            DieAdjustmentPayment::Life(n) => life::pay(game, player, L::Life::from(n)),
            DieAdjustmentPayment::RemoveCounter(kind) => {
                counters::remove_from_object(game, object, kind, L::Count::ONE, Some(player))
            }
        };
        game.sink.leave();
        paid
    }
}

/// The abilities with which `player` could change a result of a die with `sides` faces now, in
/// battlefield order.
fn modifiers<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    sides: u8,
) -> Result<Vec<Modifier<L>>, Full> {
    layers::refresh(game.state, game.table, game.sink)?;
    let s = game.state();
    let pick = |slot, _: &'static Ability, r: &'static Replacement| {
        let Replaced::RollDie(players) = r.replaces else {
            return None;
        };
        let found = if let Rewrite::AdjustDie {
            payment,
            once_each_turn,
        } = r.rewrite
        {
            (Change::Pay(payment), once_each_turn)
        } else if r.rewrite == (Rewrite::ExchangeDieWithBasePt { sides }) {
            (Change::Exchange, false)
        } else {
            return None;
        };
        is_for(&players, player, s.controller(slot)).then_some(found)
    };
    Ok(
        replacement::replacements(s, game.table, ReplacementKind::DieChoice, pick)
            .map(|(slot, ability, rule, (change, once_each_turn))| Modifier {
                slot,
                ability,
                rule,
                change,
                once_each_turn,
            })
            .filter(|modifier| modifier.is_open(game, player))
            .collect(),
    )
}

/// The place among `sources`, the permanents of the abilities `player` could pay for now, of the one
/// they go on with: the only one, the one they pick of several, or none.
pub(super) fn next_source<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    sources: &[L::Slot],
) -> Result<Option<usize>, Full> {
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    options.push(Opt::Done)?;
    for &source in sources {
        // Two abilities of one permanent are used in turn.
        if !options.as_slice().contains(&Opt::Object(source)) {
            options.push(Opt::Object(source))?;
        }
    }
    if options.len() <= 2 {
        return Ok((!sources.is_empty()).then_some(0));
    }
    let prompt = Prompt::new(Purpose::DieModifier).most(1);
    let d = Decision::options(player, DecisionKind::ChooseObject, options, prompt);
    let answer = replacement::answer(game.state, game.sink, &d)?;
    Ok(match d.candidates.option(answer) {
        Some(Opt::Object(slot)) => sources.iter().position(|&source| source == slot),
        _ => None,
    })
}

/// Whether the player's effects name [`Players::You`] alone: the definition check holds it.
const _: () = assert!(matches!(
    Replacement::adjusts_die(DieAdjustmentPayment::Life(1)).replaces,
    Replaced::RollDie(Players::You)
));
