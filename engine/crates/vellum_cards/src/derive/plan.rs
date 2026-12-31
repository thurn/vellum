//! What decides a card's generated scenarios, without playing them, for `vellum_scenario
//! sources`.
//!
//! The `card-scenarios` checks need to know whether an edit to one card's file changed what
//! another card's check plays. The generator chooses a card's openings (a starting position and
//! what is done from it) by searching every card's definition, and then plays them, which takes
//! most of its time. Play adds nothing that another card's file could change unseen: a game holds
//! only the cards of its position, what they create and what they meld into, and its rules are
//! the engine's, whose edit reruns every check. So a digest of the openings and of the
//! definitions of those cards changes whenever the scenarios do.
//!
//! A few stages of the generator depend on how the ones before them played, such as the openings
//! for a card that nothing could play yet. A plan holds what each would play in every case, so it
//! may change where the scenarios do not, and a check then runs that did not have to.
//! [`unplanned`] finds a stage that brings in a card its plan lacks.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{Debug, Write as _};
use std::sync::{Mutex, PoisonError};

use vellum_card::CardDef;
use vellum_card::definition::Shape;
use vellum_engine::{CardTable, Large};
use vellum_scenario::{Action, Scenario, SharedSetup};

use super::digest::Hasher;
use super::play::{Stimulus, openings};
use super::position::Place;
use super::position::apart::APART;
use super::token_mana::plays_for_token_mana;
use super::{Generator, has_custom_body, malformed, play_all};
use crate::CARDS;

/// A plan that the generator is adding openings to.
pub(super) struct Plan {
    hasher: Hasher,
    /// Every card a position holds.
    names: BTreeSet<&'static str>,
}

/// What [`plan`] says of a card's generated scenarios.
pub struct Planned {
    /// A hash that changes whenever the scenarios could: of the openings and of the definitions
    /// of the cards in them.
    pub digest: String,
    /// The cards in the openings with a Rust body, which the hash cannot tell from another. The
    /// scenarios depend on their files.
    pub custom: Vec<&'static str>,
    names: BTreeSet<&'static str>,
}

impl Plan {
    fn new() -> Self {
        Self {
            hasher: Hasher::new(),
            names: APART.iter().flat_map(|&(_, names)| names).collect(),
        }
    }

    /// Adds an opening: the position, what is done to reach it and what is done from it.
    pub(super) fn opening(
        &mut self,
        label: &str,
        place: Place,
        start: &Scenario,
        prelude: &[Action],
        stimuli: &[Stimulus],
    ) {
        self.hasher.str(label);
        self.note(&place);
        self.start(start);
        self.hasher.usize(prelude.len());
        for &action in prelude {
            self.hasher.action(action);
        }
        self.note(&stimuli);
    }

    /// Adds something else that the scenarios depend on.
    pub(super) fn note(&mut self, what: &dyn Debug) {
        // Writing to a hasher cannot fail.
        let _ = write!(self.hasher, "{what:?};");
    }

    /// Adds cards that a position may hold once it is played.
    pub(super) fn names(&mut self, names: impl IntoIterator<Item = &'static str>) {
        self.names.extend(names);
    }

    fn start(&mut self, start: &Scenario) {
        self.hasher.setup(&start.setup);
        self.names.extend(names_in(start));
    }

    fn finish(mut self, cards: &'static CardTable, def: &'static CardDef) -> Planned {
        self.names.insert(def.name);
        let mut custom = Vec::new();
        for name in cards_reached(cards, &self.names) {
            self.hasher.str(name);
            if let Some(card) = cards.get(name) {
                self.hasher.bytes(&fingerprint(card));
                if has_custom_body(card) {
                    custom.push(name);
                }
            }
        }
        Planned {
            digest: self.hasher.hex(),
            custom,
            names: self.names,
        }
    }
}

impl Generator<'_> {
    /// Whether the openings before may have shown nothing. A plan does not know, so it holds what
    /// a card gets in either case.
    pub(super) fn may_lack_scenarios(&self) -> bool {
        self.plan.is_some() || self.generated.scenarios.is_empty()
    }

    /// The openings `def` has from `start` ([`super::play::openings`]), with the walk they start from
    /// kept in `base`. A plan takes what they are discovered from, and gets none.
    pub(super) fn discover(
        &mut self,
        def: &'static CardDef,
        place: Place,
        start: &Scenario,
        prelude: &[Action],
        preamble: &[Stimulus],
    ) -> Vec<(String, Vec<Stimulus>)> {
        if let Some(plan) = &mut self.plan {
            plan.opening("discover", place, start, prelude, preamble);
            return Vec::new();
        }
        if is_dealt_in_large(self.cards, start) {
            // The walk kept for the runs is one in Small.
            self.base = None;
            return openings::<Large>(self.cards, def, place, start, prelude, preamble).1;
        }
        let (base, list) = openings(self.cards, def, place, start, prelude, preamble);
        self.base = base;
        list
    }
}

/// The plan of `def`'s generated scenarios, or `None` for a card whose scenarios have to be played
/// to say what they depend on: one with a definition the generator refuses, a Rust body, or a
/// token whose mana only some cards may be paid with.
pub fn plan(def: &'static CardDef) -> Option<Planned> {
    plan_with(&CARDS, def)
}

/// [`plan`] with the definitions of `cards`.
pub fn plan_with(cards: &'static CardTable, def: &'static CardDef) -> Option<Planned> {
    if has_custom_body(def) || plays_for_token_mana(def) || !malformed(def).is_empty() {
        return None;
    }
    let (generated, plan) = play_all(cards, def, Some(Plan::new()));
    let mut plan = plan?;
    // The scenarios that are written whole, without an opening.
    for scenario in &generated.scenarios {
        plan.hasher.scenario(scenario);
        plan.names.extend(names_in(scenario));
    }
    Some(plan.finish(cards, def))
}

/// The cards that `scenarios`, generated for `def`, start with and that its [`plan`] lacks, each
/// with the scenario. There are none unless a stage of the generator chooses a card by how
/// earlier openings played and does not tell the plan. An edit to that card could then change
/// the scenarios without rerunning the check that plays them.
pub fn unplanned(def: &'static CardDef, scenarios: &[Scenario]) -> Vec<String> {
    let Some(planned) = plan(def) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for scenario in scenarios {
        for name in names_in(scenario).filter(|name| !planned.names.contains(name)) {
            out.push(format!(
                "{}: {name} is not in the card's plan (engine/crates/vellum_cards/src/derive/plan.rs)",
                scenario.name
            ));
        }
    }
    out
}

/// Whether the game of `scenario` is dealt in Large alone: one played for ante, or one with an
/// Attraction, whose deck only Large holds.
pub(crate) fn is_dealt_in_large(cards: &'static CardTable, scenario: &Scenario) -> bool {
    is_for_ante(cards, scenario)
        || names_in(scenario).any(|name| {
            cards
                .get(name)
                .is_some_and(|def| cards.attractions().iter().any(|card| card.name == def.name))
        })
}

/// Whether the game of `scenario` is played for ante, which is dealt in Large alone: its setup
/// says so, or a card it holds may be played in no other game.
fn is_for_ante(cards: &'static CardTable, scenario: &Scenario) -> bool {
    scenario.setup.plays_for_ante()
        || names_in(scenario).any(|name| cards.get(name).is_some_and(CardDef::is_only_for_ante))
}

/// Every card `scenario`'s position holds.
fn names_in(scenario: &Scenario) -> impl Iterator<Item = &'static str> {
    let shared = scenario.setup.shared.map(|shared| {
        let SharedSetup { library, graveyard } = shared;
        [library, graveyard]
    });
    let players = scenario.setup.players;
    players
        .into_iter()
        .take(usize::from(scenario.setup.seats))
        .flat_map(|player| {
            let lists = [
                player.hand,
                player.battlefield,
                player.graveyard,
                player.exile,
                player.ante,
                player.sideboard,
                player.library,
                player.command,
            ];
            let permanents = (player.permanents.iter())
                .flat_map(|p| std::iter::once(p.card).chain(p.exiled_with.iter().copied()));
            let drafted =
                (player.draft_notes.iter()).flat_map(|noted| noted.exiled.iter().copied());
            (lists.into_iter().flatten().copied())
                .chain(drafted)
                .chain(permanents)
                .chain(player.commanders.into_iter().flatten())
                .chain(player.companion)
        })
        .chain(shared.into_iter().flatten().flatten().copied())
}

/// `names` and the cards that they and what they create meld into, which a game with them holds.
fn cards_reached(
    cards: &'static CardTable,
    names: &BTreeSet<&'static str>,
) -> BTreeSet<&'static str> {
    let mut reached = names.clone();
    let mut rest: Vec<_> = names.iter().copied().collect();
    while let Some(card) = rest.pop().map(|name| cards.get(name)) {
        let Some(card) = card else { continue };
        for def in std::iter::once(card).chain(card.tokens.iter().copied()) {
            if let Shape::Meld { into, .. } = def.shape
                && reached.insert(into)
            {
                rest.push(into);
            }
        }
    }
    reached
}

/// A hash of `card`'s definition as `Debug` prints it, which is every field but the Rust bodies.
/// It is made once for each card, since thousands of plans hold the same few.
fn fingerprint(card: &'static CardDef) -> [u8; 32] {
    static KNOWN: Mutex<BTreeMap<usize, [u8; 32]>> = Mutex::new(BTreeMap::new());
    let address = std::ptr::from_ref(card).addr();
    let known = || KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(&hash) = known().get(&address) {
        return hash;
    }
    let mut hasher = Hasher::new();
    // Writing to a hasher cannot fail.
    let _ = write!(hasher, "{card:?}");
    let hash = hasher.finish();
    known().insert(address, hash);
    hash
}
