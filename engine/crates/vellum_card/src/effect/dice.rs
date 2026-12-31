//! Rolling dice and their results table ([`Effect::RollDie`]), and dice rolled by several players or
//! kept as a group ([`ChoiceEffect::RollGroup`]).
//!
//! # `RollGroup`
//!
//! "Each player rolls a d20. If one or more opponents had the highest result, ...": each of
//! `players` rolls `count` dice with `sides` faces, all of them at one time ([CR 101.4]), and then
//! `then` runs once in the same resolution ([CR 706.3b]). An effect that ignores a lowest roll adds
//! its die to the group of the player it is for ([CR 706.6]). With `highest_only`, "ignore all but
//! the highest roll", each player retains one die. `bonus` is what the instruction adds to a
//! player's roll ([CR 706.2]), once for the whole group, and `count` and `bonus` are read once,
//! before any die is rolled.
//!
//! In `then`, [`Amount::ThatMany`] is the one roller's total: the results retained and `bonus`, or
//! 0 with no dice to roll. With several rollers it is the highest total. The players tied for the
//! highest result are [`Players::HighestRollers`], whom only this resolution knows.
//!
//! # `ResultTable`
//!
//! "Roll a d20 and add that spell's mana value. 1—14 | ... 15+ | ...": the results table of a group
//! ([`ChoiceEffect::ResultTable`]) is one of the instructions of its `then`. It finds its row with
//! the total that the group retained, `bonus` included, whatever the instructions between the roll
//! and the table did ([CR 706.3a]). So a bonus can carry the total past the die's highest face, and
//! a total of 0, as of a group with no dice, is in no row. In the row, [`Amount::ThatMany`] is that
//! total.
//!
//! # `RollToVisit`
//!
//! "Roll to visit your Attractions" ([CR 701.52a]): each of the players, in turn order from the active
//! player, rolls a six-sided die, also one who controls no Attraction, and every Attraction they
//! control with the final result lit up is visited, all of them before anything triggers. It is a roll
//! like any other to what triggers on dice or changes a result. The outcome is the last result, 0 if it
//! was less.
//!
//! # `ClaimPrize`
//!
//! "Claim the prize!", then in a paragraph of its own "Prize — [effect]" ([CR 702.159b]): "This text
//! is part of its visit ability. To claim the prize of an Attraction, perform the actions listed after
//! the long dash." The actions are carried out in the same resolution, each as far as it can be, and
//! then the ability's controller has claimed the prize once ([`crate::Trigger::claims_prize`]).
//!
//! # `AssignPair`
//!
//! "Roll two d12 and choose one result. This deals damage equal to that result to each creature.
//! Then create a number of Treasure tokens equal to the other result": in the `then` of a group of
//! two dice that one player rolls, with no bonus, the controller chooses one of the two results
//! (see CR 608.2d). `first` begins with it as [`Amount::ThatMany`], and once that is done `other`
//! begins with the result left, whatever `first` came to. The results are offered highest first,
//! in the order in which the dice are shown, and two equal results ask nothing. The pair is then
//! used up.
//!
//! # `StoreRollResults`
//!
//! "Roll five six-sided dice and store those results on it": the ability's controller rolls `count`
//! dice with `sides` faces at one time, and `object`, the ability's own permanent, notes the kind of
//! each die and its final result ([CR 706.8a]), after those stored before. The dice are rolled even
//! once that permanent has left, and then nothing is stored. The results are public, stay through
//! a change of control or a loss of abilities, and are gone once the permanent leaves.
//!
//! # `RerollStoredResults`
//!
//! "You may reroll any number of this creature's stored results": the ability's controller chooses
//! which, none included, as the instruction is reached. Those of one kind of die are rolled at one
//! time, and each new result takes the place of an old one ([CR 706.8b]): "If one kind of die is
//! noted for more than one of those results, roll that many of that kind of die." An old roll is
//! no roll of this turn, and each new one is.
//!
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
//! [CR 701.52a]: https://yawgatog.com/resources/magic-rules/#R70152a
//! [CR 702.159b]: https://yawgatog.com/resources/magic-rules/#R702159b
//! [CR 706.2]: https://yawgatog.com/resources/magic-rules/#R7062
//! [CR 706.3a]: https://yawgatog.com/resources/magic-rules/#R7063a
//! [CR 706.3b]: https://yawgatog.com/resources/magic-rules/#R7063b
//! [CR 706.6]: https://yawgatog.com/resources/magic-rules/#R7066
//! [CR 706.8a]: https://yawgatog.com/resources/magic-rules/#R7068a
//! [CR 706.8b]: https://yawgatog.com/resources/magic-rules/#R7068b

use super::{Amount, ChoiceEffect, Effect, Players};
use crate::{Replaced, Replacement, Rewrite};

/// [`Effect::RollDie`]: "[player] rolls a d[sides]." and its results table, all one ability
/// (see CR 706.3b). An empty table is a roll whose result only a later instruction reads.
/// With `subtract`, that amount is subtracted from the natural result (CR 706.2b); if the
/// final result is 0 or less, `zero_or_less` runs instead of any table row.
#[derive(Clone, Copy, Debug)]
pub struct Roll {
    pub player: &'static Players,
    /// "Roll X six-sided dice": how many, for a roll whose rows are tallies
    /// ([`DieResult::is_tally`]). `None` rolls one die and reads its result against the table.
    pub dice: Option<&'static Amount>,
    pub sides: u8,
    /// Optional amount subtracted from the natural roll (CR 706.2b).
    pub subtract: Option<&'static Amount>,
    /// Instructions run if the modified result is 0 or less.
    pub zero_or_less: &'static [Effect],
    /// The table's rows, in order from the lowest result.
    pub results: &'static [DieResult],
}

/// [`Rewrite::EnterWithRolledCounters`]: "As this creature enters, roll X d6. It enters with a
/// number of +1/+1 counters on it equal to the total of those results."
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ReplacementRoll {
    /// How many dice: a number, or [`Amount::X`], which is 0 for a permanent that was not cast
    /// (see CR 107.3m). With no dice nobody rolls, and it enters with no counters.
    pub count: &'static Amount,
    pub sides: u8,
}

/// What [`Rewrite::AdjustDie`] has the player who rolled pay to raise or lower a result by 1. "Modifiers
/// may be optional and/or have associated costs" ([CR 706.2a]).
///
/// [CR 706.2a]: https://yawgatog.com/resources/magic-rules/#R7062a
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DieAdjustmentPayment {
    /// "You may pay [N] life."
    Life(u8),
    /// "You may remove a [kind] counter from this [permanent]."
    RemoveCounter(crate::CounterKind),
}

impl Roll {
    /// The amount the roll itself reads: how many dice, or what is subtracted from one. No
    /// roll has both (see `check::dice::die_table`).
    pub(crate) const fn amount(&self) -> Option<&'static Amount> {
        match self.dice {
            Some(_) => self.dice,
            None => self.subtract,
        }
    }
}

/// The dice of a [`ChoiceEffect::RollGroup`], and what follows from their results.
#[derive(Clone, Copy, Debug)]
pub struct GroupRoll {
    /// Who rolls, each for themselves.
    pub players: Players,
    /// How many dice each of them rolls.
    pub count: Amount,
    pub sides: u8,
    /// What the instruction adds to each player's roll, or `Fixed(0)`.
    pub bonus: Amount,
    /// "Ignore all but the highest roll."
    pub highest_only: bool,
    /// What is done once, after all the rolls.
    pub then: &'static [Effect],
}

/// One row of a results table ([CR 706.3a]): "Each list item or striation includes possible
/// results and an effect associated with those results ... Each one means 'If the result was
/// in this range, [effect].'" A row printed "N1—N2" covers `low` to `high`, both included,
/// and a row printed "N+" has no upper end, so its `high` is `u8::MAX` ([`row_up`]).
///
/// [CR 706.3a]: https://yawgatog.com/resources/magic-rules/#R7063a
#[derive(Clone, Copy, Debug)]
pub struct DieResult {
    pub low: u8,
    pub high: u8,
    /// "For each odd result": the row runs once if any die kept is of this parity, with
    /// "that many" being how many are. [`Parity::Any`] counts every die in the row's range
    /// ([`each_result`]). `None` is a row of a table, read by its range.
    pub each: Option<Parity>,
    /// "If you rolled 6 exactly seven times": the row of a roll of several dice runs once if
    /// exactly this many of the results kept are in its range. `None` everywhere else.
    pub times: Option<u8>,
    /// What the row does, in order.
    pub effect: &'static [Effect],
}

impl DieResult {
    /// Whether the row reads all the results of several dice together, not one die's.
    pub const fn is_tally(&self) -> bool {
        self.each.is_some() || self.times.is_some()
    }

    /// Whether a row of several dice counts a die with the result `result`. A change to a result
    /// ([`Rewrite::AdjustDie`]) can take it to 0, which is even, or below. A row of odd or of even
    /// results has no range to narrow it. In any other, a result past 255 is where 255 is and one
    /// below 0 where 0 is.
    pub const fn counts(&self, result: i64) -> bool {
        match self.each {
            Some(Parity::Odd) => result.rem_euclid(2) == 1,
            Some(Parity::Even) => result.rem_euclid(2) == 0,
            Some(Parity::Any) | None => {
                let result = if result < 0 {
                    0
                } else if result > u8::MAX as i64 {
                    u8::MAX
                } else {
                    result.to_le_bytes()[0]
                };
                self.holds(result)
            }
        }
    }
}

/// Which results of several dice a tally row counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parity {
    Odd,
    Even,
    /// Either: a row of [`each_result`], which its range alone narrows.
    Any,
}

impl DieResult {
    /// Whether a roll of `result` falls in this row.
    pub const fn holds(&self, result: u8) -> bool {
        self.low <= result && result <= self.high
    }
}

/// [`DieResult`]: "[low]—[high] | [effect]".
pub const fn row(low: u8, high: u8, effect: &'static [Effect]) -> DieResult {
    DieResult {
        low,
        high,
        each: None,
        times: None,
        effect,
    }
}

/// [`DieResult`]: "[low]+ | [effect]", a row with no upper end.
pub const fn row_up(low: u8, effect: &'static [Effect]) -> DieResult {
    DieResult {
        low,
        high: u8::MAX,
        each: None,
        times: None,
        effect,
    }
}

/// [`DieResult`]: "For each odd result, [effect].", where [effect] is written with
/// [`Amount::ThatMany`] for how many results are odd.
pub const fn each_odd(effect: &'static [Effect]) -> DieResult {
    tally(Parity::Odd, effect)
}

/// [`DieResult`]: "For each even result, [effect].", as [`each_odd`].
pub const fn each_even(effect: &'static [Effect]) -> DieResult {
    tally(Parity::Even, effect)
}

/// [`DieResult`]: "If you rolled [result] exactly [times] times, [effect].", of the dice one
/// instruction rolled, as Luck Bobblehead says. `times` is one or more.
pub const fn rolled_exactly(result: u8, times: u8, effect: &'static [Effect]) -> DieResult {
    assert!(
        times > 0,
        "a roll without the result says so in another way"
    );
    DieResult {
        low: result,
        high: result,
        each: None,
        times: Some(times),
        effect,
    }
}

/// [`DieResult`]: "For each result of N, [effect].", of the results from `low` to `high`, both
/// included, written with [`Amount::ThatMany`] for how many they are. From 0 to `u8::MAX` it runs
/// once for any roll of dice.
pub const fn each_result(low: u8, high: u8, effect: &'static [Effect]) -> DieResult {
    DieResult {
        low,
        high,
        each: Some(Parity::Any),
        times: None,
        effect,
    }
}

const fn tally(parity: Parity, effect: &'static [Effect]) -> DieResult {
    DieResult {
        low: 1,
        high: u8::MAX,
        each: Some(parity),
        times: None,
        effect,
    }
}

impl Effect {
    /// "Roll a d[sides]." and its results table, rolled by the ability's controller, as
    /// Arcane Investigator, Delina, Wild Mage and Component Pouch say:
    /// `Effect::roll_d(20, &[row(1, 9, &[...]), row(10, 20, &[...])])`.
    pub const fn roll_d(sides: u8, results: &'static [DieResult]) -> Effect {
        Effect::RollDie(crate::Roll {
            player: &Players::You,
            dice: None,
            sides,
            subtract: None,
            zero_or_less: &[],
            results,
        })
    }

    /// "Roll a d[sides] and subtract [subtract]. If the result is 0 or less, `zero_or_less`."
    /// followed by its results table (CR 706.2b), as The Deck of Many Things says.
    pub const fn roll_d_minus(
        sides: u8,
        subtract: &'static Amount,
        zero_or_less: &'static [Effect],
        results: &'static [DieResult],
    ) -> Effect {
        Effect::RollDie(crate::Roll {
            player: &Players::You,
            dice: None,
            sides,
            subtract: Some(subtract),
            zero_or_less,
            results,
        })
    }

    /// "Roll [dice] d[sides]." and what each result does, as Clown Car says:
    /// `Effect::roll_dice(&Amount::X, 6, &[each_odd(&[...]), each_even(&[...])])`. With no rows,
    /// only what triggers on a roll reads the results, as Mr. House, President and CEO's do.
    pub const fn roll_dice(
        dice: &'static Amount,
        sides: u8,
        results: &'static [DieResult],
    ) -> Effect {
        Effect::RollDie(crate::Roll {
            player: &Players::You,
            dice: Some(dice),
            sides,
            subtract: None,
            zero_or_less: &[],
            results,
        })
    }

    /// "[Players] each roll a d[sides].", and what follows from the results
    /// ([`ChoiceEffect::RollGroup`]), as Chaos Dragon says.
    pub const fn each_rolls_d(players: Players, sides: u8, then: &'static [Effect]) -> Effect {
        Effect::Choice(ChoiceEffect::RollGroup(GroupRoll {
            players,
            count: Amount::Fixed(1),
            sides,
            bonus: Amount::Fixed(0),
            highest_only: false,
            then,
        }))
    }

    /// "Roll a d[sides] and add [bonus].", and what follows ([`ChoiceEffect::RollGroup`]), as
    /// Gale's Redirection and Wyll's Reversal say with an [`Effect::result_table`].
    pub const fn roll_d_plus(sides: u8, bonus: Amount, then: &'static [Effect]) -> Effect {
        Effect::Choice(ChoiceEffect::RollGroup(GroupRoll {
            players: Players::You,
            count: Amount::Fixed(1),
            sides,
            bonus,
            highest_only: false,
            then,
        }))
    }

    /// "Roll a d[sides] for each [count] and ignore all but the highest roll.", and what follows
    /// ([`ChoiceEffect::RollGroup`]), as Iron Mastiff says.
    pub const fn roll_highest(count: Amount, sides: u8, then: &'static [Effect]) -> Effect {
        Effect::Choice(ChoiceEffect::RollGroup(GroupRoll {
            players: Players::You,
            count,
            sides,
            bonus: Amount::Fixed(0),
            highest_only: true,
            then,
        }))
    }

    /// The results table of the [`ChoiceEffect::RollGroup`] whose `then` it is in
    /// ([`ChoiceEffect::ResultTable`]).
    pub const fn result_table(results: &'static [DieResult]) -> Effect {
        Effect::Choice(ChoiceEffect::ResultTable(results))
    }

    /// "[Players] roll to visit your Attractions" ([`ChoiceEffect::RollToVisit`]). Line Cutter.
    pub const fn roll_to_visit(players: Players) -> Effect {
        Effect::Choice(ChoiceEffect::RollToVisit(players))
    }

    /// "Claim the prize!" and the paragraph "Prize — [prize]" ([`ChoiceEffect::ClaimPrize`]), as
    /// Pick-a-Beeble says in its visit ability.
    pub const fn claim_prize(prize: &'static Effect) -> Effect {
        Effect::Choice(ChoiceEffect::ClaimPrize(prize))
    }

    /// "Choose one result", of two dice just rolled ([`ChoiceEffect::AssignPair`]): `first` reads
    /// the chosen result as [`Amount::ThatMany`], and then `other` reads the other one. It goes in
    /// the [`GroupRoll::then`] of one player's roll of two dice, as Reckless Endeavor says.
    pub const fn assign_pair(first: &'static Effect, other: &'static Effect) -> Effect {
        Effect::Choice(ChoiceEffect::AssignPair { first, other })
    }

    /// "Roll [count] d[sides] and store those results on [object]"
    /// ([`ChoiceEffect::StoreRollResults`]). Centaur of Attention.
    pub const fn store_roll_results(object: super::Objects, count: u8, sides: u8) -> Effect {
        Effect::Choice(ChoiceEffect::StoreRollResults {
            object,
            sides,
            count,
        })
    }

    /// "You may reroll any number of [object]'s stored results"
    /// ([`ChoiceEffect::RerollStoredResults`]). Centaur of Attention.
    pub const fn reroll_stored_results(object: super::Objects) -> Effect {
        Effect::Choice(ChoiceEffect::RerollStoredResults(object))
    }

    /// The row of `results` a roll of `result` falls in, if any.
    pub fn die_row(results: &'static [DieResult], result: u8) -> Option<&'static DieResult> {
        results.iter().find(|row| row.holds(result))
    }
}

impl Replacement {
    /// "As this enters, roll [count] d[sides]. It enters with a number of +1/+1 counters on it
    /// equal to the total of those results" ([`ReplacementRoll`]), one replacement effect
    /// ([CR 614.1c]): "Effects that read '[This permanent] enters with . . . ,' 'As [this
    /// permanent] enters . . . ,' or '[This permanent] enters as . . . ' are replacement
    /// effects." Neverwinter Hydra.
    ///
    /// [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
    pub const fn enters_with_rolled_counters(count: &'static Amount, sides: u8) -> Replacement {
        Replacement::this_enters(Rewrite::EnterWithRolledCounters(ReplacementRoll {
            count,
            sides,
        }))
    }

    /// "As this enters, roll a d[sides] twice. Its base power becomes the first result and its base
    /// toughness becomes the second result." The rolls are separate, so whatever happens to the first
    /// is over before the second is made. The two numbers are among its copiable values
    /// ([CR 707.2]): "as modified by ... “as . . . enters” and “as . . . is turned face up” abilities
    /// that set power and toughness". Each is held between -127 and 127. Vedalken Squirrel-Whacker.
    ///
    /// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
    pub const fn enters_with_rolled_base_pt(sides: u8) -> Replacement {
        Replacement::this_enters(Rewrite::EnterWithRolledBasePt { sides })
    }

    /// "If you would roll one or more d[sides], instead roll them and you may exchange one result
    /// with this creature's base power or base toughness." The player sees every result first, and
    /// exchanges one at most, however many dice they rolled at one time. The base power or toughness
    /// becomes the result as it stands, for as long as the permanent is on the battlefield, and the
    /// result becomes what the base power or toughness was: any number, on any die. The natural
    /// result stays what it was. Vedalken Squirrel-Whacker.
    pub const fn exchanges_die_with_base_pt(sides: u8) -> Replacement {
        Replacement {
            replaces: Replaced::RollDie(Players::You),
            rewrite: Rewrite::ExchangeDieWithBasePt { sides },
        }
    }

    /// "If [players] would roll one or more dice, instead roll that many dice plus one and
    /// ignore the lowest roll." (CR 706.6): Barbarian Class and Pixie Guide.
    pub const fn roll_die_advantage(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::RollDie(players),
            rewrite: Rewrite::ExtraDieIgnoreLowest,
        }
    }

    /// "The next time [players] would roll one or more dice this turn, instead they roll that many
    /// dice plus one and you choose one of those rolls to ignore." It is started by
    /// [`crate::Effect::ReplaceUntil`] until the end of the turn and never a static ability, and the
    /// first roll by each of `players` ends it for that player. "You" is the controller of the
    /// ability, whoever rolls, and chooses once every die has landed ([CR 706.6]): "If a player is
    /// instructed to ignore a roll, that roll is considered to have never happened." Bamboozling
    /// Beeble.
    ///
    /// [CR 706.6]: https://yawgatog.com/resources/magic-rules/#R7066
    pub const fn extra_die_you_ignore(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::RollDie(players),
            rewrite: Rewrite::ExtraDieChooseIgnored,
        }
    }

    /// "After you roll a die, you may [pay]. If you do, increase or decrease the result by 1."
    /// ([CR 706.2a]). The player who rolled is asked once every die of the roll has landed, before
    /// anything triggers on a result or reads it. They may pay once for each die, for as long as
    /// they can pay. A result may leave the faces of the die: a d6 can come to 0 or 7.
    /// Xenosquirrels.
    ///
    /// [CR 706.2a]: https://yawgatog.com/resources/magic-rules/#R7062a
    pub const fn adjusts_die(payment: DieAdjustmentPayment) -> Replacement {
        Replacement {
            replaces: Replaced::RollDie(Players::You),
            rewrite: Rewrite::AdjustDie {
                payment,
                once_each_turn: false,
            },
        }
    }

    /// [`Replacement::adjusts_die`] followed by "Do this only once each turn.": one die of one roll,
    /// counted only once it is paid for. Night Shift of the Living Dead.
    pub const fn adjusts_die_once_each_turn(payment: DieAdjustmentPayment) -> Replacement {
        Replacement {
            replaces: Replaced::RollDie(Players::You),
            rewrite: Rewrite::AdjustDie {
                payment,
                once_each_turn: true,
            },
        }
    }

    /// "Once each turn, you may pay {[generic]} to reroll one or more dice you rolled." The player who
    /// rolled is asked right after the dice have landed and those that are ignored are gone
    /// ([CR 706.6]), and before anything adds to a result or triggers on it. One payment is for as many
    /// of the dice as they choose, and only what each comes up as last is its natural result
    /// ([CR 706.2b]): "First, consider any effects that modify the result of a die roll by rerolling
    /// that die." Rolling some dice again is no roll of its own, so nothing adds a die to it. Monitor
    /// Monitor.
    ///
    /// [CR 706.2b]: https://yawgatog.com/resources/magic-rules/#R7062b
    /// [CR 706.6]: https://yawgatog.com/resources/magic-rules/#R7066
    pub const fn rerolls_dice_once_each_turn(generic: u8) -> Replacement {
        Replacement {
            replaces: Replaced::RollDie(Players::You),
            rewrite: Rewrite::PaidRerollOnce(generic),
        }
    }

    /// "If [players] would roll one or more planar dice, instead roll that many planar dice
    /// plus one and ignore one." (Ichor Elixir). It never applies to ordinary dice.
    pub const fn extra_planar_die(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::RollDie(players),
            rewrite: Rewrite::ExtraPlanarDie,
        }
    }
}
