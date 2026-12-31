//! Starts the game from the new-game form.

use kit_scene::Context;
use vellum_protocol::{SessionId, StartRequest};

use super::deck::Setup;
use super::{Command, Request, State, Waiting, seed, work};

/// Starts the game the form asks for, after asking to confirm when a game `going_on` would be
/// conceded first. Returns whether the screen changed.
pub(super) fn start(
    state: &mut State,
    going_on: Option<SessionId>,
    context: &mut Context<'_, Command, Request>,
) -> bool {
    let Some(agent) = state.agent.clone() else {
        return false;
    };
    let mode = state.format;
    let Some(deck) = state.chosen(mode) else {
        return false;
    };
    // Nothing shows the seed, so text that is not one deals from the clock.
    let seed = seed(&state.seed).unwrap_or(None);
    if let Some(session) = going_on {
        if state.confirming != Some(session) {
            state.confirming = Some(session);
            context.request(Request::ConfirmReplacement);
            return true;
        }
        context.command(Command::Concede(session));
    }
    let fair = state.fair;
    let options = mode.options(state.match_options);
    let request = StartRequest {
        mode: Some(mode.selected()),
        format: None,
        match_length: options.match_length,
        ante: options.ante,
        opponents: (mode.setup == Setup::Pod).then(|| state.opponents_in(mode)),
        deck: deck.key().to_owned(),
        opponent_deck: (state.opponent_chosen(mode))
            .filter(|_| mode.setup == Setup::Match)
            .map(|deck| deck.key().to_owned()),
        agent,
        seed,
        fair,
        work: Some(work(state.effort())),
        supplements: state.solo_supplements(),
    };
    context.command(Command::Start(request));
    state.confirming = None;
    state.supplements.refusal = None;
    state.open = None;
    if fair {
        // The game screen would show the previous game until the deal is judged.
        state.waiting = Waiting::Deal;
    } else {
        state.waiting = Waiting::Nothing;
        context.request(Request::EnterGame);
    }
    true
}
