//! Every multiplayer message reads back as itself from its JSON.

use serde_json::json;
use vellum_protocol::{
    CandidateIndex, DecisionId, MatchLength, MatchOptions, PlayerView, SessionError, SessionId,
    StartRequest, StopsSetting,
    ipc::{
        CancelProposalRequest, CancelRequest, ChooseRequest, ConcedeRequest, DelegateRequest,
        PassOnRequest, ProposeRequest, RespondRequest, SetStopsRequest, SubmitSideboardRequest,
        UndoRequest,
    },
    match_play::{
        DeckSplit, MatchChange, MatchId, MatchPhase, MatchReadiness, MatchView, MatchWins,
        SideboardAccepted, SideboardConstraints, SideboardError, SideboardView,
    },
    multiplayer::{
        Message, Refusal, RoomState, RoomView, SeatCommand, SeatPlayer, SeatReply, SeatView,
    },
    prompt::{Click, ClickReply, ClickRequest},
    protocol::{LossReason, OutcomeView, ShortcutResponse, Side},
    testing::ViewBuilder,
};

const DECISION: DecisionId = DecisionId {
    session: SessionId(4),
    seq: 12,
};

fn room() -> RoomView {
    RoomView {
        mode: None,
        options: MatchOptions::default(),
        format: "commander".into(),
        invite: "https://playvellum.com/j#code".into(),
        seats: vec![
            SeatView {
                player: SeatPlayer::Host {
                    name: "Derek".into(),
                },
                deck: Some("mono-red".into()),
                ready: true,
                connected: true,
            },
            SeatView {
                player: SeatPlayer::Guest {
                    name: "Mara".into(),
                },
                deck: None,
                ready: false,
                connected: false,
            },
            SeatView {
                player: SeatPlayer::Open,
                deck: None,
                ready: false,
                connected: false,
            },
            SeatView {
                player: SeatPlayer::Agent,
                deck: Some("mono-blue".into()),
                ready: true,
                connected: true,
            },
        ],
        you: 1,
        state: RoomState::Gathering,
    }
}

fn commands() -> Vec<SeatCommand> {
    vec![
        SeatCommand::SubmitSideboard(SubmitSideboardRequest {
            match_id: MatchId(4),
            completed_game: 1,
            main: vec![(59, "Mountain".into()), (1, "Forest".into())],
            basic_additions: vec![(1, "Forest".into())],
        }),
        SeatCommand::Choose(ChooseRequest {
            decision: DECISION,
            index: CandidateIndex(2),
            continuation: Some(true),
        }),
        SeatCommand::Click(ClickRequest {
            decision: DECISION,
            revision: 3,
            click: Click::Entry { index: 1 },
        }),
        SeatCommand::Click(ClickRequest {
            decision: DECISION,
            revision: 4,
            click: Click::Throw {
                release: vellum_protocol::throw::Release {
                    x: -415,
                    y: 12_000,
                    vx: 342,
                    vy: -680,
                    yaw: 4500,
                },
            },
        }),
        SeatCommand::Cancel(CancelRequest { decision: DECISION }),
        SeatCommand::Undo(UndoRequest { decision: DECISION }),
        SeatCommand::PassOn(PassOnRequest { decision: DECISION }),
        SeatCommand::Delegate(DelegateRequest { decision: DECISION }),
        SeatCommand::SetStops(SetStopsRequest {
            session: SessionId(4),
            stops: StopsSetting::SMART,
        }),
        SeatCommand::Concede(ConcedeRequest {
            session: SessionId(4),
        }),
        SeatCommand::Shortcut(ProposeRequest {
            decision: DECISION,
            offer: 1,
            count: 20,
            picks: vec![1],
            opponent: Some(vellum_protocol::protocol::Side::new(2)),
        }),
        SeatCommand::Respond(RespondRequest {
            proposal: 3,
            response: ShortcutResponse::RespondAt(4),
        }),
        SeatCommand::Respond(RespondRequest {
            proposal: 3,
            response: ShortcutResponse::Accept,
        }),
        SeatCommand::CancelProposal(CancelProposalRequest { proposal: 3 }),
    ]
}

fn messages() -> Vec<Message> {
    let mut messages = vec![
        Message::Hello {
            wire: "9c41e07ab2d35f18".into(),
            version: Some("91c1da6805".into()),
            name: "Mara".into(),
            attempt: "0f3a9c12".into(),
            relay: Some(1),
        },
        Message::Hello {
            wire: "9c41e07ab2d35f18".into(),
            version: None,
            name: String::new(),
            attempt: "b7d40e5a".into(),
            relay: None,
        },
        Message::Probe {
            wire: "9c41e07ab2d35f18".into(),
        },
        Message::Lobby(Some(vellum_protocol::multiplayer::LobbySummary {
            host: "Ari".into(),
            format: "constructed".into(),
            open_seats: 1,
            seats: 2,
        })),
        Message::Lobby(None),
        Message::Welcome {
            seat: 1,
            room: room(),
        },
        Message::Refused(Refusal::Mismatch {
            version: Some("91c1da6805".into()),
        }),
        Message::Refused(Refusal::Mismatch { version: None }),
        Message::Refused(Refusal::Full),
        Message::Refused(Refusal::Started),
        Message::Room(room()),
        Message::Room(RoomView {
            state: RoomState::Playing {
                session: SessionId(4),
            },
            ..room()
        }),
        Message::Room(RoomView {
            state: RoomState::Over,
            ..room()
        }),
        Message::PickDeck {
            deck: "mono-red".into(),
        },
        Message::Ready(true),
        Message::Leave,
        Message::Reply {
            n: 7,
            reply: SeatReply::Click(Ok(ClickReply::Answered)),
        },
        Message::Reply {
            n: 8,
            reply: SeatReply::Click(Err(SessionError::NotDeciding)),
        },
        Message::Reply {
            n: 9,
            reply: SeatReply::DecisionAction {
                decision: DECISION,
                result: Err(SessionError::NothingToUndo),
            },
        },
        Message::Reply {
            n: 10,
            reply: SeatReply::Done(Ok(())),
        },
        Message::Update(Box::new(ViewBuilder::sample().update())),
        Message::Ping { n: 3 },
        Message::Pong { n: 3 },
    ];
    messages.extend(match_messages());
    messages.extend(
        commands()
            .into_iter()
            .enumerate()
            .map(|(n, command)| Message::Command {
                n: n as u64,
                command,
            }),
    );
    messages
}

fn match_messages() -> [Message; 4] {
    [
        Message::Reply {
            n: 11,
            reply: SeatReply::Sideboard(Ok(SideboardAccepted {
                match_id: MatchId(4),
                completed_game: 1,
                locked: DeckSplit {
                    main: vec![(59, "Mountain".into()), (1, "Forest".into())],
                    sideboard: vec![],
                },
            })),
        },
        Message::Reply {
            n: 12,
            reply: SeatReply::Sideboard(Err(SideboardError::InvalidBasicLands { required: 1 })),
        },
        Message::Room(RoomView {
            format: "constructed".into(),
            options: MatchOptions {
                match_length: MatchLength::BestOfThree,
                ante: true,
            },
            seats: room().seats.into_iter().take(2).collect(),
            ..room()
        }),
        Message::Update(Box::new(match_update())),
    ]
}

#[test]
fn best_of_three_multiplayer_contract_round_trips() {
    for message in messages() {
        let json = serde_json::to_string(&message).unwrap();
        assert_eq!(
            serde_json::from_str::<Message>(&json).unwrap(),
            message,
            "{json}"
        );
    }
}

#[test]
fn multiplayer_messages_use_snake_case_names() {
    assert_eq!(
        serde_json::to_value(Message::PickDeck {
            deck: "mono-red".into()
        })
        .unwrap(),
        json!({"pick_deck": {"deck": "mono-red"}})
    );
    assert_eq!(
        serde_json::to_value(Message::Refused(Refusal::Full)).unwrap(),
        json!({"refused": "full"})
    );
    assert_eq!(
        serde_json::to_value(Message::Command {
            n: 1,
            command: SeatCommand::PassOn(PassOnRequest { decision: DECISION }),
        })
        .unwrap(),
        json!({"command": {"n": 1, "command": {"pass_on": {"decision": {"session": 4, "seq": 12}}}}})
    );
    assert_eq!(
        serde_json::to_value(Message::Command {
            n: 2,
            command: SeatCommand::Respond(RespondRequest {
                proposal: 3,
                response: ShortcutResponse::RespondAt(4),
            }),
        })
        .unwrap(),
        json!({"command": {"n": 2, "command": {"respond": {"proposal": 3, "response": {"respondAt": 4}}}}})
    );
}

#[test]
fn best_of_three_legacy_contract_defaults_to_one_game() {
    let request: StartRequest = serde_json::from_value(json!({"agent": "random"})).unwrap();
    assert_eq!(request.match_length, MatchLength::One);
    assert!(!request.ante);
    assert!(
        serde_json::to_value(request)
            .unwrap()
            .get("matchLength")
            .is_none()
    );

    let legacy_room = serde_json::to_value(room()).unwrap();
    assert!(legacy_room.get("options").is_none());
    assert_eq!(
        serde_json::from_value::<RoomView>(legacy_room)
            .unwrap()
            .options,
        MatchOptions::default()
    );

    let legacy_view = serde_json::to_value(ViewBuilder::sample().build()).unwrap();
    assert!(legacy_view.get("matchView").is_none());
    assert!(
        serde_json::from_value::<PlayerView>(legacy_view)
            .unwrap()
            .match_view
            .is_none()
    );
}

fn split() -> DeckSplit {
    DeckSplit {
        main: vec![(59, "Mountain".into())],
        sideboard: vec![],
    }
}

fn match_update() -> vellum_protocol::GameUpdate {
    let mut update = ViewBuilder::sample().update();
    update.view.match_view = Some(MatchView {
        match_id: MatchId(4),
        game_number: 1,
        wins: MatchWins {
            you: 0,
            opponent: 1,
        },
        phase: MatchPhase::Sideboarding,
        readiness: MatchReadiness {
            you: false,
            opponent: true,
        },
        last_result: Some(OutcomeView::Win {
            winner: Side::OPPONENT,
            reason: LossReason::Life,
            by: None,
        }),
        changes: vec![MatchChange::OwnershipTransfer {
            name: "Mountain".into(),
            from: Side::YOU,
            to: Side::OPPONENT,
        }],
        sideboard: Some(SideboardView {
            opening: split(),
            constraints: SideboardConstraints {
                min_main: 60,
                max_sideboard: 15,
                basic_land_deficit: 1,
            },
            locked: None,
        }),
        remaining_ms: Some(60_000),
    });
    update
}
