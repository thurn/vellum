//! Generated scenarios: random positions over the implemented cards, played by random choices
//! through the strict runner, for the oracles to check past what the cards' authors thought to
//! script (architecture §17.2).
//!
//! Each is a seeded turn 3 main phase, player 0 active: a few lands and permanents a side,
//! cards in hand and graveyard, and libraries of Islands to draw. Player 0 takes one to three
//! actions, each answered at random, and either player may respond to what is on the stack
//! before it resolves; a third of them then go to combat. A [`Live`] runner plays every
//! action, so each script replays as written, and the dump adds the final snapshot (§17.2)
//! for the oracles to compare. A seed whose script the runner refuses is skipped.

use vellum_card::definition::Shape;
use vellum_engine::card::{
    AbilityKind, CostAction, Face, ObjectAbility, Subtype, Supertypes, TriggerEvent, Types,
};
use vellum_engine::rng::SplitMix64;
use vellum_engine::{DecisionKind, Large, Layout, Small, Step, TurnStep, Zone, ZoneKey};
use vellum_scenario::{Action, Live, P0, Permanent, Pick, PlayerSetup, Scenario};

use crate::{CARDS, names};

/// The card the dump files generated scenarios under.
pub const CARD: &str = "Generated";

/// Implemented cards the generator leaves out of its pools. Cards in no deck that exist only for scenarios, like Drudge Skeletons, stay in.
const OUTSIDE_CUBE: [&str; 3] = [
    names::AANGS_ICEBERG,
    names::SWIFT_RECONFIGURATION,
    names::SPHINX_OF_FALSE_CONCLUSIONS,
];

/// The turn every generated scenario is played in.
pub(crate) const TURN: u16 = 3;

/// Up to `count` generated scenarios, from seeds `seed`, `seed + 1`, and on.
pub fn scenarios(count: usize, seed: u64) -> Vec<Scenario> {
    seeded(seed)
        .take(count * 20)
        .filter_map(|(_, scenario)| scenario)
        .take(count)
        .collect()
}

/// Try consecutive seeds, retaining the seed even when it has no replayable script.
/// A fuzz batch can take a fixed range without drawing from the next batch's range.
pub fn seeded(first: u64) -> impl Iterator<Item = (u64, Option<Scenario>)> {
    let pools = Pools::new();
    (0..).map(move |offset| {
        let seed = first.wrapping_add(offset);
        (seed, one(&pools, seed))
    })
}

/// One way to draw a card from a pool: the card, and a key fixed by its name and which copy of
/// it this is ([`Pool::draw`]).
type Entry<T> = (&'static str, u64, T);

/// Cards to draw from, where adding a card changes few draws.
///
/// Drawing by `rng.below(len)` made every draw depend on the pool's size and order, so adding
/// one implemented card renumbered every generated scenario: the oracle exporter gaps listed
/// by scenario name went stale, and every position was new to the oracles at once. A draw
/// here takes one random number whatever the pool's size, and picks the entry whose key mixed
/// with that number is lowest (rendezvous hashing). A new card changes only the draws it
/// wins, about one in the pool's size, and the random numbers after it stay the same.
pub(crate) struct Pool<T = &'static str>(Vec<Entry<T>>);

impl<T> Default for Pool<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T: Copy> Pool<T> {
    pub(crate) fn insert(&mut self, name: &'static str, copy: u64, value: T) {
        let key = name.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
        });
        self.0.push((name, mix(key.wrapping_add(copy)), value));
    }

    #[cfg(test)]
    pub(crate) fn entries(&self) -> impl Iterator<Item = T> + '_ {
        self.0.iter().map(|entry| entry.2)
    }

    /// Evaluate a filter only for entries that could beat the best match so far.
    pub(crate) fn choose<U>(
        &self,
        rng: &mut SplitMix64,
        accept: impl Fn(T) -> Option<U>,
    ) -> Option<U> {
        let r = rng.next_u64();
        let mut best = None;
        for &(name, key, value) in &self.0 {
            let rank = (mix(key ^ r), name);
            if best.as_ref().is_none_or(|(old, _)| rank < *old)
                && let Some(chosen) = accept(value)
            {
                best = Some((rank, chosen));
            }
        }
        best.map(|(_, chosen)| chosen)
    }

    pub(crate) fn draw(&self, rng: &mut SplitMix64) -> T {
        self.choose(rng, Some)
            .expect("generator pools are never empty")
    }
}

impl Pool {
    fn add(&mut self, name: &'static str, copies: u64) {
        for copy in 0..copies {
            self.insert(name, copy, name);
        }
    }

    /// `n` cards drawn from the pool, repeats allowed.
    fn some(&self, rng: &mut SplitMix64, n: u64) -> Vec<&'static str> {
        (0..n).map(|_| self.draw(rng)).collect()
    }
}

/// `SplitMix64`'s output function, which spreads every bit of `x` over the result.
fn mix(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Whether a card is one no generated position may hold, because it belongs to none of the
/// hand, library, graveyard or battlefield of a game played with these decks. A dungeon card
/// is brought into the command zone by venturing (see CR 309.2a). An Attraction has an
/// Astrotorium back: it starts in its owner's Attraction deck, which a generated player does
/// not bring, and it is never in a hand, library or graveyard ([CR 718.6]): "If a card with an
/// Astrotorium card back would be put into a zone other than the battlefield, exile, or the
/// command zone from anywhere, instead its owner puts it into the command zone."
///
/// [CR 718.6]: https://yawgatog.com/resources/magic-rules/#R7186
pub(crate) fn never_dealt(front: &Face) -> bool {
    front.types.contains(Types::DUNGEON)
        || front
            .subtypes
            .read(&vellum_card::Words::NONE)
            .contains(Subtype::Attraction)
}

/// The cards a generated position draws from.
#[derive(Default)]
struct Pools {
    /// Lands, the basics three times over.
    lands: Pool,
    /// Permanent cards that can start on the battlefield alone: no Auras, which would need
    /// something to enchant.
    permanents: Pool,
    /// Every card but the basic lands.
    cards: Pool,
}

impl Pools {
    fn new() -> Pools {
        let mut pools = Pools::default();
        for def in CARDS.cards() {
            if OUTSIDE_CUBE.contains(&def.name) {
                continue;
            }
            // The combined back face of a meld pair is never a card that starts on the
            // battlefield or in a hand (CR 713.1b: it is used only for the melded permanent).
            if def.shape == Shape::Melded {
                continue;
            }
            let front = def.front();
            if never_dealt(front) {
                continue;
            }
            let basic = front.supertypes.contains(Supertypes::BASIC);
            if front.types.contains(Types::LAND) {
                let copies = if basic { 3 } else { 1 };
                pools.lands.add(def.name, copies);
            } else if !front.is_instant_or_sorcery()
                && !front
                    .subtypes
                    .read(&vellum_card::Words::NONE)
                    .contains(Subtype::Aura)
                && !triggers_before_main(front)
            {
                pools.permanents.add(def.name, 1);
            }
            if !basic {
                pools.cards.add(def.name, 1);
            }
        }
        pools
    }
}

/// Whether a face has an ability that triggers in the untap, upkeep or draw step. The oracles
/// play turn 3's beginning phase before the main phase a scenario starts in, where Vellum
/// starts there with it done, so such a trigger would go off in an oracle alone.
pub(crate) fn triggers_before_main(face: &Face) -> bool {
    face.abilities.iter().any(|a| {
        a.trigger().is_some_and(|trigger| {
            !trigger.delayed
                && matches!(trigger.event, TriggerEvent::Step(step) | TriggerEvent::FirstStep(step)
                    if (step as u8) < TurnStep::PrecombatMain as u8)
        })
    })
}

/// What a generated script does next.
#[derive(Clone, Copy)]
enum Intent {
    /// Resolve the top of the stack, or respond to it.
    Resolve,
    /// Play a land, cast a spell or activate an ability in the main phase.
    Play,
    /// Go to combat.
    Advance,
    /// Declare attackers and blockers, and let damage happen.
    Fight,
    /// Stop at the quiet position reached.
    End,
}

/// The candidates of `d` the scenario vocabulary takes, as actions, but those naming a card
/// another candidate also names: the runner takes the first of them, and an oracle, which
/// finds a card by name too, may take another. Target decisions can collapse identical
/// permanents into one option. Prefer names that also identify one permanent on the battlefield
/// when they are available, and keep the collapsed choices when they are the only card targets.
/// Where `paid_before`, mana may have been paid earlier in the script, so an activation
/// that taps a mana source is left out too ([`taps_a_mana_source`]).
pub(crate) fn unambiguous<L: Layout>(
    live: &Live<L>,
    d: &vellum_engine::Decision<L>,
    paid_before: bool,
) -> Vec<Action> {
    let picks = live.picks(d);
    let card_of = |a: &Action| match *a {
        Action::Answer {
            pick: Pick::Card { card },
            ..
        } => Some(card),
        _ => None,
    };
    let names: Vec<&str> = (0..d.len() as u16)
        .filter_map(|c| live.name_of(d, vellum_engine::Choice(c)))
        .collect();
    let mut picks: Vec<_> = picks
        .into_iter()
        .map(|(_, a)| a)
        .filter(|a| card_of(a).is_none_or(|card| names.iter().filter(|&&n| n == card).count() == 1))
        .filter(|a| match *a {
            Action::Activate {
                player,
                card,
                ability,
            } => {
                alone(live, player, card)
                    && !(paid_before && taps_a_mana_source(live, player, card, ability))
            }
            _ => true,
        })
        .collect();
    let unique = |card| unique_on_battlefield(live, card);
    if d.kind == DecisionKind::Target && picks.iter().filter_map(card_of).any(unique) {
        picks.retain(|a| card_of(a).is_none_or(unique));
    }
    picks
}

fn unique_on_battlefield<L: Layout>(live: &Live<L>, card: &str) -> bool {
    let state = live.state();
    let mut matching = state
        .battlefield()
        .iter()
        .copied()
        .filter(|&slot| live.name(slot) == card);
    matching
        .next()
        .is_none_or(|slot| state.multiplicity(slot) == 1 && matching.next().is_none())
}

/// Whether `player` controls or holds one object named `card`: an oracle finds the object
/// whose ability a script activates by name, and of two may find another, as the Spara's
/// Headquarters on the battlefield rather than the one cycled from a hand, or the Strip Mine
/// it tapped for mana rather than the untapped one.
fn alone<L: Layout>(live: &Live<L>, player: vellum_engine::Seat, card: &str) -> bool {
    let s = live.state();
    let named = |slot| live.name(slot) == card;
    let on_battlefield = s
        .battlefield()
        .iter()
        .filter(|&&slot| s.controller(slot) == player && named(slot))
        // A stack of tokens is one slot with every token in it.
        .fold(0u64, |count, &slot| {
            count.saturating_add(s.multiplicity(slot))
        });
    let elsewhere: u64 = [Zone::Hand, Zone::Graveyard, Zone::Exile]
        .into_iter()
        .map(|zone| {
            let held = s.zone(ZoneKey::Of(player, zone)).filter(named);
            u64::from(s.unstacked(held).count())
        })
        .sum();
    on_battlefield + elsewhere == 1
}

/// Whether the ability `ability` of the permanent named `card` that `player` controls taps a
/// permanent that also makes mana, as Strip Mine's does: an oracle pays a cost its own way, and
/// may have tapped that permanent for mana before the script activates it.
fn taps_a_mana_source<L: Layout>(
    live: &Live<L>,
    player: vellum_engine::Seat,
    card: &str,
    ability: ObjectAbility,
) -> bool {
    let s = live.state();
    let ObjectAbility::Own(i) = ability else {
        return false;
    };
    s.battlefield()
        .iter()
        .filter(|&&slot| s.controller(slot) == player && live.name(slot) == card)
        .any(|&slot| {
            let face = s.copiable(slot).face(live.table());
            face.abilities
                .get(i.index())
                .is_some_and(|a| a.cost().does(CostAction::Tap))
                && face.abilities.iter().any(|a| a.kind() == AbilityKind::Mana)
        })
}

/// Whether a library holds a card other than the Islands it started with that its owner
/// doesn't know the place of, as after Timetwister shuffles a hand and graveyard in. Which
/// cards a player then draws is chance, and an oracle shuffles its own way: it may draw other
/// cards, and with them have a spell to cast where Vellum had none, so the game stops for the
/// final snapshot somewhere else, as in another turn.
fn chance_in_library<L: Layout>(live: &Live<L>) -> bool {
    let s = live.state();
    [vellum_engine::Seat::P0, vellum_engine::Seat::P1]
        .into_iter()
        .any(|player| {
            !s.zone(ZoneKey::Of(player, Zone::Library))
                .all(|slot| live.name(slot) == names::ISLAND || s.knows(player, slot))
        })
}

pub(crate) fn leak<T>(v: Vec<T>) -> &'static [T] {
    Vec::leak(v)
}

fn pick<T: Copy>(rng: &mut SplitMix64, from: &[T]) -> T {
    from[rng.below(from.len() as u64) as usize]
}

/// One side of a generated position.
fn player(rng: &mut SplitMix64, pools: &Pools) -> PlayerSetup {
    let lands = 3 + rng.below(4);
    let mut battlefield: Vec<Permanent> = pools
        .lands
        .some(rng, lands)
        .into_iter()
        .map(Permanent::new)
        .collect();
    // Distinct, so no legend rule applies before the oracles reach the main phase.
    let others = rng.below(3);
    let mut permanents = pools.permanents.some(rng, others);
    permanents.sort_unstable();
    permanents.dedup();
    battlefield.extend(permanents.into_iter().map(Permanent::new));
    let held = 1 + rng.below(3);
    let mut hand = pools.cards.some(rng, held);
    if rng.below(2) == 0 {
        hand.push(pools.lands.draw(rng));
    }
    let buried = rng.below(3);
    let graveyard = pools.cards.some(rng, buried);
    PlayerSetup {
        hand: leak(hand),
        permanents: leak(battlefield),
        graveyard: leak(graveyard),
        library: &[names::ISLAND; 8],
        ..PlayerSetup::NEW
    }
}

/// Records in `cast` that the player of `action` has cast a spell, if it is a cast.
fn note_cast(cast: &mut [bool; 2], action: &Action) {
    if let Action::Cast { player, .. } = *action {
        cast[player.index()] = true;
    }
}

/// The scenario of `seed`, or `None` where the runner refuses its script or it has no
/// action.
fn one(pools: &Pools, seed: u64) -> Option<Scenario> {
    let mut rng = SplitMix64::new(seed);
    let name: &'static str = String::leak(format!("Generated {seed}"));
    let mut setup = Scenario::new(name)
        .seed(seed)
        .at(TURN, P0, TurnStep::PrecombatMain);
    setup.setup.players[..2].fill_with(|| player(&mut rng, pools));
    play(rng, &setup, Script::Generated)
}

type Opening<'a> = &'a dyn Fn(&[Action]) -> Option<Action>;

#[derive(Clone, Copy)]
pub(crate) enum Script<'a> {
    Generated,
    Pair(Opening<'a>),
    Window,
}

impl Script<'_> {
    // A window counts all scripted actions, including answers and resolutions.
    // Try two main-phase plays before going to combat if actions remain.
    fn limits(self, rng: &mut SplitMix64) -> (u64, bool, usize) {
        match self {
            Self::Window => (2, true, 3 + rng.below(4) as usize),
            Self::Generated | Self::Pair(_) => (1 + rng.below(3), rng.below(3) == 0, 80),
        }
    }

    // A window starts with a mixed library in a fixed order. A shuffle during
    // the script could let the oracles draw different cards from it.
    fn uncertain<L: Layout>(self, live: &Live<L>, shuffle: SplitMix64) -> bool {
        match self {
            Self::Window => live.state().rng().shuffle != shuffle,
            Self::Generated | Self::Pair(_) => chance_in_library(live),
        }
    }
}

/// Play a random script, optionally requiring a particular opening play.
pub(crate) fn play(rng: SplitMix64, setup: &Scenario, script: Script<'_>) -> Option<Scenario> {
    // A game for ante or with an Attraction is dealt in Large.
    if crate::derive::is_dealt_in_large(&CARDS, setup) {
        play_out::<Large>(rng, setup, script)
    } else {
        play_out::<Small>(rng, setup, script)
    }
}

/// The required opening must be legal at the first stop, before any mana has been spent.
fn open<L: Layout>(live: &mut Live<L>, select: Opening<'_>) -> Option<Action> {
    let Step::Decide(d) = live.position(Action::pass(P0)).ok()? else {
        return None;
    };
    let action = select(&unambiguous(live, &d, false))?;
    live.act(action).ok()?;
    Some(action)
}

fn intent_for<L: Layout>(live: &Live<L>, more_plays: bool, combat: bool, advanced: bool) -> Intent {
    let state = live.state();
    let step = state.turn().step() as u8;
    if !state.stack().is_empty() {
        Intent::Resolve
    } else if more_plays && !advanced {
        Intent::Play
    } else if combat && !advanced && step < TurnStep::BeginningOfCombat as u8 {
        Intent::Advance
    } else if advanced && step <= TurnStep::CombatDamage as u8 {
        Intent::Fight
    } else {
        Intent::End
    }
}

/// The scenario of `setup` in layout `L`, its script chosen at random by `rng` ([`one`]).
fn play_out<L: Layout>(
    mut rng: SplitMix64,
    setup: &Scenario,
    script: Script<'_>,
) -> Option<Scenario> {
    let mut live = Live::<L>::deal(&CARDS, setup).ok()?;
    let window = matches!(script, Script::Window);
    let shuffle = live.state().rng().shuffle;
    let (plays, combat, limit) = script.limits(&mut rng);
    let mut played = 0;
    let mut advanced = false;
    // The players that have cast a spell in the script. A second spell may need the mana source
    // the first one was paid with, and an oracle pays a cost its own way, so it may have
    // tapped that source: the scenario would be played by the oracle with the spell
    // unaffordable.
    let mut cast = [false; 2];
    if let Script::Pair(select) = script {
        note_cast(&mut cast, &open(&mut live, select)?);
        played += 1;
    }
    for _ in 0..limit {
        if script.uncertain(&live, shuffle) {
            return None;
        }
        let s = live.state();
        let turn = *s.turn();
        if turn.number() != TURN || s.outcome().is_some() {
            break;
        }
        let intent = intent_for(&live, played < plays, combat, advanced);
        // Where the game stops before an action depends on its kind (`Live::position`): an
        // advance or a resolution stops where passing is all a player can do, and nothing
        // else does. So the kind of action is chosen first, and an answer to a question
        // stops the same way before any of them.
        let advance = Action::AdvanceTo {
            turn: TURN,
            step: TurnStep::BeginningOfCombat,
        };
        let probe = match intent {
            Intent::Resolve => Action::Resolve,
            // With only a land to play, a pass probe can skip combat and the rest
            // of the turn. Keep the start of combat as a stop for a window.
            Intent::Play if window => advance,
            Intent::Advance => advance,
            Intent::Play | Intent::Fight | Intent::End => Action::pass(P0),
        };
        let Step::Decide(d) = live.position(probe).ok()? else {
            break;
        };
        // The turn as the game stopped: a step or a turn may have passed since the last
        // action, where nobody could act.
        let now = *live.state().turn();
        if now.number() != TURN {
            break;
        }
        let picks = unambiguous(&live, &d, true);
        if d.kind != DecisionKind::Priority {
            if picks.is_empty() {
                return None;
            }
            live.act(pick(&mut rng, &picks)).ok()?;
            continue;
        }
        let options: Vec<Action> = picks
            .into_iter()
            .filter(|a| !matches!(a, Action::Answer { .. }))
            .filter(|a| !matches!(*a, Action::Cast { player, .. } if cast[player.index()]))
            .collect();
        let past_combat = (now.step() as u8) > TurnStep::CombatDamage as u8;
        // Something went on the stack as the game played on, as a trigger of what resolved:
        // passing is what this stop allows, where only a resolution could stop otherwise.
        let arrived = !live.state().stack().is_empty() && !matches!(intent, Intent::Resolve);
        let action = match intent {
            _ if arrived => Action::pass(d.player),
            Intent::Resolve if !options.is_empty() && rng.below(3) == 0 => {
                let action = pick(&mut rng, &options);
                note_cast(&mut cast, &action);
                action
            }
            Intent::Resolve => Action::Resolve,
            Intent::Play
                if d.player == P0
                    && now.step() == TurnStep::PrecombatMain
                    && !options.is_empty() =>
            {
                played += 1;
                let action = pick(&mut rng, &options);
                note_cast(&mut cast, &action);
                action
            }
            Intent::Play if window && now.step() <= TurnStep::BeginningOfCombat => {
                advanced = true;
                advance
            }
            Intent::Advance => {
                advanced = true;
                advance
            }
            Intent::Fight if !past_combat => Action::pass(d.player),
            // A quiet position past what the script set out to do, or with nothing to play:
            // the end.
            Intent::Play | Intent::Fight | Intent::End => break,
        };
        live.act(action).ok()?;
    }
    let actions = live.actions().to_vec();
    if actions.is_empty() || (window && actions.len() < 3) || script.uncertain(&live, shuffle) {
        return None;
    }
    let scenario = Scenario {
        actions: leak(actions),
        ..*setup
    };
    vellum_scenario::run(&CARDS, &scenario).ok()?;
    Some(scenario)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Adding a card to a pool of 40 changes about one draw in 41, and leaves the random
    /// numbers after each draw as they were.
    #[test]
    fn adding_a_card_changes_few_draws() {
        let names: Vec<&'static str> = (0..41)
            .map(|i| &*String::leak(format!("card {i}")))
            .collect();
        let mut before = Pool::default();
        for &name in &names[..40] {
            before.add(name, 1);
        }
        let mut after = Pool::default();
        after.add(names[40], 1);
        for &name in &names[..40] {
            after.add(name, 1);
        }
        let (mut a, mut b) = (SplitMix64::new(7), SplitMix64::new(7));
        let changed = (0..4100)
            .filter(|_| before.draw(&mut a) != after.draw(&mut b))
            .count();
        assert!(
            (50..=150).contains(&changed),
            "{changed} of 4100 draws changed"
        );
        assert_eq!(a.next_u64(), b.next_u64());
    }

    /// Vellum once dealt Balloon Stand into a hand, and Forge disagreed about the hand's size.
    #[test]
    fn no_attraction_is_dealt() {
        let pools = Pools::new();
        for pool in [&pools.lands, &pools.permanents, &pools.cards] {
            for name in pool.entries() {
                assert!(!never_dealt(CARDS.get(name).unwrap().front()), "{name}");
            }
        }
    }
}
