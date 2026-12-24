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
    let values = obs.copiable(d.about.sole()?)?;
    let form = values.face(t).excepts.get(usize::from(index))?;
    vellum_card_text::render_form(form)
}
