//! Whose vote a player chooses, where one player chooses how each player votes
//! ([`vellum_engine::card::Prompt::votes_for`]).

use vellum_engine::ids::Seat;
use vellum_engine::{Decision, Layout, Observation};
use vellum_messages::Msg;

use super::PromptView;
use crate::protocol::side;

/// "Your opponent's vote", or "Opponent 2's vote" with several, below what the prompt asks. Every
/// other prompt keeps its words.
pub(super) fn word<L: Layout>(view: &mut PromptView, obs: Observation<'_, L>, d: &Decision<L>) {
    let Some(seat) = d.prompt.votes_for() else {
        return;
    };
    // It says a seat, and nothing of how much the prompt is about.
    view.count = None;
    view.subtitle = if obs.shown().seated().count() == 2 {
        Msg::prompt_vote_of_opponent()
    } else {
        let place = side(obs, Seat::new(seat)).index();
        let place = i64::try_from(place).unwrap_or(i64::MAX);
        Msg::prompt_vote_of_player(Msg::hud_shortcut_seat(place))
    };
}
