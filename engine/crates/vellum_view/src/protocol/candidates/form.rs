//! What the forms a permanent may become as it enters are called.

use vellum_engine::{Decision, GameTable, Layout, Observation};

/// The form at `index` of those the permanent `d` is about may become as it enters: "3/3 with
/// flying".
pub fn form_label<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    index: u8,
) -> Option<String> {
    let values = obs.copiable(d.about.one_per_stack().sole()?)?;
    let form = values.face(t).excepts.get(usize::from(index))?;
    vellum_card_text::render_form(form)
}

/// The label for an option of `Purpose::ChooseKeyword`: a keyword bit when every choice in the
/// resolving ability's `ModifyByChoice` is a keyword, or the choice at `index` when any is not.
pub fn choose_keyword_label<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    value: u8,
) -> String {
    if let Some(ability) = obs.shown().stack().last().and_then(|e| e.ability_in(t)) {
        for effect in ability.data_effects() {
            if let vellum_card::Effect::ModifyByChoice(by) = effect
                && by
                    .choices
                    .iter()
                    .any(|c| !matches!(c, vellum_card::Modification::AddKeywords(_)))
                && let Some(choice) = by.choices.get(usize::from(value))
            {
                return vellum_card_text::render_by_choice_option(choice);
            }
        }
    }
    vellum_card_text::render_keyword(vellum_card::Keywords(1 << value))
}
