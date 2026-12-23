//! What the ability that asks a question does, and what it names.

use vellum_engine::card::Purpose;
use vellum_engine::state::StackEntry;
use vellum_engine::{Decision, DecisionKind, GameTable, Layout, Observation};

use crate::prompt::wording::Does;

/// What the resolving ability that asks does, for the prompts Arena words after it.
pub(super) fn asker_does<L: Layout>(t: &GameTable, resolving: Option<&StackEntry<L>>) -> Does {
    let Some(ability) = resolving.and_then(|e| e.ability_in(t)) else {
        return Does::Nothing;
    };
    if ability.connives() {
        Does::Connive
    } else if ability.is_modular_dies() {
        Does::Modular
    } else if ability.plays_a_card() {
        Does::PlayCard
    } else if ability.is_siege() {
        Does::Siege
    } else if ability.exiles_several_face_down() {
        Does::ExileFaceDown
    } else if ability.any_number_of().is_some() {
        Does::AnyNumber
    } else if ability.may_transform() {
        Does::Transform
    } else {
        Does::Nothing
    }
}

/// What "any number of" the resolving ability asks for, in the plural: "other creatures",
/// "Equipment", "Sagas".
pub(super) fn any_number_what<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    resolving: Option<&StackEntry<L>>,
) -> Option<String> {
    let any_number = d.kind == DecisionKind::ChooseUpTo
        && matches!(
            d.prompt.purpose,
            Purpose::Sacrifice | Purpose::AttachEach | Purpose::RemoveCounterEach
        );
    let entry = resolving.filter(|_| any_number)?;
    vellum_card::render::render_any_number(entry.ability_in(t)?, &obs.shown().entry_words(entry))
}
