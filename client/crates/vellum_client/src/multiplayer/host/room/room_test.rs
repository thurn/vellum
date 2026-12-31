//! The room while its game starts: seats hold still, and a failed start puts them back.

use super::*;
use crate::test_modes::installed_modes;
use vellum_protocol::{COMMANDER_FORMAT, RANDOM_DECK};

const DECK: &str = "dimir-hogaak";

#[test]
fn a_room_requires_its_mode_to_be_installed() {
    for (id, key) in [
        (DANDAN, "forgetful-fish"),
        (COMMANDER_FORMAT, "commander-urza"),
    ] {
        assert!(
            Room::open(
                ModeFactory::default(),
                Some(id),
                2,
                MatchOptions::default(),
                key,
                "Ada",
                "k".into()
            )
            .is_err()
        );
    }
}

#[test]
fn explicit_room_modes_require_their_own_decks() {
    for (id, deck) in [
        (CONSTRUCTED, DECK),
        (DANDAN, "forgetful-fish"),
        (COMMANDER_FORMAT, "commander-urza"),
    ] {
        let open = |key| {
            Room::open(
                installed_modes(),
                Some(id),
                2,
                MatchOptions::default(),
                key,
                "Ada",
                "k".into(),
            )
        };
        assert_eq!(open(deck).unwrap().format, id);
        let other = if id == CONSTRUCTED {
            "forgetful-fish"
        } else {
            DECK
        };
        assert!(open(other).is_err());
    }
}

/// A room of three with a ready guest (key 1) in seat 1, and seat 2 open.
fn room() -> Room {
    let mut room = Room::open(
        ModeFactory::default(),
        None,
        3,
        MatchOptions::default(),
        DECK,
        "Ada",
        "host.key".into(),
    )
    .unwrap();
    assert_eq!(
        room.admit(Key([1; 32]), "Bo", &BTreeMap::new(), None),
        Ok(1)
    );
    assert!(room.pick_deck(1, DECK));
    assert!(room.ready(1, true));
    room
}

#[test]
fn a_guest_cannot_leave_or_change_while_the_game_starts() {
    let mut room = room();
    assert!(room.start(7).is_some());
    assert_eq!(room.state(), RoomState::Gathering);
    assert!(!room.vacate(1));
    assert!(!room.pick_deck(1, DECK));
    assert!(!room.ready(1, false));
    assert!(!room.set_agent(2, false));
    assert_eq!(room.seat_of(Key([1; 32])), Some(1));
    // The seated key reconnects; any other is refused.
    assert_eq!(
        room.admit(Key([1; 32]), "Bo", &BTreeMap::new(), None),
        Ok(1)
    );
    assert_eq!(
        room.admit(Key([2; 32]), "Cy", &BTreeMap::new(), None),
        Err(Refusal::Started)
    );
    room.begun();
    room.session = Some(SessionId(1));
    assert_eq!(
        room.admit(Key([1; 32]), "Bo", &BTreeMap::new(), None),
        Ok(1)
    );
}

#[test]
fn a_failed_start_opens_the_seats_it_gave_to_the_ai() {
    let mut room = room();
    let before = room.clone();
    assert!(room.start(7).is_some());
    assert_eq!(room.seats[2].player, Player::Agent);
    room.unstart();
    assert_eq!(room, before);
    assert!(room.vacate(1));
}

#[test]
fn a_room_opened_with_a_random_deck_starts_with_a_deck_of_its_format() {
    let mut room = Room::open(
        ModeFactory::default(),
        None,
        2,
        MatchOptions::default(),
        RANDOM_DECK,
        "Ada",
        "host.key".into(),
    )
    .unwrap();
    assert_eq!(room.format, CONSTRUCTED);
    let (game, _) = room.start(7).expect("a room with only the AI starts");
    let constructed: Vec<Vec<(u8, String)>> = (DECKS.iter())
        .filter(|choice| !choice.shared && choice.format.is_none())
        .filter_map(|choice| vellum_cards::decks::named(choice.key))
        .map(|deck| {
            deck.list
                .iter()
                .map(|&(n, card)| (n, card.to_owned()))
                .collect()
        })
        .collect();
    for list in &game.decks {
        assert!(
            constructed.contains(list),
            "every seat plays a constructed deck"
        );
    }
    assert!(
        Room::open(
            installed_modes(),
            Some(COMMANDER_FORMAT),
            4,
            MatchOptions::default(),
            RANDOM_DECK,
            "Ada",
            "k".into()
        )
        .is_ok()
    );
}

const BEST_OF_THREE: MatchOptions = MatchOptions {
    match_length: MatchLength::BestOfThree,
    ante: true,
};

#[test]
fn best_of_three_room_deals_the_registered_main_decks_and_sideboards_for_ante() {
    let mut room = Room::open(
        ModeFactory::default(),
        None,
        2,
        BEST_OF_THREE,
        DECK,
        "Ada",
        "k".into(),
    )
    .unwrap();
    assert_eq!(
        room.admit(Key([1; 32]), "Bo", &BTreeMap::new(), None),
        Ok(1)
    );
    assert!(!room.add_seat(false));
    assert!(!room.add_seat(true));
    assert!(room.pick_deck(1, DECK));
    assert!(room.start(7).is_none());
    assert!(room.ready(1, true));

    let (opening, length) = room.start(7).unwrap();
    let registered = vellum_cards::decks::named(DECK).unwrap();
    let owned = |list: &[(u8, &str)]| {
        list.iter()
            .map(|&(count, name)| (count, name.to_owned()))
            .collect::<Vec<_>>()
    };
    assert_eq!(length, MatchLength::BestOfThree);
    assert!(opening.ante);
    assert_eq!(
        opening.decks,
        [owned(registered.list), owned(registered.list)]
    );
    assert!(!registered.sideboard.is_empty());
    assert_eq!(
        opening.sideboards,
        [owned(registered.sideboard), owned(registered.sideboard)]
    );
}

#[test]
fn best_of_three_room_refuses_an_incompatible_seat_count_or_format() {
    for (format, seats, deck) in [
        (None, 3, DECK),
        (Some(COMMANDER_FORMAT), 2, RANDOM_DECK),
        (None, 2, "forgetful-fish"),
    ] {
        assert!(
            Room::open(
                installed_modes(),
                format,
                seats,
                BEST_OF_THREE,
                deck,
                "Ada",
                "k".into()
            )
            .is_err()
        );
    }

    let data = tempfile::tempdir().unwrap();
    let mut room = room();
    room.options = BEST_OF_THREE;
    room.write(data.path()).unwrap();
    let mut restored = Room::read(data.path(), ModeFactory::default()).unwrap();
    assert_eq!(
        restored.admit(Key([1; 32]), "Bo", &BTreeMap::new(), None),
        Ok(1)
    );
    assert!(restored.ready(1, true));
    let before = restored.clone();
    assert!(restored.start(7).is_none());
    assert_eq!(restored, before);

    restored.seats.pop();
    restored.format = COMMANDER_FORMAT.into();
    let before = restored.clone();
    assert!(restored.start(7).is_none());
    assert_eq!(restored, before);
}

#[test]
fn best_of_three_room_options_default_to_one_game_for_older_saves() {
    let data = tempfile::tempdir().unwrap();
    let room = Room::open(
        ModeFactory::default(),
        None,
        2,
        MatchOptions::default(),
        DECK,
        "Ada",
        "k".into(),
    )
    .unwrap();
    room.write(data.path()).unwrap();
    let json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(Room::path(data.path())).unwrap()).unwrap();
    assert!(json.get("options").is_none());

    let mut restored = Room::read(data.path(), ModeFactory::default()).unwrap();
    assert_eq!(restored.view(0).options, MatchOptions::default());
    let (opening, length) = restored.start(7).unwrap();
    assert_eq!(length, MatchLength::One);
    assert!(!opening.ante);
}

fn open(format: Option<&str>, seats: u8, deck: &str) -> Result<Room, String> {
    Room::open(
        installed_modes(),
        format,
        seats,
        MatchOptions::default(),
        deck,
        "Ada",
        "host.key".into(),
    )
}

#[test]
fn shared_room_readies_without_a_guest_pick_and_deals_one_library() {
    let mut room = open(None, 2, "forgetful-fish").unwrap();
    let view = room.view(0);
    assert!(view.format.is_empty());
    assert_eq!(view.requested_mode_id(), Ok(DANDAN));
    assert!(!room.add_seat(false));
    let modules = BTreeMap::from([(DANDAN.to_owned(), "shared-v1".to_owned())]);
    assert_eq!(room.admit(Key([1; 32]), "Bo", &modules, None), Ok(1));
    assert!(!room.pick_deck(1, "forgetful-fish"));
    assert!(room.ready(1, true));
    let (game, _) = room.start(3).unwrap();
    assert_eq!(game.format, vellum_session::Format::shared_deck());
    assert_eq!(
        game.decks,
        [
            vellum_cards::decks::owned(vellum_cards::decks::FORGETFUL_FISH),
            Vec::new()
        ]
    );
}

#[test]
fn commander_room_rotates_only_the_ai_seats_after_the_host() {
    let commander = |count| open(Some(COMMANDER_FORMAT), count, "commander-urza");
    assert!(commander(1).is_err());
    assert!(commander(7).is_err());
    let mut room = commander(2).unwrap();
    for _ in 2..6 {
        assert!(room.add_seat(false));
    }
    assert!(!room.add_seat(false));
    assert!(room.set_agent(1, true));
    let modules = BTreeMap::from([(COMMANDER_FORMAT.to_owned(), "pod-v1".to_owned())]);
    assert_eq!(room.admit(Key([1; 32]), "Bo", &modules, None), Ok(2));
    assert!(!room.pick_deck(1, "commander-adeline"));
    assert!(!room.pick_deck(2, DECK));
    assert!(!room.ready(2, true));
    assert!(room.pick_deck(2, "commander-adeline"));
    assert!(room.ready(2, true));
    let before = room.clone();
    let (game, _) = room.start(2).unwrap();
    assert_eq!(game.humans, [Seat::P0, Seat::P2]);
    assert_eq!(
        game.agents,
        StartGame::others(6, &game.humans, vellum_search::CHAMPION)
    );
    for (at, key) in [
        "commander-urza",
        "commander-reki",
        "commander-adeline",
        "commander-griselbrand",
        "commander-adeline",
        "commander-urza",
    ]
    .iter()
    .enumerate()
    {
        let deck = vellum_cards::decks::named(key).unwrap();
        assert_eq!(game.decks[at], vellum_cards::decks::owned(deck.list));
        assert_eq!(game.sideboards[at], [(1, deck.commanders[0].to_owned())]);
    }
    room.unstart();
    assert_eq!(room, before);
}

#[test]
fn room_restores_installed_choices_by_id_and_checks_assignments_before_starting() {
    use crate::session::Selection;
    use vellum_module::{
        AssignedDeck, Assignment, Deck, DeckList, DeckRole, Format, Mode, Modes, Play,
    };

    const MODE: Mode = Mode {
        assign: Some(|input, _| {
            assert_eq!(input.play, Play::Room);
            assert!(!input.seats[1].human);
            assert_eq!(input.seats[1].deck, None);
            let key = input.seats[0].deck.unwrap();
            Ok(input
                .seats
                .iter()
                .map(|choice| Assignment {
                    seat: choice.seat,
                    deck: AssignedDeck::Offered(key.to_owned()),
                })
                .collect())
        }),
        ..Mode::new(
            "local",
            vellum_module::Msg::screen_multiplayer,
            Format::CONSTRUCTED,
            &[
                Deck {
                    key: "invalid",
                    title: "Invalid",
                    lists: &[],
                },
                Deck {
                    key: "valid",
                    title: "Valid",
                    lists: &[DeckList {
                        role: DeckRole::Library,
                        cards: vellum_cards::decks::DIMIR_HOGAAK,
                    }],
                },
            ],
        )
    };
    let modes = ModeFactory::new(
        |id| Selection::find(id, &Modes::new(&[MODE]).unwrap(), &[]),
        &[("local", "current")],
    );
    let data = tempfile::tempdir().unwrap();
    let room = Room::open(
        modes,
        Some("local"),
        2,
        MatchOptions::default(),
        "invalid",
        "Ada",
        "host.key".into(),
    )
    .unwrap();
    room.write(data.path()).unwrap();
    assert!(Room::read(data.path(), ModeFactory::default()).is_none());
    let mut restored = Room::read(data.path(), modes).unwrap();
    assert_eq!(restored.format, "local");
    assert_eq!(restored.seats[0].deck.as_deref(), Some("invalid"));
    let before = restored.clone();
    assert!(restored.start(1).is_none());
    assert_eq!(restored, before);
    assert!(restored.pick_deck(0, "valid"));
    assert!(restored.start(1).is_some());
}

#[test]
fn active_module_version_gates_admission_and_reconnection() {
    use crate::session::Selection;
    use vellum_module::{Deck, Format, Mode, Modes};

    const MODE: Mode = Mode::new(
        "local",
        vellum_module::Msg::screen_multiplayer,
        Format::CONSTRUCTED,
        &[Deck {
            key: "test",
            title: "Test",
            lists: &[],
        }],
    );
    let select = |id: &str| Selection::find(id, &Modes::new(&[MODE]).unwrap(), &[]);
    let open = |modes| {
        Room::open(
            modes,
            Some("local"),
            2,
            MatchOptions::default(),
            "test",
            "Ada",
            "host.key".into(),
        )
        .unwrap()
    };
    let key = Key([1; 32]);
    let refused = Err(Refusal::Mismatch {
        version: Some("release".into()),
    });
    let mut room = open(ModeFactory::new(select, &[("local", "current")]));
    let mut offers = BTreeMap::from([("unused".into(), "old".into())]);
    assert_eq!(room.admit(key, "Bo", &offers, Some("release")), refused);
    assert_eq!(room.seat_of(key), None);

    offers.insert("local".into(), "current".into());
    assert_eq!(room.admit(key, "Bo", &offers, Some("release")), Ok(1));
    room.session = Some(SessionId(1));
    room.seats[1].connected = false;
    offers.insert("local".into(), "old".into());
    assert_eq!(room.admit(key, "Bo", &offers, Some("release")), refused);
    assert!(!room.seats[1].connected);

    offers.insert("unused".into(), "new".into());
    offers.insert("local".into(), "current".into());
    assert_eq!(room.admit(key, "Bo", &offers, Some("release")), Ok(1));

    let mut disabled = open(ModeFactory::new(select, &[]));
    assert_eq!(disabled.admit(key, "Bo", &offers, Some("release")), refused);
    assert_eq!(disabled.seat_of(key), None);
}

fn lists(attractions: &[&str], sheets: std::ops::RangeInclusive<u8>) -> SupplementLists {
    SupplementLists {
        attractions: (attractions.iter())
            .map(|&print| (1, print.to_owned()))
            .collect(),
        sticker_sheets: sheets.map(|n| (1, format!("sunf:{n}"))).collect(),
    }
}

#[test]
fn a_guests_sheets_reach_its_seat_and_the_others_see_only_how_many() {
    let mut room = room();
    let ten = lists(&[], 1..=10);
    assert!(room.pick_supplement(1, Some(&ten)));
    // As with a new deck, the guest says again that it is ready.
    assert!(room.start(7).is_none());
    // A list that is not legal changes nothing, whoever sends it.
    for refused in [
        lists(&[], 1..=9),
        lists(&["Balloon Stand"], 1..=10),
        lists(&["unf:200a", "unf:200b"], 1..=10),
    ] {
        assert!(!room.pick_supplement(1, Some(&refused)), "{refused:?}");
        assert!(!room.pick_supplement(0, Some(&refused)), "{refused:?}");
    }
    let (host, guest) = (room.view(0), room.view(1));
    assert_eq!(guest.supplement.as_ref(), Some(&ten));
    assert_eq!(host.supplement, None);
    assert_eq!(host.seats, guest.seats);
    assert_eq!(
        (host.seats[1].attractions, host.seats[1].sticker_sheets),
        (0, 10)
    );
    assert!(!serde_json::to_string(&host).unwrap().contains("sunf"));

    let data = tempfile::tempdir().unwrap();
    room.write(data.path()).unwrap();
    let read = Room::read(data.path(), ModeFactory::default()).unwrap();
    assert_eq!(read.view(1).supplement.as_ref(), Some(&ten));

    assert!(room.ready(1, true));
    let (opening, _) = room.start(7).unwrap();
    assert!(opening.supplements[0].is_empty());
    assert_eq!(opening.supplements[1].lists, ten);
    assert!(!room.pick_supplement(1, None), "the game is starting");
}

#[test]
fn another_deck_drops_the_supplement_of_the_one_before() {
    let mut room = room();
    assert!(room.pick_supplement(0, Some(&lists(&[], 1..=10))));
    assert!(room.pick_deck(0, "legacy-lands"));
    assert_eq!(room.view(0).supplement, None);
    // Nobody owns the cards of a shared deck.
    let mut shared = Room::open(
        installed_modes(),
        Some(DANDAN),
        2,
        MatchOptions::default(),
        "forgetful-fish",
        "Ada",
        "k".into(),
    )
    .unwrap();
    assert!(!shared.pick_supplement(0, Some(&lists(&[], 1..=10))));
}

#[test]
fn a_deck_that_lists_attractions_is_counted_until_its_player_submits_others() {
    use crate::session::Selection;
    use vellum_module::{Deck, DeckList, DeckRole, Format, Mode, Modes};

    const LISTED: Mode = Mode::new(
        "listed",
        vellum_module::Msg::screen_multiplayer,
        Format::CONSTRUCTED,
        &[Deck {
            key: "rides",
            title: "Rides",
            lists: &[
                DeckList {
                    role: DeckRole::Library,
                    cards: &[(60, "Island")],
                },
                DeckList {
                    role: DeckRole::Attractions,
                    cards: &[(1, "unf:200a"), (1, "unf:201a")],
                },
            ],
        }],
    );
    let modes = ModeFactory::new(
        |id| Selection::find(id, &Modes::new(&[LISTED]).unwrap(), &[]),
        &[("listed", "v1")],
    );
    let mut room = Room::open(
        modes,
        Some("listed"),
        2,
        MatchOptions::default(),
        "rides",
        "Ada",
        "k".into(),
    )
    .unwrap();
    let seen = room.view(1);
    assert_eq!(seen.seats[0].attractions, 2);
    assert_eq!(seen.supplement, None);
    // Bringing nothing is a choice of its own.
    assert!(room.pick_supplement(0, Some(&SupplementLists::default())));
    assert_eq!(room.view(1).seats[0].attractions, 0);
}
