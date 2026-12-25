//! Generated scenarios for the cards built only from library effects: "Library
//! effects carry hand-written scenarios; a card built only from them gets generated
//! scenarios."
//!
//! A card's are read from its definition and played, never written, and no seed decides what
//! they cover. Each starts from one of a few positions built from basic lands, the designated
//! props ([`crate::props`]) and the card itself ([`position`]): the card in its owner's hand,
//! on the battlefield (either face up), in the graveyard, or as the mana that pays for a prop.
//! From each, every way the card can be played at its owner's first priority in the main phase
//! opens a scenario (cast with each set of its casting options, played as a land, each ability
//! activated), as does each of those in response to a spell where it had none, and each event
//! its triggered abilities wait for that the position can bring about: an attack, a step, a
//! spell cast ([`play`]). Event recipes add just the hand or battlefield cards they need.
//! They can take actions on either player's turn, including drawing, discarding, and
//! interacting with a source on the battlefield, in a graveyard or in exile ([`recipe`]).
//!
//! Every question asked on the way (a target, a mode, a "may", an "unless", a payment, an
//! attacker or a blocker) gets each answer the scenario vocabulary can give it: the first run
//! of an opening takes each question's first answer, and each answer a run passed over is
//! taken by a later run that follows it to that question, unless an earlier run gave the same
//! question that answer. So every answer of every question is taken once, in the context that
//! asked it, with no product of them all.
//!
//! The runs are played through [`Live`](vellum_scenario::Live), so each script replays as
//! written in the strict runner; the dump adds each one's final snapshot for the oracles to
//! compare (architecture §17.2). A card with a Rust body gets none: [`custom`] lists them.

use std::collections::{BTreeSet, VecDeque};

use vellum_card::{Ability, Effect, TargetSpec};
use vellum_engine::card::{Behavior, CardDef};
use vellum_engine::{CardTable, DecisionKind};
use vellum_scenario::{Action, Counters, Scenario};

use crate::CARDS;

mod dice;
mod play;
mod position;
mod recipe;
mod searches;
mod token_mana;
mod touch;
mod unreached;
mod witness;

use play::{Answers, Walk, openings, walk};
use position::targets::{
    has_optional_target, unavailable, with_exclusive_partners, without_targets,
};
use position::{
    Place, early, preamble, start, with_face_down_partner, with_filter_partners,
    with_graveyard_payment, with_object_payment,
};
use unreached::Alike;
use witness::{Witness, witnesses};

/// Each resolving instruction with the targets its indices refer to. Target zero
/// can mean a different object or player in every mode.
fn instructions(
    ability: &Ability,
) -> impl Iterator<Item = (&'static Effect, &'static [TargetSpec])> + use<> {
    let body = match ability.body() {
        Behavior::Data(effect) => Some((effect, ability.targets())),
        Behavior::Custom(_) => None,
    };
    let modes = ability.modes().map_or(&[][..], |modal| modal.modes);
    body.into_iter()
        .chain(modes.iter().map(|mode| (mode.effect, mode.targets)))
}

/// What every generated scenario's name starts with, which the oracles' report marks them by.
pub const PREFIX: &str = "generated";

/// The most runs one opening plays, a bound on what a card with many questions adds to the
/// tests and the oracle lane. The queued answers past it count toward [`Generated::cut`].
const MOST_RUNS: usize = 16;

/// One card's generated scenarios.
pub struct Generated {
    pub scenarios: Vec<Scenario>,
    /// The runs that could not be played, each with why: a bug in the generator or the
    /// runner.
    pub failures: Vec<String>,
    /// How many answers [`MOST_RUNS`] left untaken.
    pub cut: usize,
}

/// Every card with a Rust body anywhere on its faces or its tokens: none of these gets
/// generated scenarios, as nothing can read what its body does.
pub fn custom() -> Vec<&'static str> {
    CARDS
        .cards()
        .iter()
        .filter(|def| has_custom_body(def))
        .map(|def| def.name)
        .collect()
}

/// Whether `def` is one of [`custom`]: a Rust body on one of its faces or its tokens.
pub fn has_custom_body(def: &CardDef) -> bool {
    std::iter::once(def)
        .chain(def.tokens.iter().copied())
        .flat_map(|d| d.faces)
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .any(|a| matches!(a.body(), Behavior::Custom(_)))
}

/// Where the scenarios of `def` start: each place of [`Place::of`], and each place the card is
/// played from again with each of its witnesses. A witness's prelude is played in the main
/// phase, so a place whose scenarios start before it, or where the card pays for another
/// spell, gets none, and neither does a witness that names the card itself.
fn positions(
    def: &'static CardDef,
    witnesses: &[&'static Witness],
) -> Vec<(Place, Option<&'static Witness>)> {
    let mut out = Vec::new();
    for place in Place::of(def) {
        out.push((place, None));
        if matches!(place, Place::Mana(..)) || early(def, place) {
            continue;
        }
        for &witness in witnesses {
            let names_card = witness.hand.contains(&def.name)
                || witness.opponent_hand().any(|name| name == def.name)
                || witness.theirs_graveyard.contains(&def.name)
                || witness
                    .mine
                    .iter()
                    .chain(witness.theirs)
                    .any(|p| p.card == def.name);
            if !names_card {
                out.push((place, Some(witness)));
            }
        }
    }
    out
}

/// One card's generated scenarios: none for a card of [`custom`], and it refuses a card a run of
/// which could not be played. The runs skip the engine's checks of itself, with which each card's
/// own check ([`crate::card_check`]) plays them. Nothing generates every card's at once: a test
/// of them all belongs in `tests/exhaust/every_scenario.rs`, which splits the cards into parts.
pub fn of_card(def: &'static CardDef) -> &'static [Scenario] {
    if has_custom_body(def) {
        return &[];
    }
    refusing_failures(
        def,
        vellum_scenario::without_engine_checks(|| for_card(def)),
    )
}

/// The scenarios of `generated`, or a panic naming `def` when one of its runs could not be
/// played.
fn refusing_failures(def: &'static CardDef, generated: Generated) -> &'static [Scenario] {
    assert!(
        generated.failures.is_empty(),
        "{}: generated runs that could not be played:\n{}",
        def.name,
        generated.failures.join("\n")
    );
    Vec::leak(generated.scenarios)
}

/// `def`'s generated scenarios and the runs that could not be played, with the engine's checks
/// of itself.
pub fn for_card(def: &'static CardDef) -> Generated {
    let failures = malformed(def);
    if failures.is_empty() {
        for_card_with(&CARDS, def)
    } else {
        Generated {
            scenarios: Vec::new(),
            failures,
            cut: 0,
        }
    }
}

/// What the definition check ([`CardDef::check`]) refuses in `def` and in the tokens it creates.
/// A build does not run that check on a card file (`Face::card` in `vellum_card` says why), so a
/// card's own check does.
pub fn malformed(def: &CardDef) -> Vec<String> {
    std::iter::once(def)
        .chain(def.tokens.iter().copied())
        .filter_map(|d| {
            let malformed = d.check().err()?;
            Some(format!(
                "the definition of {} is malformed: {}",
                d.name,
                malformed.says()
            ))
        })
        .collect()
}

pub fn for_card_with(cards: &'static CardTable, def: &'static CardDef) -> Generated {
    let mut generated = play_all(cards, def);
    // A step may take out a card that an earlier one declared as an interaction, or add a land
    // for {C}, so what each scenario declares is settled here, once its setup and actions are
    // final.
    for scenario in &mut generated.scenarios {
        crate::scenario_names::declare_colorless_land(def, scenario);
        crate::scenario_names::keep_named_interactions(def, scenario);
    }
    generated
}

#[allow(clippy::too_many_lines)]
fn play_all(cards: &'static CardTable, def: &'static CardDef) -> Generated {
    let mut generated = Generated {
        scenarios: Vec::new(),
        failures: Vec::new(),
        cut: 0,
    };
    let mut generator = Generator {
        cards,
        def,
        counters: recipe::counter_payment_setup(def),
        generated: &mut generated,
        alike: Vec::new(),
        base: None,
    };
    if def
        .faces
        .first()
        .is_some_and(|face| face.types.contains(vellum_card::Types::DUNGEON))
    {
        generator.dungeon();
        return generated;
    }
    let witnesses = witnesses(def);
    for (place, witness, rolled) in dice::with_rolls(def, positions(def, &witnesses)) {
        // Playing the same actions from a witness can exercise a different ability.
        let mut seen = BTreeSet::new();
        let start = dice::rolling(&start(def, place, witness), rolled);
        let preamble = preamble(def, place);
        let prelude = witness.map_or(&[][..], |w| w.prelude);
        let mut words = match witness {
            Some(w) => format!("{} {}", place.words(), w.words),
            None => place.words(),
        };
        if let Some(result) = rolled {
            words = format!("{words} rolling {result}");
        }
        generator.play_openings(
            place,
            &start,
            prelude,
            &preamble,
            true,
            |l| format!("{l} {words}"),
            &mut seen,
        );
    }
    let recipe_openings = recipe::openings(def);
    for opening in &recipe_openings {
        generator.play_recipe(opening);
    }
    for place in Place::of(def) {
        let base = start(def, place, None);
        let payment = with_graveyard_payment(def, place, &base);
        let filtered = with_filter_partners(def, place, payment.as_ref().unwrap_or(&base));
        let face_down = with_face_down_partner(def, place, &base);
        for (start, detail) in [
            (
                with_object_payment(def, place, payment.as_ref().unwrap_or(&base)),
                "object payment",
            ),
            (payment, "graveyard payment"),
            (filtered, "filter partners"),
            (face_down, "face-down partner"),
            (
                witness::with_exiled_choices(def, place, &base),
                "two exiled creatures",
            ),
        ] {
            if let Some(start) = start {
                let mut seen = BTreeSet::new();
                let pre = preamble(def, place);
                generator.play_openings(
                    place,
                    &start,
                    &[],
                    &pre,
                    false,
                    |l| format!("{l} {} with {detail}", place.words()),
                    &mut seen,
                );
            }
        }
    }
    // Oracle exporter gaps refer to existing generated scenarios by number.
    for opening in recipe::stack_openings(def)
        .into_iter()
        .chain(recipe::spent_mana_openings(def))
        .chain(recipe::priced_mana_openings(def))
    {
        generator.play_recipe(&opening);
    }
    recipe::add_permanent_openings(&mut generator);
    // Later openings, after the ones whose numbers the exporter gaps name.
    let trigger_openings = witness::trigger_openings(def);
    for opening in recipe::spent_kind_openings(cards, def)
        .into_iter()
        .chain(recipe::unblocked_return_openings(def))
    {
        generator.play_recipe(&opening);
    }
    for opening in &trigger_openings {
        generator.play_recipe(opening);
    }
    // Append new plays so the existing scenario numbers stay the same.
    generator.target_positions();
    for opening in recipe::activation_openings(def)
        .into_iter()
        .chain(recipe::product_openings(cards, def))
    {
        generator.play_recipe(&opening);
    }
    generator.followed_positions();
    generator.late_openings(&recipe_openings, &trigger_openings);
    witness::condition_contrasts(&mut generator);
    generator.closing_openings();
    generator.final_openings();
    generated
}

struct Generator<'a> {
    cards: &'static CardTable,
    def: &'static CardDef,
    counters: [&'static [Counters]; 2],
    generated: &'a mut Generated,
    /// The openings that stopped at a question whose candidates share their names, each with
    /// the failure it recorded.
    alike: Vec<Alike>,
    /// Reusable starting walk for the position currently being explored.
    base: Option<Walk>,
}

impl Generator<'_> {
    /// Play a dungeon's rooms from the cards that venture into it. A dungeon is never in a
    /// hand or on the stack: a player brings it into the command zone from outside the game
    /// by venturing into it (CR 309.2a), so no scenario can cast or play it.
    /// Each card that lists the dungeon among the cards it creates is played instead, from
    /// each of its own places and openings, with the dungeon in its owner's sideboard as a
    /// real game has it. A run is kept only where one of the dungeon's rooms went on the
    /// stack.
    fn dungeon(&mut self) {
        let dungeon = self.def;
        let venturers = self.cards.cards().iter().copied().filter(|card| {
            card.tokens.iter().any(|&t| std::ptr::eq(t, dungeon)) && !has_custom_body(card)
        });
        for venturer in venturers {
            for place in Place::of(venturer) {
                if matches!(place, Place::Mana(..)) {
                    continue;
                }
                let mut start = start(venturer, place, None);
                start.setup.players[0].sideboard = Vec::leak(vec![dungeon.name]);
                let start = start.interaction(Vec::leak(
                    start
                        .interaction
                        .iter()
                        .copied()
                        .chain([venturer.name])
                        .collect(),
                ));
                let mut seen = BTreeSet::new();
                let preamble = preamble(venturer, place);
                let (base_walk, list) =
                    openings(self.cards, venturer, place, &start, &[], &preamble);
                self.base = base_walk;
                for (label, stimuli) in list {
                    let label = format!("{label} {} by {}", place.words(), venturer.name);
                    self.opening(place, &start, &[], &label, &stimuli, &mut seen);
                }
                self.base = None;
            }
        }
    }

    /// Play each place's openings again from positions that tell a target filter of the card
    /// apart: one with a candidate for each of its alternatives alone, and one with no
    /// candidate at all. Where nothing can be targeted, a scenario shows that a card with a
    /// required target can't be cast or activated, and the openings cast a card whose target
    /// is optional with no target.
    fn target_positions(&mut self) {
        let def = self.def;
        for place in Place::of(def) {
            let base = start(def, place, None);
            let mut starts = Vec::new();
            if let Some(start) = with_exclusive_partners(def, place, &base) {
                starts.push((start, "exclusive partners"));
            }
            if let Some(bare) = without_targets(def, place, &base) {
                self.push_unavailable(place, &base, &bare);
                if has_optional_target(def) {
                    starts.push((bare, "no targets"));
                }
            }
            for (start, detail) in starts {
                // An opening written for the ordinary positions may find what it plays first,
                // such as a lead sorcery's target, gone from these. Such a run is left out:
                // it says nothing about the card.
                let failures = self.generated.failures.len();
                let mut seen = BTreeSet::new();
                let pre = preamble(def, place);
                self.play_openings(
                    place,
                    &start,
                    &[],
                    &pre,
                    false,
                    |l| format!("{l} {} with {detail}", place.words()),
                    &mut seen,
                );
                self.generated.failures.truncate(failures);
            }
        }
    }

    /// Add the scenario that the card can't be cast or activated from `bare`, when it can be from
    /// `start` ([`unavailable`]).
    fn push_unavailable(&mut self, place: Place, start: &Scenario, bare: &Scenario) {
        if let Some(action) = unavailable(self.cards, self.def, place, start, bare) {
            let name = String::leak(format!(
                "{PREFIX} {}: unavailable {} without targets",
                self.generated.scenarios.len() + 1,
                place.words(),
            ));
            self.generated.scenarios.push(Scenario {
                name,
                actions: Vec::leak(vec![action]),
                ..*bare
            });
        }
    }

    /// Play openings again from each position of [`witness::followed`] with filter partners:
    /// those it names, or every one, each followed by what it says player 0 does next.
    fn followed_positions(&mut self) {
        self.play_followed(witness::followed(self.def));
    }

    fn play_followed(&mut self, list: Vec<witness::followed::Followed>) {
        let def = self.def;
        for followed in list {
            let witness = followed.witness;
            if witness.cards().any(|card| card == def.name) {
                continue;
            }
            for place in Place::of(def) {
                if matches!(place, Place::Mana(..)) || early(def, place) {
                    continue;
                }
                // The filter partners pay a cost such as "Sacrifice a Goblin" and give a target
                // filter candidates the witness lacks.
                let start = start(def, place, Some(witness));
                let start = with_filter_partners(def, place, &start).unwrap_or(start);
                // As in `target_positions`, a run that the added objects make unplayable says
                // nothing about the card.
                let failures = self.generated.failures.len();
                let mut seen = BTreeSet::new();
                let preamble = preamble(def, place);
                let (base_walk, list) =
                    openings(self.cards, def, place, &start, witness.prelude, &preamble);
                self.base = base_walk;
                for (label, mut stimuli) in list {
                    if (followed.only.as_ref()).is_some_and(|only| !only.contains(&label)) {
                        continue;
                    }
                    stimuli.extend(followed.then.map(play::Stimulus::Try));
                    let label = format!("{label} {} {}", place.words(), witness.words);
                    self.opening(place, &start, witness.prelude, &label, &stimuli, &mut seen);
                }
                self.base = None;
                self.generated.failures.truncate(failures);
            }
        }
    }

    /// Play the openings added after the scenarios whose numbers the exporter gaps name:
    /// rule openings (`recipe::rule_openings`), triggered temporary modifications played past
    /// expiry, effect openings, graveyard-target triggers, created-token activations,
    /// trigger contrasts and sequences.
    fn late_openings(
        &mut self,
        recipe_openings: &[recipe::Opening],
        trigger_openings: &[recipe::Opening],
    ) {
        let def = self.def;
        for opening in recipe::rule_openings(def) {
            self.play_recipe(&opening);
        }
        for opening in recipe_openings.iter().chain(trigger_openings) {
            for (words, stimuli) in play::past_triggered_modifications(def, &opening.stimuli) {
                self.play_recipe(&recipe::Opening {
                    place: opening.place,
                    start: opening.start,
                    label: format!("{} {words}", opening.label),
                    stimuli,
                });
            }
        }
        let effect_openings = witness::effect_openings(def);
        for opening in &effect_openings {
            self.play_recipe(opening);
        }
        self.graveyard_target_positions();
        for opening in recipe::token_activation_openings(def)
            .into_iter()
            .chain(witness::recipient_openings(def))
        {
            self.play_recipe(&opening);
        }
        // Extend recipe, trigger and effect openings past non-triggered temporary modification
        // durations (such as activated combat buffs) after earlier openings so existing scenario
        // numbers stay unchanged.
        for opening in recipe_openings.iter().chain(trigger_openings) {
            let triggered = play::past_triggered_modifications(def, &opening.stimuli);
            for (words, stimuli) in play::past_temporary_modifications(def, &opening.stimuli) {
                if triggered.iter().any(|(w, _)| *w == words) {
                    continue;
                }
                self.play_recipe(&recipe::Opening {
                    place: opening.place,
                    start: opening.start,
                    label: format!("{} {words}", opening.label),
                    stimuli,
                });
            }
        }
        for opening in &effect_openings {
            for (words, stimuli) in play::past_effect_modifications(def, &opening.stimuli) {
                self.play_recipe(&recipe::Opening {
                    place: opening.place,
                    start: opening.start,
                    label: format!("{} {words}", opening.label),
                    stimuli,
                });
            }
        }
        for opening in witness::trigger_contrasts(def)
            .into_iter()
            .chain(witness::sequence_openings(def))
            .chain(witness::additional_trigger_openings(def))
            .chain(recipe::spell_target_openings(def))
        {
            self.play_recipe(&opening);
        }
        let unavailable =
            recipe::spell_target_unavailable(self.cards, def, self.generated.scenarios.len() + 1);
        self.generated.scenarios.extend(unavailable);
        for opening in recipe::late_mana_openings(self.cards, def) {
            self.play_recipe(&opening);
        }
        let mut boundary = Vec::new();
        witness::library::boundary_openings(def, &mut boundary);
        witness::damage::observable_amount_openings(def, &mut boundary);
        for opening in boundary {
            self.play_recipe(&opening);
        }
        self.play_followed(witness::aggregates::boundary_followed(def));
        for opening in recipe::late_activation_cost_openings(def)
            .into_iter()
            .chain(recipe::graveyard_casting_option_openings(def))
            .chain(recipe::casting_option_and_free_cast_openings(def))
            .chain(recipe::extra_rule_openings(def))
            .chain(witness::modification::static_layer_openings(def))
            .chain(recipe::extra_replacement_openings(def))
            .chain(witness::keywords::extra_keyword_openings(def))
            .chain(recipe::last_activation_cost_openings(def))
        {
            self.play_recipe(&opening);
        }
    }

    /// Play the openings that come last, in the order they were added.
    fn closing_openings(&mut self) {
        self.last_openings();
        self.apart_openings();
        self.paid_target_positions();
        self.variant_openings();
        self.standing_openings();
        self.told_apart_openings();
        self.unreached_openings();
        self.temporary_openings();
        self.named_copies();
    }

    /// For a card that nothing above could play, such as a spell that sacrifices a creature to
    /// return another from a graveyard: play the openings from a position with both a target
    /// of each alternative and an object for each cost. Only such a card gets these, so no
    /// other card's scenario numbers move.
    /// The openings for costs come after these.
    fn paid_target_positions(&mut self) {
        if self.generated.scenarios.is_empty() {
            self.play_paid_targets();
        }
        self.cost_openings();
    }

    fn play_paid_targets(&mut self) {
        let def = self.def;
        for place in Place::of(def) {
            let base = start(def, place, None);
            let Some(targets) = with_exclusive_partners(def, place, &base) else {
                continue;
            };
            let Some(start) = with_filter_partners(def, place, &targets) else {
                continue;
            };
            // As in `target_positions`, a run that the added objects make unplayable says
            // nothing about the card.
            let failures = self.generated.failures.len();
            let mut seen = BTreeSet::new();
            let pre = preamble(def, place);
            self.play_openings(
                place,
                &start,
                &[],
                &pre,
                false,
                |l| format!("{l} {} with paid targets", place.words()),
                &mut seen,
            );
            self.generated.failures.truncate(failures);
        }
    }

    /// Play the openings again with a card in a graveyard for each triggered ability that
    /// targets one there ([`recipe::with_trigger_graveyard_targets`]), so the ability has a
    /// target, and the walk answers its choices both ways.
    fn graveyard_target_positions(&mut self) {
        let def = self.def;
        for place in Place::of(def) {
            let base = start(def, place, None);
            let Some(start) = recipe::with_trigger_graveyard_targets(def, place, &base) else {
                continue;
            };
            // As in `target_positions`, a run that the added card makes unplayable says
            // nothing about the card.
            let failures = self.generated.failures.len();
            let mut seen = BTreeSet::new();
            let pre = preamble(def, place);
            self.play_openings(
                place,
                &start,
                &[],
                &pre,
                false,
                |l| format!("{l} {} with a graveyard target", place.words()),
                &mut seen,
            );
            self.generated.failures.truncate(failures);
        }
    }

    /// Play the openings for numbers, players, targets and filters that nothing above tells
    /// apart ([`witness::told_apart_openings`]). As in `apart_openings`, a run that the added
    /// objects make unplayable is left out.
    fn told_apart_openings(&mut self) {
        let failures = self.generated.failures.len();
        for opening in witness::told_apart_openings(self.def) {
            self.play_recipe(&opening);
        }
        self.generated.failures.truncate(failures);
        let next = self.generated.scenarios.len() + 1;
        let unavailable = witness::told_apart_unavailable(self.def, next);
        self.generated.scenarios.extend(unavailable);
    }

    /// Play the openings that show what a temporary change gives and which object an instruction
    /// is about ([`witness::temporary_openings`]), leaving out unplayable runs as
    /// `apart_openings` does.
    fn temporary_openings(&mut self) {
        let failures = self.generated.failures.len();
        for opening in witness::temporary_openings(self.def) {
            self.play_recipe(&opening);
        }
        self.generated.failures.truncate(failures);
    }

    fn play_recipe(&mut self, opening: &recipe::Opening) {
        self.opening(
            opening.place,
            &opening.start,
            &[],
            &opening.label,
            &opening.stimuli,
            &mut BTreeSet::new(),
        );
    }

    /// Discover and play every opening from `start`, reusing the starting walk built for
    /// discovery across all openings.
    #[allow(clippy::too_many_arguments)]
    fn play_openings(
        &mut self,
        place: Place,
        start: &Scenario,
        prelude: &[Action],
        preamble: &[play::Stimulus],
        stop_early: bool,
        mut make_label: impl FnMut(String) -> String,
        seen: &mut BTreeSet<String>,
    ) {
        let (base, list) = openings(self.cards, self.def, place, start, prelude, preamble);
        self.base = base;
        for (label, stimuli) in list {
            let label = make_label(label);
            if self.opening(place, start, prelude, &label, &stimuli, seen) && stop_early {
                break;
            }
        }
        self.base = None;
    }

    /// Play one opening and its alternate answers. Return whether a mana opening has
    /// already shown the source paying for a spell.
    fn opening(
        &mut self,
        place: Place,
        start: &Scenario,
        prelude: &[Action],
        label: &str,
        stimuli: &[play::Stimulus],
        seen: &mut BTreeSet<String>,
    ) -> bool {
        if self.play_opening(place, start, prelude, label, stimuli, seen) {
            return true;
        }
        if matches!(place, Place::Mana(..)) || self.counters.iter().all(|c| c.is_empty()) {
            return false;
        }
        let mut start = *start;
        for (setup, counters) in start.setup.players.iter_mut().zip(self.counters) {
            setup.counters = counters;
        }
        let saved = self.base.take();
        let shown = self.play_opening(
            place,
            &start,
            prelude,
            &format!("{label} with player counters"),
            stimuli,
            seen,
        );
        self.base = saved;
        shown
    }

    fn play_opening(
        &mut self,
        place: Place,
        start: &Scenario,
        prelude: &[Action],
        label: &str,
        stimuli: &[play::Stimulus],
        seen: &mut BTreeSet<String>,
    ) -> bool {
        // The runs still to play, each a walk to go on with and the answer it is to give
        // the question it stopped at, and the answers some run gave or will give.
        let mut pending: VecDeque<(Walk, Option<usize>)> = VecDeque::new();
        let initial = match &self.base {
            Some(walk) => Ok(walk.clone()),
            None => Walk::new(self.cards, start, prelude),
        };
        match initial {
            Ok(first) => pending.push_back((first, None)),
            Err(e) => self.generated.failures.push(format!("{label}: {e}")),
        }
        let mut taken = Answers::new();
        let mut runs = 0;
        while let Some((from, answer)) = pending.pop_front() {
            if runs == MOST_RUNS {
                self.generated.cut += pending.len() + 1;
                break;
            }
            runs += 1;
            let mut branches = Vec::new();
            let run = match walk(self.def, stimuli, from, answer, &mut taken, &mut branches) {
                Ok(walked) => walked.finish(self.def, place),
                Err(e) => {
                    let failure = format!("{label}: {e}");
                    if e.starts_with(play::NO_ANSWER) {
                        self.alike.push(Alike {
                            failure: failure.clone(),
                            place,
                            start: *start,
                            prelude: prelude.to_vec(),
                            label: label.to_owned(),
                            stimuli: stimuli.to_vec(),
                        });
                    }
                    self.generated.failures.push(failure);
                    break;
                }
            };
            if !matches!(place, Place::Mana(..)) {
                pending.extend(branches.into_iter().map(|(w, answer)| (w, Some(answer))));
            }
            // A block among several attackers, which neither oracle's exporter can say,
            // leaves the run out, as does a question after indistinguishable triggers.
            let block = |a: &Action| matches!(a, Action::Answer { kind, .. } if *kind == DecisionKind::BlockTarget);
            if run.unavailable || run.unordered || run.actions.iter().any(block) {
                continue;
            }
            if !run.touched || !seen.insert(format!("{:?}", run.actions)) {
                continue;
            }
            let name = String::leak(format!(
                "{PREFIX} {}: {label}",
                self.generated.scenarios.len() + 1,
            ));
            let scenario = Scenario {
                name,
                actions: Vec::leak(run.actions),
                ..*start
            };
            self.generated.scenarios.push(scenario);
            if let Place::Mana(..) = place {
                // As mana, the card's part is the same whatever the spell asks: one run
                // of the first spell it pays for is enough.
                return true;
            }
        }
        false
    }
}
