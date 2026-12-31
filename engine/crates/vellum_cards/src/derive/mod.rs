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

use std::collections::BTreeSet;
use std::sync::LazyLock;

use vellum_card::words::Words;
use vellum_card::{Ability, Effect, FaceIx, Subtypes, Supertypes, TargetSpec, Types};
use vellum_engine::card::{Behavior, CardDef};
use vellum_engine::{CardTable, Large, Small};
use vellum_scenario::{Counters, Scenario};

use crate::CARDS;

mod candidates;
mod dice;
pub mod digest;
mod passes;
mod plan;
mod play;
mod position;
mod recipe;
mod runs;
mod searches;
mod throws;
mod token_mana;
mod touch;
mod unreached;
mod witness;

use plan::Plan;
pub(crate) use plan::is_dealt_in_large;
use play::Walk;
use position::{
    Place, early, preamble, start, with_face_down_partner, with_filter_partners,
    with_graveyard_payment, with_object_payment,
};
pub(crate) use position::{lands_for, matches, permanent, printed, whole_filters};
use unreached::Alike;
use witness::{Witness, witnesses};

pub use plan::{Planned, plan, plan_with, unplanned};

/// Each resolving instruction with the targets its indices refer to. Target zero
/// can mean a different object or player in every mode.
pub(crate) fn instructions(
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

/// Every card file's card that a generated scenario may add beside the card it is for: all but
/// those that only a game for ante may have, which would make any other card's game one, and
/// legendary cards of every creature type. Such a card meets every filter for a creature type,
/// so a scenario would borrow it for any of them, and it can't be two of the permanents that a
/// cost or a count asks for.
pub(crate) fn partner_cards() -> &'static [&'static CardDef] {
    static PARTNERS: LazyLock<Vec<&'static CardDef>> = LazyLock::new(|| {
        (CARDS.cards().iter().copied())
            .filter(|card| !card.is_only_for_ante() && !is_legendary_of_every_type(card))
            .collect()
    });
    &PARTNERS
}

fn is_legendary_of_every_type(card: &CardDef) -> bool {
    let face = card.face(FaceIx::FRONT);
    face.supertypes.contains(Supertypes::LEGENDARY)
        && face
            .subtypes
            .read(&Words::NONE)
            .contains_all(Subtypes::every(Types::CREATURE))
}

/// Whether a game can be dealt from `start`, in the layout it is played in.
fn dealt(cards: &'static CardTable, start: &Scenario) -> Result<(), String> {
    if is_dealt_in_large(cards, start) {
        Walk::<Large>::new(cards, start, &[]).map(|_| ())
    } else {
        Walk::<Small>::new(cards, start, &[]).map(|_| ())
    }
}

pub fn for_card_with(cards: &'static CardTable, def: &'static CardDef) -> Generated {
    let (mut generated, _) = play_all(cards, def, None);
    // A card that no game can be dealt with has no openings to fail, so its own table says why it
    // has no scenarios.
    if generated.scenarios.is_empty()
        && generated.failures.is_empty()
        && let Err(e) = dealt(cards, &start(def, Place::Hand, None))
    {
        (generated.failures).push(format!("no game can be dealt with it: {e}"));
    }
    // A step may take out a card that an earlier one declared as an interaction, or add a land
    // for {C}, so what each scenario declares is settled here, once its setup and actions are
    // final.
    for scenario in &mut generated.scenarios {
        crate::scenario_names::declare_colorless_land(def, scenario);
        crate::scenario_names::keep_named_interactions(def, scenario);
    }
    generated
}

/// Every opening of `def`, played, or with a `plan`, added to it and not played. The scenarios of
/// a plan are only those that no opening made.
fn play_all(
    cards: &'static CardTable,
    def: &'static CardDef,
    plan: Option<Plan>,
) -> (Generated, Option<Plan>) {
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
        plan,
    };
    if def
        .faces
        .first()
        .is_some_and(|face| face.types.contains(vellum_card::Types::DUNGEON))
    {
        generator.dungeon();
        let plan = generator.plan;
        return (generated, plan);
    }
    let witnesses = witnesses(def);
    for (place, witness, rolled) in dice::with_rolls(def, positions(def, &witnesses)) {
        for &(landing, releases) in throws::releases(def) {
            // Playing the same actions from a witness can exercise a different ability.
            let mut seen = BTreeSet::new();
            let start = dice::rolling(&start(def, place, witness), rolled).throws(releases);
            let preamble = preamble(def, place);
            let prelude = witness.map_or(&[][..], |w| w.prelude);
            let mut words = match witness {
                Some(w) => format!("{} {}", place.words(), w.words),
                None => place.words(),
            };
            if let Some(result) = rolled {
                words = format!("{words} rolling {result}");
            }
            words.push_str(landing);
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
            (
                witness::with_opponents_exile(def, place, &base),
                "two cards an opponent owns in exile",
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
        .chain(recipe::given_foretell_openings(def))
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
    generator.unplayed_openings(def);
    let plan = generator.plan;
    (generated, plan)
}

impl Generator<'_> {
    /// Openings tried only where nothing else played the card, so no other card's scenarios
    /// change.
    fn unplayed_openings(&mut self, def: &'static CardDef) {
        if self.may_lack_scenarios() {
            for opening in recipe::timed_openings(def)
                .into_iter()
                .chain(recipe::discard_opening(def))
            {
                self.play_recipe(&opening);
            }
        }
    }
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
    /// Where the openings go instead of being played, when only a digest of them is wanted.
    /// Then no opening leaves a scenario, so a stage that asks what earlier ones showed must
    /// ask [`Generator::may_lack_scenarios`] or read the plan.
    plan: Option<Plan>,
}

impl Generator<'_> {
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
}
