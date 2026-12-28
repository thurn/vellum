//! The offer of a token that would attack one more player, as myriad makes it for each opponent
//! other than the defending player ([`Purpose::May`] with that player in its count).

use vellum_engine::card::{Place, Prompt, Purpose};
use vellum_engine::ids::Seat;
use vellum_engine::{Decision, Layout, Observation};
use vellum_messages::Msg;

use super::PromptView;
use crate::protocol::side;

/// Whether `prompt` offers a token that would attack the player its count names. The count is one
/// more than their seat.
pub(super) fn names_attacked(prompt: &Prompt) -> bool {
    prompt.purpose == Purpose::May
        && prompt.places == [Place::Battlefield, Place::None]
        && prompt.count > 0
}

/// "Create a token copy?", and below it "Attacking Opponent 2".
pub(super) fn word<L: Layout>(view: &mut PromptView, obs: Observation<'_, L>, d: &Decision<L>) {
    let seat = u8::try_from(d.prompt.count.saturating_sub(1)).unwrap_or_default();
    let place = side(obs, Seat::new(seat)).index();
    let place = i64::try_from(place).unwrap_or(i64::MAX);
    view.title = Msg::prompt_may_copy_itself_title();
    view.subtitle = Msg::prompt_may_copy_itself_attacking(Msg::hud_shortcut_seat(place));
}
