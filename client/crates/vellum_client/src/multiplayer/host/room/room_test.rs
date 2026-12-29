//! The room while its game starts: seats hold still, and a failed start puts them back.

use super::*;

const DECK: &str = "dimir-hogaak";

/// A room of three with a ready guest (key 1) in seat 1, and seat 2 open.
fn room() -> Room {
    let mut room = Room::open(
        None,
        3,
        MatchOptions::default(),
        DECK,
        "Ada",
        "host.key".into(),
    )
    .unwrap();
    assert_eq!(room.admit(Key([1; 32]), "Bo"), Ok(1));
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
    assert_eq!(room.admit(Key([1; 32]), "Bo"), Ok(1));
    assert_eq!(room.admit(Key([2; 32]), "Cy"), Err(Refusal::Started));
    room.begun();
    room.session = Some(SessionId(1));
    assert_eq!(room.admit(Key([1; 32]), "Bo"), Ok(1));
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
    let mut room = Room::open(None, 2, BEST_OF_THREE, DECK, "Ada", "k".into()).unwrap();
    assert_eq!(room.admit(Key([1; 32]), "Bo"), Ok(1));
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
        assert!(Room::open(format, seats, BEST_OF_THREE, deck, "Ada", "k".into()).is_err());
    }

    let data = tempfile::tempdir().unwrap();
    let mut room = room();
    room.options = BEST_OF_THREE;
    room.write(data.path()).unwrap();
    let mut restored = Room::read(data.path()).unwrap();
    assert_eq!(restored.admit(Key([1; 32]), "Bo"), Ok(1));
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
    let room = Room::open(None, 2, MatchOptions::default(), DECK, "Ada", "k".into()).unwrap();
    room.write(data.path()).unwrap();
    let json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(Room::path(data.path())).unwrap()).unwrap();
    assert!(json.get("options").is_none());

    let mut restored = Room::read(data.path()).unwrap();
    assert_eq!(restored.view(0).options, MatchOptions::default());
    let (opening, length) = restored.start(7).unwrap();
    assert_eq!(length, MatchLength::One);
    assert!(!opening.ante);
}
