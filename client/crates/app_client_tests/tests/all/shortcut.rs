//! The responder modal and the proposer's waiting bar. While another player's shortcut asks the
//! viewer to answer (`Status::Proposed`), a modal that cannot be dismissed offers "Accept" and
//! "Respond at" with a stepper for the iteration; while the viewer's own proposal waits
//! (`Status::AwaitingResponses`), the bar says "Waiting for opponents" over "Cancel".

use app_client::command::SessionCommand;
use app_client::{Client, Input};
use kit_frame::frame::{Frame, Role};
use kit_ui::input::PointerPhase;
use vellum_protocol::ipc::{CancelProposalRequest, RespondRequest};
use vellum_protocol::protocol::{ProposalView, SessionId, ShortcutResponse, Side, Status};
use vellum_protocol::{GameUpdate, testing};

use super::flat_layer::{centre, client, find, pointer};

/// A millisecond, in the nanoseconds `Client::frame` takes.
const MS: u64 = 1_000_000;

fn proposal(count: Option<u32>) -> ProposalView {
    ProposalView {
        proposal: 9,
        proposer: Side::new(1),
        card: "Kiki-Jiki, Mirror Breaker".to_owned(),
        summary: "Copy Pestermite, which untaps Kiki-Jiki.".to_owned(),
        count,
        picks: vec!["Pestermite".to_owned()],
    }
}

/// A client whose latest view has the status `status`.
fn with(status: Status) -> Client {
    let mut view = testing::ViewBuilder::sample().build();
    view.status = status;
    let mut client = client();
    client.handle(Input::Update(Box::new(GameUpdate {
        session: SessionId(1),
        view,
    })));
    client
}

fn shown(frame: &Frame, role: Role, name: &str) -> bool {
    (frame.resolved.iter()).any(|element| element.role == role && frame.name(element.name) == name)
}

/// Presses the button named `name` in a settled frame drawn `at` milliseconds in.
fn press(client: &mut Client, at: u64, name: &str) {
    let frame = client.frame(at * MS);
    let point = centre(frame, find(frame, Role::Button, name));
    client.handle(pointer(PointerPhase::Down, point));
    client.handle(pointer(PointerPhase::Up, point));
}

#[test]
fn accept_sends_accept() {
    let mut client = with(Status::Proposed {
        proposal: proposal(Some(5)),
    });
    let frame = client.frame(2_000 * MS);
    assert!(shown(frame, Role::Button, "Respond at"));
    press(&mut client, 4_000, "Accept");
    assert_eq!(
        client.next_command(),
        Some(SessionCommand::RespondShortcut(RespondRequest {
            proposal: 9,
            response: ShortcutResponse::Accept,
        }))
    );
}

#[test]
fn stepping_to_three_and_responding_sends_respond_at_three() {
    let mut client = with(Status::Proposed {
        proposal: proposal(Some(5)),
    });
    press(&mut client, 2_000, "More");
    press(&mut client, 4_000, "More");
    assert_eq!(
        client.next_command(),
        None,
        "the stepper is the client's own"
    );
    press(&mut client, 6_000, "Respond at");
    assert_eq!(
        client.next_command(),
        Some(SessionCommand::RespondShortcut(RespondRequest {
            proposal: 9,
            response: ShortcutResponse::RespondAt(3),
        }))
    );
}

#[test]
fn the_stepper_stops_at_the_count() {
    let mut client = with(Status::Proposed {
        proposal: proposal(Some(2)),
    });
    for step in 0..4 {
        press(&mut client, 2_000 + 2_000 * step, "More");
    }
    press(&mut client, 12_000, "Respond at");
    assert_eq!(
        client.next_command(),
        Some(SessionCommand::RespondShortcut(RespondRequest {
            proposal: 9,
            response: ShortcutResponse::RespondAt(2),
        }))
    );
}

#[test]
fn the_responder_modal_has_no_way_to_dismiss_it() {
    let mut client = with(Status::Proposed {
        proposal: proposal(None),
    });
    let frame = client.frame(2_000 * MS);
    assert!(!shown(frame, Role::Button, "Cancel"));
    assert!(!shown(frame, Role::Button, "Close"));
}

#[test]
fn cancel_while_waiting_takes_the_proposal_back() {
    let mut client = with(Status::AwaitingResponses {
        proposal: proposal(Some(5)),
    });
    let frame = client.frame(2_000 * MS);
    assert!(shown(frame, Role::Button, "Waiting for opponents"));
    press(&mut client, 4_000, "Cancel");
    assert_eq!(
        client.next_command(),
        Some(SessionCommand::CancelProposal(CancelProposalRequest {
            proposal: 9,
        }))
    );
}

/// A double press of "Accept" answers once. The second press came before the session's next
/// view and sent an answer to a proposal that was no longer open, which the session refused.
#[test]
fn a_second_press_of_accept_sends_nothing() {
    let mut client = with(Status::Proposed {
        proposal: proposal(Some(5)),
    });
    press(&mut client, 2_000, "Accept");
    assert!(matches!(
        client.next_command(),
        Some(SessionCommand::RespondShortcut(_))
    ));
    press(&mut client, 2_050, "Accept");
    press(&mut client, 4_000, "Respond at");
    assert_eq!(client.next_command(), None, "the proposal is answered");
}

/// A double press of the waiting bar's "Cancel" takes the proposal back once.
#[test]
fn a_second_press_of_cancel_sends_nothing() {
    let mut client = with(Status::AwaitingResponses {
        proposal: proposal(Some(5)),
    });
    press(&mut client, 2_000, "Cancel");
    assert!(matches!(
        client.next_command(),
        Some(SessionCommand::CancelProposal(_))
    ));
    press(&mut client, 2_050, "Cancel");
    assert_eq!(client.next_command(), None, "the proposal is withdrawn");
}
