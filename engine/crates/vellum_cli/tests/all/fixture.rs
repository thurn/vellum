use vellum_session::ipc::FixtureMessage;
use vellum_session::protocol::{PlayerView, Side};
use vellum_session::{GameUpdate, Status};

use crate::common::TEST;
use vellum_session::protocol::Kind;

use vellum_cli::fixture::*;

#[test]
fn a_recording_stops_at_its_condition() {
    // Fixed decks: fuzz decks are drawn from every card, so a new card changes the game.
    let def: Definition = serde_json::from_value(serde_json::json!({
        "name": "t",
        "seed": 4,
        "decks": ["legacy-jeskai-control", "legacy-jeskai-control"],
        "agents": ["random", "random"],
        "until": "first target decision for seat 1",
    }))
    .unwrap();
    let messages = record_game(&TEST, &def, false).unwrap();
    let Some(FixtureMessage::Event { payload, .. }) = messages.last() else {
        panic!("a recording ends on a view");
    };
    let update: GameUpdate = serde_json::from_value(payload.clone()).unwrap();
    let Status::Deciding { decision } = update.view.status else {
        panic!("a recording stops at a decision");
    };
    assert_eq!(decision.kind, Kind::Target);
}

#[test]
fn deck_names_map_to_constructed_and_shared_decks() {
    let (format, decks) = start_decks(
        &TEST,
        &["legacy-jeskai-control".into(), "dimir-hogaak".into()],
    )
    .unwrap();
    assert_eq!(format, vellum_session::Format::constructed());
    assert!(!decks[0].is_empty() && !decks[1].is_empty());

    let (format, decks) = start_decks(&TEST, &["fuzz:7".into(), "fuzz:8".into()]).unwrap();
    assert_eq!(format, vellum_session::Format::constructed());
    assert_eq!(
        decks[0].iter().map(|(n, _)| usize::from(*n)).sum::<usize>(),
        40
    );
    assert_eq!(
        decks[1].iter().map(|(n, _)| usize::from(*n)).sum::<usize>(),
        40
    );

    let (format, decks) =
        start_decks(&TEST, &["forgetful-fish".into(), "forgetful-fish".into()]).unwrap();
    assert_eq!(format, vellum_session::Format::shared_deck());
    assert_eq!(
        decks[0].iter().map(|(n, _)| usize::from(*n)).sum::<usize>(),
        80
    );
    assert!(decks[1].is_empty());

    let (format, decks) =
        start_decks(&TEST, &["shared-fuzz:7".into(), "shared-fuzz:7".into()]).unwrap();
    assert_eq!(format, vellum_session::Format::shared_deck());
    assert_eq!(
        decks[0].iter().map(|(n, _)| usize::from(*n)).sum::<usize>(),
        80
    );
    assert!(decks[1].is_empty());
    // The deck is the one `shared_deck` deals for the seed.
    let expected = vellum_cards::decks::shared_deck(7, |s| TEST.fuzz_deck(s));
    let expected: Vec<(u8, String)> = expected.iter().map(|&(n, c)| (n, c.to_owned())).collect();
    assert_eq!(decks[0], expected);

    assert!(start_decks(&TEST, &["forgetful-fish".into(), "legacy-lands".into()]).is_err());
}

/// The views of `messages`, a recording.
fn views(messages: &[FixtureMessage]) -> Vec<PlayerView> {
    (messages.iter())
        .filter_map(|message| match message {
            FixtureMessage::Event { payload, .. } => Some(
                serde_json::from_value::<GameUpdate>(payload.clone())
                    .unwrap()
                    .view,
            ),
            FixtureMessage::Response { .. } => None,
        })
        .collect()
}

/// Seen from across the table, a recording is the same game to the same stop, a view of
/// each update the human was shown, from the other side and with nothing to decide: for a
/// seeded game, and for a board whose clicks play on past its stop.
#[test]
fn a_recording_from_across_the_table_shows_the_same_updates() {
    let seeded = serde_json::json!({
        "name": "t",
        "seed": 4,
        "decks": ["legacy-jeskai-control", "legacy-jeskai-control"],
        "agents": ["random", "random"],
        "until": "first target decision for seat 1",
    });
    let clicked = serde_json::json!({
        "name": "t",
        "board": "shape-pick",
        "until": "first priority decision for seat 0",
        "clicks": ["Counterspell", "Island", "press decline"],
    });
    for json in [seeded, clicked] {
        let def: Definition = serde_json::from_value(json).unwrap();
        let seats = def.seats().unwrap();
        assert_eq!(seats.len(), 2);
        let human = views(&record_from(&TEST, &def, seats[0]).unwrap());
        let across = views(&record_from(&TEST, &def, seats[1]).unwrap());
        assert_eq!(human.len(), across.len(), "{}", def.name);
        for (mine, theirs) in human.iter().zip(&across) {
            assert_eq!(mine.turn.number, theirs.turn.number);
            assert_eq!(mine.turn.step, theirs.turn.step);
            assert_ne!(mine.turn.active, theirs.turn.active);
            assert!(!matches!(theirs.status, Status::Deciding { .. }));
        }
    }
}

/// A seeded fixture whose seats both name `forgetful-fish` records a shared-deck game, whose
/// views show the shared piles.
#[test]
fn a_fixture_of_a_shared_deck_records_a_shared_game() {
    let def: Definition = {
        serde_json::from_value(serde_json::json!({
            "name": "t",
            "seed": 4,
            "decks": ["forgetful-fish", "forgetful-fish"],
            "agents": ["random", "random"],
            "until": "first priority decision for seat 0",
        }))
        .unwrap()
    };
    let shared = record_game(&TEST, &def, false);
    let views = views(&shared.unwrap());
    assert!(!views.is_empty());
    assert!(views.iter().all(|view| view.shared.is_some()));
}

/// Each Commander pod board records its game to the first seat's precombat main phase with
/// every seat in the view, each with a life total from 18 to 40 and the combat damage some
/// commander dealt it; in the six-seat pod the last seat has left the game, and the others
/// have not.
#[test]
fn the_commander_pods_record_every_seat() {
    for (seats, turn) in [(3, 7), (4, 9), (6, 13)] {
        let def: Definition = serde_json::from_value(serde_json::json!({
            "name": format!("commander-pod-{seats}"),
            "board": format!("commander-pod-{seats}"),
            "until": format!("first priority decision for seat 0 from turn {turn}"),
            "where": ["step precombatMain"],
        }))
        .unwrap();
        assert_eq!(def.seats().unwrap().len(), 1, "a pod is seen from one seat");
        let views = views(&record_game(&TEST, &def, false).unwrap());
        let view = views.last().expect("a recording ends on a view");
        let players: Vec<_> = view.players.sides().map(|(_, player)| player).collect();
        assert_eq!(players.len(), seats);
        for player in &players {
            assert!((18..=40).contains(&player.life), "life {}", player.life);
            assert!(!player.commander_damage.is_empty());
        }
        let left = players
            .iter()
            .filter(|player| player.left.is_some())
            .count();
        assert_eq!(left, usize::from(seats == 6), "who has left the game");
    }
}

/// Each team board is recorded from P0's seat and from P1's, with four players on the teams of
/// its options, and ends as its name says.
#[test]
fn the_team_boards_record_both_seats() {
    let pairs = [0, 0, 1, 1];
    for (board, teams, until) in [
        ("teams-main", pairs, "first priority decision"),
        ("teams-enemy-turn", pairs, "first priority decision"),
        ("teams-hands", pairs, "first priority decision"),
        ("teams-won", pairs, "game over"),
        ("teams-lost", pairs, "game over"),
        ("teams-uneven", [0, 1, 1, 1], "first priority decision"),
        ("teams-apart", [0, 1, 0, 1], "first priority decision"),
    ] {
        for seat in [0_u8, 1] {
            let turn = if board == "teams-enemy-turn" { 6 } else { 5 };
            let until = match until {
                "game over" => format!("{until} for seat {seat}"),
                _ => format!("{until} for seat {seat} from turn {turn}"),
            };
            let stack: &[&str] = match board {
                "teams-enemy-turn" => &["targeted spell on the stack"],
                _ => &[],
            };
            let def: Definition = serde_json::from_value(serde_json::json!({
                "name": board, "board": board, "until": until, "where": stack,
            }))
            .unwrap();
            let views = views(&record_game(&TEST, &def, false).unwrap());
            let view = views.last().expect("a recording ends on a view");
            let seen: Vec<_> = view.players.sides().map(|(_, p)| p.team).collect();
            // A view lists the viewer first, and numbers a team alike for every viewer.
            let mut seated = teams.map(Some);
            seated.rotate_left(usize::from(seat));
            assert_eq!(seen, seated, "{board} from seat {seat}");
            if board == "teams-hands" {
                // P1 is next after P0, and P0 is last from P1's seat.
                let mut hands: Vec<_> = view.players.sides().map(|(_, p)| p.hand_count).collect();
                hands.rotate_right(usize::from(seat));
                assert_eq!(hands[..2], [7, 7], "from seat {seat}");
            }
            if matches!(board, "teams-won" | "teams-lost") {
                let Status::Over { outcome } = &view.status else {
                    panic!("{board} ends with the game over");
                };
                let won = outcome.won(Side::YOU);
                assert_eq!(won, board == "teams-won", "{board} from seat {seat}");
            }
        }
    }
}

/// The players who pay for join forces and one who is never asked all read the same total, which
/// rises after each answer.
#[test]
fn every_seat_sees_the_total_of_join_forces_rise() {
    use vellum_session::script::{Act, Notice};

    // Seat 0 has no mana and only watches. Seat 1 is asked last, and that question of its own
    // stands in place of the public total.
    for (seat, asked_at) in [(0, None), (1, Some(9))] {
        let def: Definition = serde_json::from_value(serde_json::json!({
            "name": "join forces",
            "board": "join-forces-4",
            "until": format!("first priority decision for seat {seat} from turn 11"),
        }))
        .unwrap();
        let frames = views(&record_game(&TEST, &def, false).unwrap());
        let mut watched: Vec<_> = (frames.iter())
            .filter_map(|view| view.waiting_for.zip(view.joined_total))
            .map(|(_, total)| total)
            .collect();
        watched.dedup();
        let expected: Vec<_> = ([0, 5, 9].into_iter())
            .filter(|&total| Some(total) != asked_at)
            .collect();
        assert_eq!(watched, expected, "seat {seat}");
        let said: Vec<_> = (frames.iter())
            .filter_map(|view| view.script.as_ref())
            .flat_map(|script| script.beats.iter().flatten())
            .filter_map(|step| match &step.act {
                Act::Announce {
                    notice: Notice::JoinedTotal { total, .. },
                } => Some(*total),
                _ => None,
            })
            .collect();
        assert_eq!(said, [5, 9, 12], "seat {seat}");
    }
}

/// The copy attacking a player has its line as soon as it arrives. The other copy
/// still awaits a choice between a player and a planeswalker, so it has no line yet.
#[test]
fn both_seats_see_the_known_myriad_attack_while_the_other_is_aimed() {
    use vellum_session::protocol::Combat;
    use vellum_session::script::{Act, Arrow, Span, Subject};

    for seat in [0, 1] {
        let def: Definition = serde_json::from_value(serde_json::json!({
            "name": "myriad",
            "board": "commander-pod-myriad",
            "until": format!("first priority decision for seat {seat}"),
            "where": ["step postcombatMain"],
        }))
        .unwrap();
        let frames = views(&record_game(&TEST, &def, false).unwrap());
        let aiming = frames
            .iter()
            .find(|view| view.pending_attackers.is_some() && view.objects.iter().any(|o| o.token))
            .unwrap();
        let pending = aiming.pending_attackers.as_ref().unwrap();
        let copy = aiming
            .objects
            .iter()
            .find(|o| o.token && !pending.contains(&o.slot))
            .unwrap();
        let Some(Combat::Attacking {
            player: Some(player),
            ..
        }) = copy.combat
        else {
            panic!("the second copy attacks a player");
        };
        let script = aiming.script.as_ref().unwrap();
        let lines: Vec<_> = script
            .beats
            .iter()
            .flatten()
            .filter_map(|step| match step.act {
                Act::Point {
                    span: Span::Begin,
                    arrow: Arrow::Attack,
                    from,
                    to,
                    ..
                } => Some((from, to)),
                _ => None,
            })
            .collect();
        assert_eq!(
            lines,
            [(
                Subject::Object { slot: copy.slot },
                Subject::Player { player }
            )]
        );
    }
}

/// A seeded fixture whose game ends before its stop is recorded from a later seed. With seed
/// 1, the greedy Jeskai game no longer lasted to turn 16 after a change to how random picks
/// replay, which failed every `late-game` interface check at the tip until its seed was
/// changed by hand.
#[test]
fn a_seeded_game_that_ends_before_its_stop_is_recorded_from_a_later_seed() {
    let def: Definition = serde_json::from_value(serde_json::json!({
        "name": "t",
        "seed": 1,
        "decks": ["legacy-jeskai-control", "legacy-jeskai-control"],
        "agents": ["greedy", "greedy"],
        "until": "first priority decision for seat 0 from turn 16",
    }))
    .unwrap();
    let messages = record_game(&TEST, &def, false).unwrap();
    let Some(FixtureMessage::Event { payload, .. }) = messages.last() else {
        panic!("a recording ends on a view");
    };
    let update: GameUpdate = serde_json::from_value(payload.clone()).unwrap();
    assert!(
        update.view.turn.number >= 16,
        "stopped on turn {}",
        update.view.turn.number
    );
}

/// A stop that no seed's game reaches fails, naming the seeds it tried.
#[test]
fn a_stop_no_seed_reaches_names_the_seeds_tried() {
    let def: Definition = serde_json::from_value(serde_json::json!({
        "name": "t",
        "seed": 4,
        "decks": ["legacy-jeskai-control", "legacy-jeskai-control"],
        "agents": ["random", "random"],
        "until": "first priority decision for seat 0 from turn 10000",
    }))
    .unwrap();
    let error = record_game(&TEST, &def, false).unwrap_err();
    assert!(error.contains("at seeds 4 to 12"), "{error}");
}

/// From either side the copy sits above the hand spell, and only the exile cast
/// has Iraxxa's trigger above it. Both spells and both abilities belong to the caster.
#[test]
fn paradox_from_both_seats() {
    use vellum_card_names::names::{
        DOUBLE_VISION, IRAXXA_EMPRESS_OF_MARS, ORNITHOPTER, WRENNS_RESOLVE,
    };
    use vellum_session::protocol::{GameEvent, Side, StackItem, ZoneName};

    let def: Definition = serde_json::from_value(serde_json::json!({
        "name": "paradox",
        "board": "paradox",
        "until": "first priority decision for seat 1",
        "where": ["step postcombatMain"],
    }))
    .unwrap();
    for seat in def.seats().unwrap() {
        let caster = if seat == def.seat().unwrap() {
            Side::OPPONENT
        } else {
            Side::YOU
        };
        let game = views(&record_from(&TEST, &def, seat).unwrap());
        let mut pairs = Vec::new();
        let mut origins = Vec::new();
        let mut casts = 0;
        let mut tokens = 0;
        for view in &game {
            for event in &view.events {
                match event {
                    GameEvent::ZoneChange {
                        from,
                        to: ZoneName::Stack,
                        ..
                    } => origins.push(*from),
                    GameEvent::Cast { controller, .. } => {
                        assert_eq!(*controller, caster);
                        casts += 1;
                    }
                    GameEvent::TokensCreated {
                        controller, count, ..
                    } => {
                        assert_eq!(*controller, caster);
                        tokens += count;
                    }
                    _ => {}
                }
            }
            assert!(view.stack.len() <= 2);
            if let [bottom, top] = view.stack.as_slice() {
                let name = |item: &StackItem| {
                    let slot = match item {
                        StackItem::Spell { slot, .. } => slot,
                        StackItem::Ability {
                            source: Some(source),
                            controller,
                            triggered: true,
                            ..
                        } => {
                            assert_eq!(*controller, caster);
                            source
                        }
                        StackItem::Ability { .. } => panic!("unexpected ability {item:?}"),
                    };
                    let object = view.objects.iter().find(|o| o.slot == *slot).unwrap();
                    assert_eq!(object.controller, caster);
                    object.name.as_deref().unwrap()
                };
                pairs.push((name(bottom), name(top)));
            }
        }
        pairs.dedup();
        assert_eq!(
            pairs,
            [
                (WRENNS_RESOLVE, DOUBLE_VISION),
                (WRENNS_RESOLVE, WRENNS_RESOLVE),
                (ORNITHOPTER, IRAXXA_EMPRESS_OF_MARS),
            ]
        );
        // The copy enters the stack without moving from a zone or being cast.
        assert_eq!(
            origins,
            [ZoneName::Hand, ZoneName::Nowhere, ZoneName::Exile]
        );
        assert_eq!(casts, 2);
        assert_eq!(tokens, 1);
    }
}
