//! Every multiplayer message reads back as itself from its JSON.

use serde_json::json;
use vellum_protocol::{
    CandidateIndex, DecisionId, MatchLength, MatchOptions, PlayerView, SessionError, SessionId,
    StartRequest, StopsSetting, SupplementLists,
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
                attractions: 0,
                sticker_sheets: 0,
            },
            SeatView {
                player: SeatPlayer::Guest {
                    name: "Mara".into(),
                },
                deck: None,
                ready: false,
                connected: false,
                attractions: 0,
                sticker_sheets: 0,
            },
            SeatView {
                player: SeatPlayer::Open,
                deck: None,
                ready: false,
                connected: false,
                attractions: 0,
                sticker_sheets: 0,
            },
            SeatView {
                player: SeatPlayer::Agent,
                deck: Some("mono-blue".into()),
                ready: true,
                connected: true,
                attractions: 0,
                sticker_sheets: 0,
            },
        ],
        you: 1,
        state: RoomState::Gathering,
        supplement: None,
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
            modules: [("dandan".into(), "v1".into())].into(),
            name: "Mara".into(),
            attempt: "0f3a9c12".into(),
            relay: Some(1),
        },
        Message::Hello {
            wire: "9c41e07ab2d35f18".into(),
            version: None,
            modules: std::collections::BTreeMap::new(),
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
        Message::PickSupplement {
            supplement: Some(SupplementLists {
                attractions: vec![(1, "unf:218a".into())],
                sticker_sheets: vec![(1, "sunf:12".into())],
            }),
        },
        Message::PickSupplement { supplement: None },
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
            with: Vec::new(),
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

fn sideboard_rows(rows: &[(u8, &str)]) -> Vec<(u8, String)> {
    rows.iter()
        .map(|&(count, name)| (count, name.into()))
        .collect()
}

#[test]
fn best_of_three_preview_split_allows_edits_until_done() {
    use vellum_protocol::sideboard::SideboardPool;

    let opening = DeckSplit {
        main: sideboard_rows(&[(60, "Island")]),
        sideboard: sideboard_rows(&[(15, "Plains")]),
    };
    let pool = SideboardPool::new(&opening, 60, 15).unwrap();
    let unchanged = pool.validate(&opening.main, &[]).unwrap();
    assert_eq!(unchanged.split, opening);

    let larger = sideboard_rows(&[(60, "Island"), (1, "Plains")]);
    let allowed = pool.validate(&larger, &[]).unwrap();
    assert_eq!(allowed.split.sideboard, sideboard_rows(&[(14, "Plains")]));

    let smaller = sideboard_rows(&[(59, "Island")]);
    let draft = pool.preview(&smaller, &[]).unwrap();
    assert_eq!((draft.main_count, draft.sideboard_count), (59, 16));
    assert_eq!(
        draft.split.sideboard,
        sideboard_rows(&[(1, "Island"), (15, "Plains")])
    );
    assert_eq!(
        pool.validate(&smaller, &[]),
        Err(SideboardError::MainTooSmall { minimum: 60 })
    );

    let all_owned = sideboard_rows(&[(60, "Island"), (15, "Plains")]);
    assert!(
        pool.validate(&all_owned, &[])
            .unwrap()
            .split
            .sideboard
            .is_empty()
    );

    let after_gain = DeckSplit {
        main: opening.main,
        sideboard: sideboard_rows(&[(15, "Plains"), (1, "Forest")]),
    };
    let pool = SideboardPool::new(&after_gain, 60, 15).unwrap();
    assert_eq!(
        pool.preview(&after_gain.main, &[]).unwrap().sideboard_count,
        16
    );
    assert_eq!(
        pool.validate(&after_gain.main, &[]),
        Err(SideboardError::SideboardTooLarge { maximum: 15 })
    );
    let fallback = pool.fallback("Island", u16::MAX).unwrap();
    assert_eq!(
        fallback.split.main,
        sideboard_rows(&[(1, "Forest"), (60, "Island")])
    );
    assert_eq!(fallback.split.sideboard, sideboard_rows(&[(15, "Plains")]));
    assert_eq!(pool.validate(&fallback.split.main, &[]).unwrap(), fallback);
}

#[test]
fn best_of_three_split_checks_and_merges_duplicate_rows() {
    use vellum_protocol::sideboard::SideboardPool;

    let opening = DeckSplit {
        main: sideboard_rows(&[(30, "Island"), (30, "Island")]),
        sideboard: sideboard_rows(&[(1, "Island")]),
    };
    let pool = SideboardPool::new(&opening, 60, 15).unwrap();
    let split = pool.validate(&opening.main, &[]).unwrap().split;
    assert_eq!(split.main, sideboard_rows(&[(60, "Island")]));
    assert_eq!(split.sideboard, sideboard_rows(&[(1, "Island")]));

    for bad in [
        vec![(u8::MAX, "Island".into()); 258],
        sideboard_rows(&[(60, "Island"), (0, "Island")]),
    ] {
        assert_eq!(
            pool.validate(&bad, &[]),
            Err(SideboardError::InvalidCount {
                name: "Island".into()
            })
        );
    }
    for (rows, name) in [
        (sideboard_rows(&[(60, "Island"), (2, "Island")]), "Island"),
        (sideboard_rows(&[(60, "Island"), (1, "Forest")]), "Forest"),
    ] {
        assert_eq!(
            pool.validate(&rows, &[]),
            Err(SideboardError::OutsidePool { name: name.into() })
        );
    }
}

#[test]
fn best_of_three_split_authorizes_exactly_the_owned_pool_shortage() {
    use vellum_protocol::sideboard::SideboardPool;

    let mut opening = DeckSplit {
        main: sideboard_rows(&[(57, "Island")]),
        sideboard: sideboard_rows(&[(1, "Counterspell")]),
    };
    let pool = SideboardPool::new(&opening, 60, 15).unwrap();
    assert_eq!(pool.constraints().basic_land_deficit, 2);
    assert_eq!(
        pool.preview(&opening.main, &[]).unwrap().error,
        Some(SideboardError::InvalidBasicLands { required: 2 })
    );
    let picked = sideboard_rows(&[(1, "Forest"), (1, "Island")]);
    let main = sideboard_rows(&[(1, "Counterspell"), (1, "Forest"), (58, "Island")]);
    let legal = pool.validate(&main, &picked).unwrap();
    assert_eq!(legal.basic_additions, picked);
    assert!(legal.split.sideboard.is_empty());

    let duplicate_pick = sideboard_rows(&[(1, "Island"), (1, "Island")]);
    let main = sideboard_rows(&[(1, "Counterspell"), (59, "Island")]);
    assert_eq!(
        pool.validate(&main, &duplicate_pick)
            .unwrap()
            .basic_additions,
        sideboard_rows(&[(2, "Island")])
    );

    for invalid in [
        Vec::new(),
        sideboard_rows(&[(3, "Island")]),
        sideboard_rows(&[(2, "Counterspell")]),
    ] {
        assert_eq!(
            pool.validate(&opening.main, &invalid),
            Err(SideboardError::InvalidBasicLands { required: 2 })
        );
    }

    opening.main.push((2, "Swamp".into()));
    let pool = SideboardPool::new(&opening, 60, 15).unwrap();
    assert_eq!(
        pool.validate(&opening.main, &picked),
        Err(SideboardError::InvalidBasicLands { required: 0 })
    );
    let fallback = pool.fallback("Island", u16::MAX).unwrap();
    assert!(fallback.basic_additions.is_empty());
    assert!(fallback.split.sideboard.is_empty());
}
