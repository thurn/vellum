//! The shortcut proposal's wire types read back as themselves from their JSON.

use serde::Serialize;
use serde::de::DeserializeOwned;
use vellum_protocol::Status;
use vellum_protocol::ipc::{CancelProposalRequest, ProposeRequest, RespondRequest};
use vellum_protocol::multiplayer::{SeatCommand, SeatPlayer, SeatView};
use vellum_protocol::protocol::{
    AlternativeView, OptionView, ProposalView, ShortcutOffer, ShortcutResponse, ShortcutRun, Side,
};
use vellum_protocol::{DecisionId, SessionError, SessionId};

fn round_trips<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(value: &T) {
    let json = serde_json::to_string(value).unwrap();
    assert_eq!(&serde_json::from_str::<T>(&json).unwrap(), value, "{json}");
}

fn seat(name: &str) -> SeatView {
    SeatView {
        player: SeatPlayer::Guest { name: name.into() },
        deck: Some("mono-red".into()),
        ready: true,
        connected: true,
    }
}

fn proposal() -> ProposalView {
    ProposalView {
        proposal: 7,
        proposer: seat("Mara"),
        card: "Kiki-Jiki, Mirror Breaker".into(),
        summary: "Each iteration makes one hasty Pestermite token.".into(),
        count: Some(40),
        picks: vec!["Untap Kiki-Jiki".into()],
    }
}

#[test]
fn a_shortcut_offer_with_options_round_trips() {
    round_trips(&ShortcutOffer {
        offer: 2,
        card: "Kiki-Jiki, Mirror Breaker".into(),
        summary: "Each iteration makes one hasty Pestermite token.".into(),
        outcome: ShortcutRun::Times {
            default: 10,
            max: 1000,
        },
        options: vec![OptionView {
            label: "Pestermite's trigger".into(),
            alternatives: vec![
                AlternativeView {
                    label: "Untap Kiki-Jiki".into(),
                    works: true,
                },
                AlternativeView {
                    label: "Tap a land".into(),
                    works: false,
                },
            ],
        }],
        opponents: vec![Side::new(1), Side::new(2)],
    });
}

#[test]
fn a_proposal_round_trips_in_both_statuses() {
    round_trips(&Status::Proposed {
        proposal: proposal(),
    });
    round_trips(&Status::AwaitingResponses {
        proposal: ProposalView {
            count: None,
            picks: Vec::new(),
            ..proposal()
        },
    });
}

#[test]
fn every_response_round_trips_as_a_request_and_a_seat_command() {
    for response in [ShortcutResponse::Accept, ShortcutResponse::RespondAt(3)] {
        let request = RespondRequest {
            proposal: 7,
            response,
        };
        round_trips(&request);
        round_trips(&SeatCommand::Respond(request));
    }
    round_trips(&SeatCommand::CancelProposal(CancelProposalRequest {
        proposal: 7,
    }));
    round_trips(&SessionError::NoProposal { proposal: 7 });
}

#[test]
fn a_proposal_without_picks_or_opponent_reads_as_one_with_none() {
    let decision = DecisionId {
        session: SessionId(4),
        seq: 12,
    };
    let request: ProposeRequest = serde_json::from_value(serde_json::json!({
        "decision": {"session": 4, "seq": 12},
        "offer": 1,
        "count": 20,
    }))
    .unwrap();
    assert_eq!(
        request,
        ProposeRequest {
            decision,
            offer: 1,
            count: 20,
            picks: Vec::new(),
            opponent: None,
        }
    );
    round_trips(&ProposeRequest {
        picks: vec![1, 0],
        opponent: Some(Side::new(2)),
        ..request
    });
}
