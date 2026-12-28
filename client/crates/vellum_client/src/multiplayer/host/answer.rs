//! The host's answer to a guest's command for its own seat during the game: the `Sessions`
//! command of the same name, acting for that seat only.

use vellum_protocol::match_play::SideboardError;
use vellum_protocol::multiplayer::{SeatCommand, SeatReply};
use vellum_protocol::{SessionError, SessionId};
use vellum_session::{Seat, Sessions};

/// The reply to the command of the guest at `seat`, which acts only for that seat. Without a
/// game in progress it is refused.
pub(super) fn answer(
    sessions: &Sessions,
    seat: Seat,
    game: Option<SessionId>,
    command: &SeatCommand,
) -> SeatReply {
    let decided = |decision, result| SeatReply::DecisionAction { decision, result };
    if game.is_none() {
        let error = SessionError::Ended;
        return match command {
            SeatCommand::SubmitSideboard(_) => {
                SeatReply::Sideboard(Err(SideboardError::Session { error }))
            }
            SeatCommand::Click(_) => SeatReply::Click(Err(error)),
            SeatCommand::Choose(r) => decided(r.decision, Err(error)),
            SeatCommand::Cancel(r) => decided(r.decision, Err(error)),
            SeatCommand::Undo(r) => decided(r.decision, Err(error)),
            SeatCommand::Delegate(r) => decided(r.decision, Err(error)),
            SeatCommand::Shortcut(r) => decided(r.decision, Err(error)),
            SeatCommand::PassOn(_)
            | SeatCommand::SetStops(_)
            | SeatCommand::Concede(_)
            | SeatCommand::Respond(_)
            | SeatCommand::CancelProposal(_) => SeatReply::Done(Err(error)),
        };
    }
    match command {
        SeatCommand::SubmitSideboard(request) => {
            SeatReply::Sideboard(sessions.submit_sideboard_as(seat, request))
        }
        &SeatCommand::Click(r) => SeatReply::Click(sessions.click_as(seat, r)),
        &SeatCommand::Choose(r) => decided(r.decision, sessions.choose_as(seat, r)),
        SeatCommand::Cancel(r) => decided(r.decision, sessions.cancel_as(seat, r.decision)),
        SeatCommand::Undo(r) => decided(r.decision, sessions.undo_as(seat, r.decision)),
        SeatCommand::Delegate(r) => decided(r.decision, sessions.delegate_as(seat, r.decision)),
        SeatCommand::Shortcut(r) => decided(r.decision, sessions.propose_as(seat, r.clone())),
        SeatCommand::PassOn(r) => SeatReply::Done(sessions.pass_on_as(seat, r.decision)),
        SeatCommand::SetStops(r) => {
            SeatReply::Done(sessions.set_stops_as(seat, r.session, r.stops))
        }
        SeatCommand::Concede(r) => SeatReply::Done(sessions.concede_as(seat, r.session)),
        &SeatCommand::Respond(r) => SeatReply::Done(sessions.respond_shortcut_as(seat, r)),
        &SeatCommand::CancelProposal(r) => SeatReply::Done(sessions.cancel_proposal_as(seat, r)),
    }
}
