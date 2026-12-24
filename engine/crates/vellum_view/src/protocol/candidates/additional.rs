//! The choice between a spell's additional costs, with a button for each.

use vellum_engine::state::Pending;
use vellum_engine::{Decision, GameTable, Layout, Observation};
use vellum_messages::Msg;

/// Whether `d` asks which of several additional costs its player pays for the spell they cast, as
/// "blight 2 or pay {1}" does.
pub fn asks_additional_cost<L: Layout>(obs: Observation<'_, L>, d: &Decision<L>) -> bool {
    d.prompt.purpose == vellum_card::Purpose::CostChoice
        && matches!(obs.shown().pending(), Pending::Casting(_))
        && obs.stack().last().is_some_and(|e| e.spell().is_some())
}

/// The button of the additional cost at `index` ([`asks_additional_cost`]): "Pay {1}." or
/// "Blight 2."
pub fn additional_cost_label<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    index: u8,
) -> Option<Msg> {
    let cost = vellum_engine::cost_alternatives(obs.shown(), t).get(usize::from(index))?;
    let text = vellum_card::render::render_cost(cost);
    Some(if text.starts_with('{') {
        Msg::prompt_additional_cost_pay(text)
    } else {
        Msg::prompt_additional_cost_option(text)
    })
}
