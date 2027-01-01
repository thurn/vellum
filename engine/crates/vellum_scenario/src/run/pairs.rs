//! Paired games: the same game with alike tokens in one slot and in a slot each.
//!
//! [`super::plays_alike_with_batches`] compares only a scenario that makes a stack itself, and a
//! script that finds a permanent by name cannot say which of three it means. Here each permanent
//! of a scenario's starting board that could be a stack becomes [`CROWD`] alike tokens, and two
//! games are played from there in step, with the same random choices. In one the tokens share a
//! slot, as in every Large game, and in the other each has its own. The script is not played.
//!
//! After each choice the games must agree on who decides and on what, on the options, and on
//! each permanent, life total and number of cards in a zone. An object is named by what it looks
//! like, never by its slot.
//!
//! Two things go by slot order, which differs between the games, so neither is compared. A pair
//! ends at the first division of combat damage. An ability whose source could pay for it is
//! never picked, since the automatic payment may tap a different one of the alike tokens.

use std::fmt::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};

use vellum_engine::card::{AbilityKind, CostPart, FaceIx, ObjectAbility, Supertypes, Types};
use vellum_engine::event::Sink;
use vellum_engine::stacks::TriggerBatch as _;
use vellum_engine::state::Flag;
use vellum_engine::zone::Place;
use vellum_engine::{
    CardTable, Choice, Decision, DecisionKind, GameTable, Large, LargeSlot, Opt, Seat, SlotId as _,
    State, Step, Zone, ZoneKey,
};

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

/// Where a game with stacked tokens first parted from the game without.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    pub what: String,
    /// The last choices made before it, the oldest first.
    pub choices: Vec<String>,
}

/// Plays a pair of games for each permanent of `scenario`'s starting board that could be a stack
/// of tokens. The choices of both games are drawn from `seed`. A board with no such permanent,
/// or a scenario that cannot be set up, gives none.
pub fn paired_games(cards: &'static CardTable, scenario: &Scenario, seed: u64) -> Vec<Pair> {
    catch_unwind(AssertUnwindSafe(|| {
        with_layout(
            cards,
            scenario,
            Slots::Dealt,
            (),
            |t, s, ()| Ok(crowd_each(&t, &s.widen(), seed)),
            |t, s, ()| Ok(crowd_each(&t, &s, seed)),
        )
        .unwrap_or_default()
    }))
    .unwrap_or_default()
}

fn crowd_each(t: &GameTable, s: &State<Large>, seed: u64) -> Vec<Pair> {
    let mut s = s.clone();
    if vellum_engine::rederive(&mut s, t).is_err() {
        return Vec::new();
    }
    let mut tried: Vec<(&'static str, Seat)> = Vec::new();
    let mut pairs = Vec::new();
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
            // The board has no room for the tokens.
            Ok(None) => continue,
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
    pairs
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
        // A waiting trigger is named by its ability: its index says only how many wait.
        Opt::Trigger(i) => match runner.s.triggers().get(Into::<usize>::into(i)) {
            Some(trigger) => format!(
                "trigger {:?} of {}",
                trigger.of.ability,
                runner.t.def(trigger.of.card).face_name(trigger.of.face)
            ),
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

fn options(runner: &Runner<Large>, d: &Decision<Large>) -> Vec<String> {
    (0..d.len())
        .map(|i| read(runner, d, Choice::at(i)))
        .collect()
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

/// The entries of `list` that `other` lacks, each as often as it is extra.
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
            let options = options(&self.0, d);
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
    fn takes_alike(&mut self, other: &Step<Large>, mine: &Step<Large>) -> bool {
        let Step::Decide(d) = mine else {
            return false;
        };
        let same = matches!(other, Step::Decide(o) if (o.kind, o.player) == (d.kind, d.player));
        if same || d.kind == DecisionKind::Priority {
            return false;
        }
        let options = options(&self.0, d);
        let alike = options.iter().all(|o| Some(o) == options.first());
        if alike {
            self.0.answer(Choice(0));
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
    let mut a = Game(Runner::from_position(t.clone(), stacked));
    let mut b = Game(Runner::from_position(t.without_batches(), apart));
    let mut rolls = Rolls(seed);
    let mut choices = Vec::new();
    let played = catch_unwind(AssertUnwindSafe(|| {
        play_in_step(&mut a, &mut b, &mut rolls, &mut choices)
    }))
    .unwrap_or_else(|panic| Err(format!("panic: {}", message(&*panic))));
    let what = played.err()?;
    let from = choices.len().saturating_sub(REPORTED);
    Some(Difference {
        what,
        choices: choices.split_off(from),
    })
}

/// Plays until the games end or [`CHOICES`] choices are made, and says what first told them
/// apart. Each choice goes on `choices`.
fn play_in_step(
    a: &mut Game,
    b: &mut Game,
    rolls: &mut Rolls,
    choices: &mut Vec<String>,
) -> Result<(), String> {
    let mut last = None::<String>;
    for _ in 0..CHOICES {
        let (mut x, mut y);
        let mut passed = 0;
        loop {
            x = a
                .step(last.as_deref())
                .map_err(|e| format!("error with a shared slot: {e}"))?;
            // The layout comparison checks the engine against itself where slots are apart.
            y = without_engine_checks(|| b.step(last.as_deref()))
                .map_err(|e| format!("error with a slot each: {e}"))?;
            // A choice among permanents that read the same, such as which of three to tap, is
            // asked only where they are apart. A stack leaves one answer, which is given
            // silently, so it is given here too.
            if passed <= CATCH_UP && b.takes_alike(&x, &y) {
                passed += 1;
                continue;
            }
            // A batch of alike triggers may resolve in one go, where the other game resolves
            // them one at a time.
            let (more, step) = match waiting(&a.0).cmp(&waiting(&b.0)) {
                std::cmp::Ordering::Greater => (&mut *a, &x),
                std::cmp::Ordering::Less => (&mut *b, &y),
                std::cmp::Ordering::Equal => break,
            };
            passed += 1;
            if passed > CATCH_UP || !more.pass(step) {
                break;
            }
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
                return Err(differ("the boards", &seen, &other));
            }
        }
        // Combat damage is divided among recipients in the order of their slots, which differs
        // between the games: the questions, and where the rest goes once one answers "Done".
        // Any division is legal (see CR 510.1c), so the games can't be compared past here.
        if dx.kind == DecisionKind::DamageDivision {
            return Ok(());
        }
        let (ox, oy) = (options(&a.0, dx), options(&b.0, dy));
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
            let kind = format!("the {:?} options of {:?}", dx.kind, dx.player);
            return Err(differ(&kind, &sx, &sy));
        }
        // Options that read the same and are still offered apart are of objects that the engine
        // tells apart, such as two alike tokens of which one is a target. A pick could take one
        // in one game and the other in the other, so none of them is picked.
        let once = |options: &[String], o: &String| options.iter().filter(|p| *p == o).count() == 1;
        // Nor is an ability whose source could pay for it: which of the alike tokens pays is
        // left to the automatic payment, which goes by slot.
        let picks: Vec<&String> = sx
            .iter()
            .filter(|o| once(&ox, o) && once(&oy, o))
            .filter(|o| {
                !ox.iter()
                    .position(|p| p == *o)
                    .is_some_and(|i| may_pay_itself(&a.0, dx, i))
            })
            .collect();
        if picks.is_empty() {
            return Ok(());
        }
        let mut at = rolls.below(picks.len());
        // Passing is picked half as often as anything else, so that more happens.
        if dx.kind == DecisionKind::Priority && picks[at] == "Pass" {
            at = rolls.below(picks.len());
        }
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
    }
    Ok(())
}

fn asked(step: &Step<Large>) -> String {
    match step {
        Step::Over(outcome) => format!("{outcome:?}"),
        Step::Decide(d) => format!("{:?} of {:?}", d.kind, d.player),
    }
}
