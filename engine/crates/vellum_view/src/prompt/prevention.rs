//! The question whether to prevent some of the damage a source would deal to a player
//! ([`Purpose::MayPrevent`](vellum_engine::card::Purpose::MayPrevent)).

use vellum_engine::{Decision, GameTable, Layout, Observation};
use vellum_messages::Msg;

use super::PromptView;
use crate::protocol::{Side, side};

/// "Prevent 3 damage to you?", with the source of the damage below it while that is still there.
pub(super) fn word<L: Layout>(
    view: &mut PromptView,
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) {
    let Some(player) = d.prompt.prevents_damage_to() else {
        return;
    };
    let count = i64::from(d.prompt.count);
    view.title = match side(obs, player) {
        Side::YOU => Msg::prompt_may_prevent_you(count),
        _ if obs.shown().seated().count() == 2 => Msg::prompt_may_prevent_opponent(count),
        other => {
            let seat = i64::try_from(other.index()).unwrap_or(i64::MAX);
            Msg::prompt_may_prevent_player(count, Msg::hud_shortcut_seat(seat))
        }
    };
    if let Some(source) = d.about.sole().and_then(|slot| obs.copiable(slot)) {
        view.subtitle = Msg::prompt_may_prevent_source(source.name(t));
    }
}
