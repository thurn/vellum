use vellum_module::Mode;
use vellum_module::{AssignedDeck, DeckRole, Play, Seat, SeatChoice, SetupInput};
use vellum_module_commander_rules::MODES;
use vellum_module_testing::StoredCardFacts;

const ADELINE: &str = "commander-adeline";
const URZA: &str = "commander-urza";
const REKI: &str = "commander-reki";
const GRISELBRAND: &str = "commander-griselbrand";
const MODE: Mode = MODES[0];

fn picks(play: Play, seats: &[SeatChoice<'_>]) -> Vec<String> {
    let assignments = MODE.assign.unwrap()(
        SetupInput {
            seed: 7,
            play,
            options: &[],
            seats,
            decks: MODE.decks,
        },
        &StoredCardFacts,
    )
    .unwrap();
    assignments
        .into_iter()
        .zip(seats)
        .map(|(assignment, seat)| {
            assert_eq!(assignment.seat, seat.seat);
            let AssignedDeck::Offered(key) = assignment.deck else {
                panic!("Commander assigns offered decks");
            };
            key
        })
        .collect()
}

#[test]
fn commander_seats_two_through_six_at_forty_life() {
    let format = MODE.format;
    assert_eq!(format.starting_life(Seat::P0), 40);
    assert_eq!(
        format.decks(),
        &[DeckRole::Commander, DeckRole::Library, DeckRole::Companion]
    );
    let rotation = [URZA, ADELINE, REKI, GRISELBRAND, ADELINE, REKI];
    let seats: Vec<_> = Seat::ALL
        .into_iter()
        .map(|seat| SeatChoice {
            seat,
            human: seat == Seat::P0,
            deck: (seat == Seat::P0).then_some(URZA),
        })
        .collect();
    assert!(!format.seats().contains(1));
    for count in 2..=6 {
        assert!(format.seats().contains(count));
        assert_eq!(picks(Play::Solo, &seats[..count]), rotation[..count]);
    }
    assert!(!format.seats().contains(7));
}

#[test]
fn commander_room_rotates_after_the_host_and_keeps_other_humans_picks() {
    let seats: Vec<_> = Seat::ALL
        .into_iter()
        .zip([Some(URZA), None, Some(ADELINE), None, None, None])
        .map(|(seat, deck)| SeatChoice {
            seat,
            human: deck.is_some(),
            deck,
        })
        .collect();
    assert_eq!(
        picks(Play::Room, &seats),
        [URZA, REKI, ADELINE, GRISELBRAND, ADELINE, URZA]
    );
}

#[test]
fn commander_assignment_rejects_an_unknown_host_deck() {
    let seats = [SeatChoice {
        seat: Seat::P0,
        human: true,
        deck: Some("unknown"),
    }];
    let result = MODE.assign.unwrap()(
        SetupInput {
            seed: 7,
            play: Play::Room,
            options: &[],
            seats: &seats,
            decks: MODE.decks,
        },
        &StoredCardFacts,
    );
    assert_eq!(
        result,
        Err(vellum_module_commander_rules::words::unknown_deck("unknown").into())
    );
}
