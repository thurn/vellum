//! Whose life total a player gets, asked as a choice of a player
//! ([`Purpose::ChoosePlayer`](vellum_engine::card::Purpose::ChoosePlayer) whose count names the
//! player who gets the total).

use vellum_engine::ids::Seat;
use vellum_engine::{Decision, GameTable, Layout, Observation};
use vellum_messages::Msg;

use super::PromptView;
use crate::protocol::{Side, side};

/// "Choose whose life total you get." The count is one more than the seat of the player who gets
/// it, and zero for every other choice of a player, which keeps its words.
pub(super) fn word<L: Layout>(view: &mut PromptView, obs: Observation<'_, L>, d: &Decision<L>) {
    if d.prompt.votes_for().is_some() {
        return;
    }
    let Some(seat) = d.prompt.count.checked_sub(1) else {
        return;
    };
    let player = Seat::new(u8::try_from(seat).unwrap_or_default());
    view.subtitle = match side(obs, player) {
        Side::YOU => Msg::prompt_redistribute_life_you(),
        _ if obs.shown().seated().count() == 2 => Msg::prompt_redistribute_life_opponent(),
        other => {
            let seat = i64::try_from(other.index()).unwrap_or(i64::MAX);
            Msg::prompt_redistribute_life_player(Msg::hud_shortcut_seat(seat))
        }
    };
}

/// "For yourself." under "Choose One", where one player answers a question about each player in turn
/// ([`vellum_card::ChoiceEffect::CollectOptions`]). The count is one more than the seat of the player
/// the answer is for, and zero for every other choice of an instruction, which keeps its words.
pub(super) fn word_option<L: Layout>(
    view: &mut PromptView,
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) {
    // "Choose left or right": the buttons are the two directions.
    if crate::protocol::direction(t, obs, 0).is_some() {
        view.title = Msg::prompt_direction_unnamed();
        return;
    }
    let Some(seat) = d.prompt.count.checked_sub(1) else {
        return;
    };
    let player = Seat::new(u8::try_from(seat).unwrap_or_default());
    view.subtitle = match side(obs, player) {
        Side::YOU => Msg::prompt_option_for_you(),
        _ if obs.shown().seated().count() == 2 => Msg::prompt_option_for_opponent(),
        other => {
            let seat = i64::try_from(other.index()).unwrap_or(i64::MAX);
            Msg::prompt_option_for_player(Msg::hud_shortcut_seat(seat))
        }
    };
}
