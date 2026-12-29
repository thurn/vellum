//! Starts the game from the new-game form.

use kit_scene::Context;
use vellum_protocol::{COMMANDER_FORMAT, MatchLength, SessionId, StartRequest};

use super::{Command, DeckPick, FormatPick, Request, State, Waiting, seed, work};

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
    let request = match state.format {
        // The session seats the other Commander decks in the AI seats.
        FormatPick::Commander => StartRequest {
            mode: None,
            match_length: MatchLength::One,
            format: Some(COMMANDER_FORMAT.to_owned()),
            opponents: Some(state.opponents),
            agent,
            seed,
            fair,
            deck: state.commander.key().to_owned(),
            opponent_deck: None,
            work: Some(work(state.effort())),
            ante: false,
        },
        // Both players draw from the shared deck, so the opponent names no deck of their own.
        FormatPick::Dandan => StartRequest {
            mode: None,
            match_length: MatchLength::One,
            format: None,
            opponents: None,
            agent,
            seed,
            fair,
            deck: DeckPick::first_shared().key().to_owned(),
            opponent_deck: None,
            work: Some(work(state.effort())),
            ante: false,
        },
        FormatPick::Constructed => StartRequest {
            mode: None,
            match_length: state.match_options.match_length,
            format: None,
            opponents: None,
            agent,
            seed,
            fair,
            deck: state.deck.key().to_owned(),
            opponent_deck: Some(state.opponent_deck.key().to_owned()),
            work: Some(work(state.effort())),
            ante: state.match_options.ante,
        },
    };
    context.command(Command::Start(request));
    state.confirming = None;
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
