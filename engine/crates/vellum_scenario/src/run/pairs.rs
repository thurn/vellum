//! Paired games: the same game with alike tokens in one slot and in a slot each.
//!
//! [`super::plays_alike_with_batches`] compares only a scenario that makes a stack itself, and a
//! script that finds a permanent by name cannot say which of three it means. Here each permanent
//! of a scenario's starting board that could be a stack becomes [`CROWD`] alike tokens, and two
//! games are played from there in step, with the same random choices. In one the tokens share a
//! slot, as in every Large game, and in the other each has its own. The script is not played.
//!
//! [`paired_game`] plays a whole game from the deal in the same way, for the random games.
//!
//! After each choice the games must agree on who decides and on what, on the options, and on
//! each permanent, life total and number of cards in a zone. An object is named by what it looks
//! like, never by its slot.
//!
//! Two things go by slot order, which differs between the games, so neither is compared. Combat
//! damage is divided in that order, so a difference at or just after a division ends the games.
//! An ability whose source could pay for it is never picked, since the automatic payment may tap
//! a different one of the alike tokens.

use std::fmt::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};

use vellum_engine::card::{AbilityKind, CostPart, FaceIx, ObjectAbility, Supertypes, Types};
use vellum_engine::event::Sink;
use vellum_engine::stacks::TriggerBatch as _;
use vellum_engine::state::{Flag, Pending};
use vellum_engine::zone::Place;
use vellum_engine::{
    CardTable, Choice, Decision, DecisionKind, GameTable, Large, LargeSlot, Opt, Outcome, Profile,
    Seat, SlotId as _, StallReason, State, Step, Zone, ZoneKey,
};

use super::answer::asked_position;
use super::{Runner, without_engine_checks};
use crate::Scenario;
use crate::setup::{Slots, with_layout};

/// The alike tokens that take a permanent's place.
const CROWD: u64 = 3;
/// The choices after which a pair of games is taken to play alike.
const CHOICES: usize = 70;
/// The priorities that one game may pass to resolve as much as the other.
const CATCH_UP: usize = 60;
/// The choices before a difference that are reported with it.
const REPORTED: usize = 7;

/// The paired games of one permanent of a scenario's board.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pair {
    /// The name of the permanent that was made a stack.
    pub permanent: &'static str,
    /// What told the games apart first.
    pub difference: Option<Difference>,
}

/// What the paired games of one or more boards came to. A board that gave no pair is counted
/// here, so that a card which was never tested doesn't read like one that passed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Paired {
    pub pairs: Vec<Pair>,
    /// The boards with no permanent that could be a stack.
    pub no_stack: usize,
    /// The boards that could not be set up, as they are or with the tokens.
    pub failed: usize,
    /// Why the first of those failed.
    pub why: Option<String>,
}

impl Paired {
    /// Counts one board that could not be set up.
    pub fn fail(&mut self, why: impl Into<String>) {
        self.failed += 1;
        self.why.get_or_insert_with(|| why.into());
    }

    /// Adds the boards of `other` after these.
    pub fn add(&mut self, other: Paired) {
        self.pairs.extend(other.pairs);
        self.no_stack += other.no_stack;
        self.failed += other.failed;
        self.why = self.why.take().or(other.why);
    }

    /// The result in a line of text. Only "alike" says that the boards were tested: a
    /// difference outranks a board that failed, which outranks the pairs that were alike.
    pub fn summary(&self) -> String {
        let pairs = self.pairs.len();
        let differ = (self.pairs.iter())
            .filter(|pair| pair.difference.is_some())
            .count();
        let result = if differ > 0 {
            format!("differs, in {differ} of {pairs} pairs")
        } else if self.failed > 0 {
            format!("failed, with {pairs} pairs alike")
        } else if pairs > 0 {
            format!("alike, in {pairs} pairs")
        } else {
            "no pair possible".to_owned()
        };
        let mut line = format!(
            "{result}; boards: {} with no permanent to stack, {} failed",
            self.no_stack, self.failed
        );
        if let Some(why) = &self.why {
            let _ = write!(line, ", the first: {why}");
        }
        line
    }
}

/// Where a game with stacked tokens first parted from the game without.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    pub what: String,
    /// The last choices made before it, the oldest first.
    pub choices: Vec<String>,
}

/// Plays a pair of games for each permanent of `scenario`'s starting board that could be a stack
/// of tokens. The choices of both games are drawn from `seed`. The result says when there was no
/// such permanent, or why the board could not be set up.
pub fn paired_games(cards: &'static CardTable, scenario: &Scenario, seed: u64) -> Paired {
    catch_unwind(AssertUnwindSafe(|| {
        with_layout(
            cards,
            scenario,
            Slots::Dealt,
            (),
            |t, s, ()| Ok(crowd_each(&t, &s.widen(), seed)),
            |t, s, ()| Ok(crowd_each(&t, &s, seed)),
        )
        .unwrap_or_else(|failure| failed_board(failure.message))
    }))
    .unwrap_or_else(|panic| failed_board(format!("panic: {}", message(&*panic))))
}

fn failed_board(why: String) -> Paired {
    let mut board = Paired::default();
    board.fail(why);
    board
}

fn crowd_each(t: &GameTable, s: &State<Large>, seed: u64) -> Paired {
    let mut s = s.clone();
    if let Err(e) = vellum_engine::rederive(&mut s, t) {
        return failed_board(format!("{e:?}"));
    }
    let mut tried: Vec<(&'static str, Seat)> = Vec::new();
    let mut pairs = Vec::new();
    let mut no_room = None;
    for &slot in s.battlefield() {
        let permanent = s.name(t, slot);
        let key = (permanent, s.controller(slot));
        if tried.contains(&key) || !could_be_stacked(t, &s, slot) {
            continue;
        }
        tried.push(key);
        let played = catch_unwind(AssertUnwindSafe(|| {
            let stacked = crowded(t, &s, slot, 1, CROWD)?;
            let apart = crowded(t, &s, slot, CROWD, 1)?;
            Some(play(t, stacked, apart, seed))
        }));
        let difference = match played {
            Ok(None) => {
                no_room = Some(format!("{permanent} could not be replaced by tokens"));
                continue;
            }
            Ok(Some(difference)) => difference,
            Err(panic) => Some(Difference {
                what: format!("panic while making or playing: {}", message(&*panic)),
                choices: Vec::new(),
            }),
        };
        pairs.push(Pair {
            permanent,
            difference,
        });
    }
    let mut board = Paired {
        pairs,
        no_stack: usize::from(tried.is_empty()),
        ..Paired::default()
    };
    if let Some(why) = no_room {
        board.fail(why);
    }
    board
}

fn message(panic: &(dyn std::any::Any + Send)) -> &str {
    panic
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| panic.downcast_ref::<&str>().copied())
        .unwrap_or("with no message")
}

/// Whether three tokens like the permanent in `slot` could share a slot, and can take its place
/// without breaking the board: it is no attachment or host, and the legend rule (see CR 704.5j)
/// leaves all three.
fn could_be_stacked(t: &GameTable, s: &State<Large>, slot: LargeSlot) -> bool {
    let object = s.object(slot);
    let what = s.copiable(slot);
    let face = what.face(t);
    object.face() == FaceIx::FRONT
        && object.attached_to().is_none()
        && s.battlefield()
            .iter()
            .all(|&other| s.object(other).attached_to() != Some(slot))
        && !face.supertypes.contains(Supertypes::LEGENDARY)
        && !face.types.contains(Types::LAND)
        && vellum_engine::can_stack(t, &what)
}

/// `s` with the permanent in `slot` replaced by `slots` token stacks of `each` tokens alike.
fn crowded(
    t: &GameTable,
    s: &State<Large>,
    slot: LargeSlot,
    slots: u64,
    each: u64,
) -> Option<State<Large>> {
    let mut s = s.clone();
    let what = s.copiable(slot);
    let owner = s.controller(slot);
    let flags = s.object(slot).flags();
    let counters: Vec<_> = s.counters(slot).iter().collect();
    if flags.has(Flag::Token) {
        s.cease_to_exist(slot).ok()?;
    } else {
        s.move_object(&mut Sink::off(), slot, Zone::Library, Place::Bottom)
            .ok()?;
    }
    for _ in 0..slots {
        let free = LargeSlot::pool().find(|&free| s.object(free).zone() == Zone::Nowhere)?;
        s.make_token_stack(t, free, owner, what, each).ok()?;
        s.move_object(&mut Sink::off(), free, Zone::Battlefield, Place::Top)
            .ok()?;
        s.board().set_tapped(free, flags.has(Flag::Tapped));
        s.board().set_sick(free, flags.has(Flag::SummoningSick));
        for &(kind, n) in &counters {
            s.board().set_counters(free, kind, n).ok()?;
        }
    }
    vellum_engine::rederive(&mut s, t).ok()?;
    Some(s)
}

/// What a player sees of the object in `slot`.
fn look(runner: &Runner<Large>, slot: LargeSlot) -> String {
    let s = &runner.s;
    let object = s.object(slot);
    if object.zone() != Zone::Battlefield {
        return format!("{} in {:?}", runner.name(slot), object.zone());
    }
    let mut state = runner.permanent_state(slot);
    if let Some(host) = &mut state.attached_to {
        host.index = 0;
    }
    let mut counters: Vec<_> = s.counters(slot).iter().map(|c| format!("{c:?}")).collect();
    counters.sort_unstable();
    let mut look = format!("{} of {:?}", runner.name(slot), s.controller(slot));
    if object.flags().has(Flag::Tapped) {
        look.push_str(", tapped");
    }
    if object.is_attacking() {
        look.push_str(", attacking");
    }
    if let Some((power, toughness)) = state.pt {
        let _ = write!(look, ", {power}/{toughness}");
    }
    if state.damage > 0 {
        let _ = write!(look, ", damage {}", state.damage);
    }
    if !counters.is_empty() {
        let _ = write!(look, ", {}", counters.join(" "));
    }
    if !state.keywords.is_empty() {
        let _ = write!(look, ", {:?}", state.keywords);
    }
    if let Some(host) = state.attached_to {
        let _ = write!(look, ", on {:?}", host.name);
    }
    format!("<{look}>")
}

/// The option or object at `choice`, with what each object in it looks like for its slot.
fn read(runner: &Runner<Large>, d: &Decision<Large>, choice: Choice) -> String {
    let Some(option) = d.candidates.option(choice) else {
        return match d.candidates.object(choice) {
            Some(slot) => look(runner, slot),
            None => format!("{choice:?}"),
        };
    };
    match option {
        // A waiting trigger is named by its ability and, where its source is still on the
        // battlefield, what that source looks like. Its index says only how many wait.
        Opt::Trigger(i) => match runner.s.triggers().get(Into::<usize>::into(i)) {
            Some(trigger) => {
                let name = runner.t.def(trigger.of.card).face_name(trigger.of.face);
                match trigger.of.source {
                    Some(source) if runner.s.permanent(source).is_some() => format!(
                        "trigger {:?} of {name} from {}",
                        trigger.of.ability,
                        look(runner, source.slot)
                    ),
                    _ => format!("trigger {:?} of {name}", trigger.of.ability),
                }
            }
            None => format!("{option:?}"),
        },
        // An ability on the stack is named likewise: a batch is one entry where alike
        // abilities are several.
        Opt::Ability(i) => match runner.s.stack().get(Into::<usize>::into(i)) {
            Some(entry) => format!(
                "{:?}'s ability {:?} of {} on the stack",
                entry.controller(),
                entry.ability_in(&runner.t),
                runner.t.def(entry.card()).face_name(entry.face())
            ),
            None => format!("{option:?}"),
        },
        // Each of several alike lenders gives the same ability under a number of its own.
        Opt::Activate {
            slot,
            ability: ability @ ObjectAbility::Lent(..),
        } => {
            let lent = runner
                .s
                .abilities(&runner.t, slot)
                .find(|(of, _)| *of == ability)
                .map(|(_, ability)| format!("{ability:?}"));
            format!(
                "activate on {} the lent ability {}",
                look(runner, slot),
                lent.unwrap_or_default()
            )
        }
        _ => {
            let text = format!("{option:?}");
            let mut out = String::new();
            let mut rest = text.as_str();
            while let Some((before, after)) = rest.split_once("Slot(") {
                let Some((index, after)) = after.split_once(')') else {
                    break;
                };
                out.push_str(before);
                match index.parse() {
                    Ok(index) => out.push_str(&look(runner, LargeSlot::from_index(index))),
                    Err(_) => out.push_str(index),
                }
                rest = after;
            }
            out.push_str(rest);
            out
        }
    }
}

/// [`read`]s each option of `d`. A resolution that stops at a question leaves the state as it was
/// before it began, so the options are read in the position the question is asked in: a token that
/// left its stack for an earlier answer is an object only there.
fn options(runner: &mut Runner<Large>, d: &Decision<Large>) -> Vec<String> {
    let committed =
        asked_position(&runner.t, &runner.s).map(|shown| std::mem::replace(&mut runner.s, *shown));
    let options = (0..d.len())
        .map(|i| read(runner, d, Choice::at(i)))
        .collect();
    if let Some(committed) = committed {
        runner.s = committed;
    }
    options
}

/// The permanents and the numbers that the games must agree on, in an order that says nothing
/// of slots. A token stack counts as that many permanents.
fn sight(runner: &Runner<Large>) -> Vec<String> {
    let s = &runner.s;
    let mut facts = Vec::new();
    for &slot in s.battlefield() {
        let fact = look(runner, slot);
        for _ in 0..s.multiplicity(slot) {
            facts.push(fact.clone());
        }
    }
    for player in s.seated().in_seat_order() {
        facts.push(format!("{player:?} life {:?}", s.player(player).life()));
        for zone in [Zone::Library, Zone::Hand, Zone::Graveyard, Zone::Exile] {
            let cards = s.zone(ZoneKey::Of(player, zone)).count();
            facts.push(format!("{player:?} {zone:?} holds {cards}"));
        }
    }
    facts.sort_unstable();
    facts
}

/// `facts` without the damage on each permanent. Over a whole game, combat damage that no one
/// is asked to divide, or that is divided one creature at a time, follows the order of the
/// slots, which the two games number differently. So a difference in damage alone ends the
/// games there as a random pick does.
fn undamaged(facts: &[String]) -> Vec<String> {
    let mut facts: Vec<String> = facts
        .iter()
        .map(|fact| match fact.split_once(", damage ") {
            Some((before, after)) => {
                let end = after.find([',', '>']).unwrap_or(after.len());
                format!("{before}{}", &after[end..])
            }
            None => fact.clone(),
        })
        .collect();
    facts.sort_unstable();
    facts
}

/// The entries of `list` that `other` lacks, each as often as it is extra.
/// The amounts of damage marked on the permanents of `facts`, least first. Where no player is
/// asked, which of two alike blockers an attacker damages goes by slot (see CR 510.1c), so games
/// that agree on the amounts and on all else are alike after a block.
fn damages(facts: &[String]) -> Vec<&str> {
    let mut amounts: Vec<&str> = (facts.iter())
        .filter_map(|fact| fact.split_once(", damage "))
        .map(|(_, rest)| rest.split([',', '>']).next().unwrap_or(rest))
        .collect();
    amounts.sort_unstable();
    amounts
}

fn extra(list: &[String], other: &[String]) -> String {
    let mut unmatched = other.to_vec();
    let mut extra = list.to_vec();
    extra.retain(|entry| match unmatched.iter().position(|u| u == entry) {
        Some(i) => {
            unmatched.swap_remove(i);
            false
        }
        None => true,
    });
    extra.join("; ")
}

fn differ(kind: &str, stacked: &[String], apart: &[String]) -> String {
    format!(
        "{kind} differ. Only with a shared slot: [{}]. Only with a slot each: [{}]",
        extra(stacked, apart),
        extra(apart, stacked)
    )
}

/// The instances of spells and abilities on the stack and of triggers waiting to go on it.
fn waiting(runner: &Runner<Large>) -> u64 {
    let stack = runner.s.stack().iter().map(|entry| entry.batch.count());
    let triggers = runner.s.triggers().iter().map(|entry| entry.batch.count());
    stack.chain(triggers).sum()
}

/// Whether the option at `at` targets a permanent that has a mana ability. The automatic payment
/// goes by slot, so with that spell on the stack it taps the target in one game and a twin of the
/// target in the other.
fn targets_a_mana_source(runner: &Runner<Large>, d: &Decision<Large>, at: usize) -> bool {
    d.kind == DecisionKind::Target
        && d.candidates
            .object(Choice::at(at))
            .is_some_and(|slot| makes_mana(runner, slot))
}

fn makes_mana(runner: &Runner<Large>, slot: LargeSlot) -> bool {
    runner.s.object(slot).on_battlefield()
        && (runner.s.abilities(&runner.t, slot)).any(|(_, a)| a.kind() == AbilityKind::Mana)
}

/// Whether the option at `at` activates an ability that leaves its source free to make mana for
/// it, and its source makes mana.
fn may_pay_itself(runner: &Runner<Large>, d: &Decision<Large>, at: usize) -> bool {
    let Some(Opt::Activate { slot, ability }) = d.candidates.option(Choice::at(at)) else {
        return false;
    };
    let abilities = || runner.s.abilities(&runner.t, slot);
    abilities().any(|(_, a)| a.kind() == AbilityKind::Mana)
        && abilities().any(|(of, a)| {
            of == ability
                && a.kind() != AbilityKind::Mana
                && !a.cost().parts().contains(&CostPart::TAP)
        })
}

/// One of the two games.
struct Game(Runner<Large>);

impl Game {
    /// The next decision that both games should have. Alike triggers are ordered only where
    /// they wait apart, so that question is answered here: with `last`, the trigger the players
    /// ordered last, or where every trigger reads the same.
    fn step(&mut self, last: Option<&str>) -> Result<Step<Large>, String> {
        loop {
            let step = self.0.position()?;
            let Step::Decide(d) = &step else {
                return Ok(step);
            };
            if d.kind != DecisionKind::TriggerOrder {
                return Ok(step);
            }
            let options = options(&mut self.0, d);
            let again = options.iter().position(|o| Some(o.as_str()) == last);
            let alike = options.iter().all(|o| Some(o) == options.first());
            match again.or_else(|| alike.then_some(0)) {
                Some(i) => self.0.answer(Choice::at(i)),
                None => return Ok(step),
            }
        }
    }

    /// Answers this game's question `mine`, if it is not what the other game asks and every
    /// answer to it reads the same.
    fn takes_alike(&mut self, other: &Step<Large>, mine: &Step<Large>, ahead: bool) -> bool {
        let Step::Decide(d) = mine else {
            return false;
        };
        let same = matches!(other, Step::Decide(o) if (o.kind, o.player) == (d.kind, d.player));
        if same && !ahead {
            return false;
        }
        if d.kind == DecisionKind::Priority {
            return false;
        }
        let options = options(&mut self.0, d);
        let alike =
            (!same || options.len() > 1) && options.iter().all(|o| Some(o) == options.first());
        if alike {
            // When `State::share_triggers` parts a token off the stack in the other game, it
            // gives that token the copy nearest the top of the stack. Pick the alike candidate
            // whose ability sits highest on the stack so both games remove the same one.
            let pick = (0..d.candidates.len())
                .filter_map(|i| {
                    let c = Choice::at(i);
                    let slot =
                        d.candidates
                            .object(c)
                            .or_else(|| match d.candidates.option(c)? {
                                Opt::Object(slot) => Some(slot),
                                _ => None,
                            })?;
                    let top =
                        self.0.s.stack().iter().rposition(|entry| {
                            entry.source().is_some_and(|src| src.slot == slot)
                        })?;
                    Some((top, i))
                })
                .max_by_key(|&(top, _)| top)
                .map_or(0, |(_, i)| i);
            self.0.answer(Choice::at(pick));
        }
        alike
    }

    /// Passes priority, if that is the question.
    fn pass(&mut self, step: &Step<Large>) -> bool {
        let priority = matches!(step, Step::Decide(d) if d.kind == DecisionKind::Priority);
        if priority {
            self.0.answer(Choice(0));
        }
        priority
    }
}

/// A splitmix64 generator of the choices.
struct Rolls(u64);

impl Rolls {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        usize::try_from((x ^ (x >> 31)) % n as u64).expect("below a usize")
    }
}

fn play(
    t: &GameTable,
    stacked: State<Large>,
    apart: State<Large>,
    seed: u64,
) -> Option<Difference> {
    let mut rolls = Rolls(seed);
    let mut made = 0;
    let mut pick = |kind: DecisionKind, picks: &[&String]| {
        if made == CHOICES {
            return None;
        }
        made += 1;
        let mut at = rolls.below(picks.len());
        // Passing is picked half as often as anything else, so that more happens.
        if kind == DecisionKind::Priority && picks[at] == "Pass" {
            at = rolls.below(picks.len());
        }
        Some(at)
    };
    in_step(t, stacked, apart, Length::Scenario, &mut pick, |_| {})
}

/// Deals a game of `t` from `seed` twice, once with alike tokens sharing slots and once with a
/// slot each, and plays the two in step until they end or `choices` run out. Each choice is
/// taken modulo the options, where passing priority has half the weight of any other option and
/// is what 0 takes, so that a shrunk list of choices mostly passes. Gives what first told the
/// games apart.
///
/// The games use random numbers alike only while they draw the same ones, so where a random
/// pick among alike tokens parts their random streams, the game ends there with no difference.
///
/// `plant` is run on the game with shared slots after each choice. A test of the search plants a
/// bug there, and everything else passes a function that does nothing.
pub fn paired_game(
    t: &GameTable,
    seed: u64,
    choices: &[u16],
    plant: fn(&mut State<Large>),
) -> Option<Difference> {
    let deal = |t: &GameTable| {
        State::<Large>::deal(t, seed, Profile::EXACT).expect("a table that can be dealt")
    };
    let mut choices = choices.iter();
    let mut pick = |kind: DecisionKind, picks: &[&String]| {
        let n = usize::from(*choices.next()?);
        let pass = (kind == DecisionKind::Priority)
            .then(|| picks.iter().position(|pick| *pick == "Pass"))
            .flatten();
        let Some(pass) = pass else {
            return Some(n % picks.len());
        };
        Some(match (n % (2 * picks.len() - 1)).checked_sub(1) {
            None => pass,
            Some(other) => other / 2 + usize::from(other / 2 >= pass),
        })
    };
    let apart = deal(&t.without_batches());
    in_step(t, deal(t), apart, Length::Game, &mut pick, plant)
}

/// How far the paired games go.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Length {
    /// A few choices from a scenario's board.
    Scenario,
    /// From the deal, over many turns.
    Game,
}

/// Which option of `picks` to take, or `None` to end the games there.
type Pick<'a> = dyn FnMut(DecisionKind, &[&String]) -> Option<usize> + 'a;

fn in_step(
    t: &GameTable,
    stacked: State<Large>,
    apart: State<Large>,
    length: Length,
    pick: &mut Pick<'_>,
    plant: fn(&mut State<Large>),
) -> Option<Difference> {
    let mut a = Game(Runner::from_position(t.clone(), stacked));
    let mut b = Game(Runner::from_position(t.without_batches(), apart));
    let mut choices = Vec::new();
    let played = catch_unwind(AssertUnwindSafe(|| {
        play_in_step(&mut a, &mut b, length, pick, plant, &mut choices)
    }))
    .unwrap_or_else(|panic| Err(format!("panic: {}", message(&*panic))));
    let what = played.err()?;
    let from = choices.len().saturating_sub(REPORTED);
    Some(Difference {
        what,
        choices: choices.split_off(from),
    })
}

/// The next decision of each game, once any that only one of them asks is answered and they
/// have as much waiting to resolve.
fn both_ask(
    a: &mut Game,
    b: &mut Game,
    last: Option<&str>,
) -> Result<(Step<Large>, Step<Large>), String> {
    let mut passed = 0;
    loop {
        let x = a
            .step(last)
            .map_err(|e| format!("error with a shared slot: {e}"))?;
        // The layout comparison checks the engine against itself where slots are apart.
        let y = without_engine_checks(|| b.step(last))
            .map_err(|e| format!("error with a slot each: {e}"))?;
        // A choice among permanents that read the same, such as which of three to tap, is
        // asked only where they are apart. A stack leaves one answer, which is given
        // silently, so it is given here too. The same holds when a shared slot auto-answered an
        // earlier target spec and moved on to the next.
        let ahead = match (a.0.s.pending(), b.0.s.pending()) {
            (Pending::Casting(ca), Pending::Casting(cb)) => {
                ca.spec.index() > cb.spec.index() || ca.step != cb.step
            }
            _ => matches!(
                (&x, &y),
                (Step::Decide(dx), Step::Decide(dy))
                    if dx.kind == DecisionKind::ChooseObject
                        && dy.kind == DecisionKind::ChooseObject
            ),
        };
        if passed <= CATCH_UP && b.takes_alike(&x, &y, ahead) {
            passed += 1;
            continue;
        }
        // A batch of alike triggers may resolve in one go, where the other game resolves
        // them one at a time.
        let (more, step) = match waiting(&a.0).cmp(&waiting(&b.0)) {
            std::cmp::Ordering::Greater => (&mut *a, &x),
            std::cmp::Ordering::Less => (&mut *b, &y),
            std::cmp::Ordering::Equal => return Ok((x, y)),
        };
        passed += 1;
        if passed > CATCH_UP || !more.pass(step) {
            return Ok((x, y));
        }
    }
}

/// Plays until the games end or `pick` makes no more choices, and says what first told them
/// apart. Each choice goes on `choices`.
fn play_in_step(
    a: &mut Game,
    b: &mut Game,
    length: Length,
    pick: &mut Pick<'_>,
    plant: fn(&mut State<Large>),
    choices: &mut Vec<String>,
) -> Result<(), String> {
    let mut last = None::<String>;
    let mut answered = None;
    // Whether a creature has blocked, whose attacker may have divided its damage by itself.
    let mut blocked = false;
    loop {
        let (x, y) = both_ask(a, b, last.as_deref())?;
        if length == Length::Game {
            // A random pick among alike tokens can draw a different amount in each game, and
            // nothing after it compares.
            if a.0.s.rng() != b.0.s.rng() {
                return Ok(());
            }
            // A slot each can outgrow even the large layout where shared slots do not.
            let full = |step: &Step<Large>| {
                matches!(step, Step::Over(Outcome::Stalled(StallReason::Capacity)))
            };
            if full(&x) || full(&y) {
                return Ok(());
            }
        }
        // A slot each makes a trigger and a decision for every token, so a board of tokens that
        // multiply can reach a limit on the game where shared slots do not.
        if length == Length::Scenario && outgrown(&y) && !outgrown(&x) {
            return Ok(());
        }
        let (dx, dy) = match (&x, &y) {
            (Step::Over(m), Step::Over(n)) if m == n => return Ok(()),
            (Step::Decide(dx), Step::Decide(dy)) => (dx, dy),
            _ => return Err(format!("one game is over: {} / {}", asked(&x), asked(&y))),
        };
        if (dx.kind, dx.player) != (dy.kind, dy.player) {
            return Err(format!(
                "the decisions differ. With a shared slot: {}. With a slot each: {}",
                asked(&x),
                asked(&y)
            ));
        }
        if waiting(&a.0) == waiting(&b.0) {
            let (seen, other) = (sight(&a.0), sight(&b.0));
            if seen != other {
                if answered == Some(DecisionKind::DamageDivision)
                    || (length == Length::Game || blocked && damages(&seen) == damages(&other))
                        && undamaged(&seen) == undamaged(&other)
                {
                    return Ok(());
                }
                return Err(differ("the boards", &seen, &other));
            }
        }
        let (ox, oy) = (options(&mut a.0, dx), options(&mut b.0, dy));
        // Attacking with a whole stack is offered only for a stack.
        let distinct = |options: &[String]| {
            let mut options: Vec<String> = options
                .iter()
                .filter(|o| !o.starts_with("AttackAll"))
                .cloned()
                .collect();
            options.sort_unstable();
            options.dedup();
            options
        };
        let (sx, sy) = (distinct(&ox), distinct(&oy));
        if sx != sy {
            if dx.kind == DecisionKind::DamageDivision {
                return Ok(());
            }
            let kind = format!("the {:?} options of {:?}", dx.kind, dx.player);
            return Err(differ(&kind, &sx, &sy));
        }
        // Options that read the same and are still offered apart are of objects that the engine
        // tells apart, such as two alike tokens of which one is a target. A pick could take one
        // in one game and the other in the other, so none of them is picked.
        let count = |options: &[String], o: &String| options.iter().filter(|p| *p == o).count();
        // Over a whole game a hand often holds two alike cards, such as two basic lands. An
        // option that names no permanent (`look` writes one between angle brackets) is picked
        // there if both games offer it equally often.
        let pickable = |o: &&String| match (count(&ox, o), count(&oy, o)) {
            (1, 1) => true,
            (x, y) => length == Length::Game && x == y && !o.contains('<'),
        };
        // Nor is an ability whose source could pay for it: which of the alike tokens pays is
        // left to the automatic payment, which goes by slot.
        let pays_itself = |o: &&String| {
            let at = ox.iter().position(|p| p == *o);
            at.is_some_and(|i| may_pay_itself(&a.0, dx, i))
        };
        let targets_a_payer = |o: &&String| {
            let at = ox.iter().position(|p| p == *o);
            at.is_some_and(|i| targets_a_mana_source(&a.0, dx, i))
        };
        let picks: Vec<&String> = (sx.iter())
            .filter(|o| pickable(o) && !pays_itself(o) && !targets_a_payer(o))
            .collect();
        if picks.is_empty() {
            return Ok(());
        }
        let Some(at) = pick(dx.kind, &picks) else {
            return Ok(());
        };
        let pick = picks[at];
        choices.push(format!("{:?} {:?}: {pick}", dx.player, dx.kind));
        if dx.kind == DecisionKind::TriggerOrder {
            last = Some(pick.clone());
        }
        let find = |options: &[String]| {
            Choice::at(
                options
                    .iter()
                    .position(|o| o == pick)
                    .expect("it is offered"),
            )
        };
        a.0.answer(find(&ox));
        b.0.answer(find(&oy));
        answered = Some(dx.kind);
        blocked |= matches!(dx.kind, DecisionKind::Blocker | DecisionKind::BlockTarget);
        plant(&mut a.0.s);
    }
}

/// Whether the game stopped at a limit that a slot for each token reaches sooner.
fn outgrown(step: &Step<Large>) -> bool {
    matches!(
        step,
        Step::Over(Outcome::Stalled(
            StallReason::Capacity | StallReason::DecisionsPerTurn
        ))
    )
}

fn asked(step: &Step<Large>) -> String {
    match step {
        Step::Over(outcome) => format!("{outcome:?}"),
        Step::Decide(d) => format!("{:?} of {:?}", d.kind, d.player),
    }
}
