//! Whose dice a player chooses a roll to ignore of
//! ([`Purpose::IgnoreDie`](vellum_engine::card::Purpose::IgnoreDie)).

use vellum_engine::{Decision, Layout, Observation};
use vellum_messages::Msg;

use super::PromptView;
use crate::protocol::{Side, side};

/// "Choose one of your opponent's rolls to ignore." The player who chooses need not be the one who
/// rolled.
pub(super) fn word<L: Layout>(view: &mut PromptView, obs: Observation<'_, L>, d: &Decision<L>) {
    let Some(roller) = d.prompt.die_roller() else {
        return;
    };
    view.subtitle = match side(obs, roller) {
        Side::YOU => Msg::prompt_ignore_die_yours(),
        _ if obs.shown().seated().count() == 2 => Msg::prompt_ignore_die_opponent(),
        other => {
            let seat = i64::try_from(other.index()).unwrap_or(i64::MAX);
            Msg::prompt_ignore_die_player(Msg::hud_shortcut_seat(seat))
        }
    };
}
