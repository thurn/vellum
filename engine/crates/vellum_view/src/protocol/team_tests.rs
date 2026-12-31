//! What each seat of a team game is told: teammates, enemies, a shared turn and a team's win.

use vellum_engine::card::{CardDef, Face, Types};
use vellum_engine::decision::Outcome;
use vellum_engine::engine::concede;
use vellum_engine::{
    CardTable, Decklist, Format, GameTable, Large, Observation, Profile, Scratch, Seat, State,
};
use vellum_module_testing::teams::{
    ALTERNATING_TEAMS, ARCHENEMY, EMPEROR, TEAM_VS_TEAM, TWO_HEADED_GIANT,
};

use super::{LossReason, Moment, OutcomeView, PlayerView, Side, StopsSetting, player_view};
use crate::script::{Act, Heard, Screen, Subject};

static BEAR: CardDef = vellum_card::card(
    "Test Bear",
    &[Face {
        types: Types::CREATURE,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static CARDS: CardTable = CardTable::new(&[&BEAR]);
const DECK: &Decklist = &[(40, "Test Bear")];

fn deal(format: Format, seats: usize) -> (GameTable, State<Large>) {
    let table = GameTable::for_seats(format, &CARDS, &vec![DECK; seats], &[]).unwrap();
    let state = State::<Large>::deal(&table, 5, Profile::EXACT).unwrap();
    (table, state)
}

fn view(table: &GameTable, state: &State<Large>, viewer: Seat) -> PlayerView {
    let moment = state
        .outcome()
        .map_or(Moment::Playing, |outcome| Moment::Over {
            outcome,
            cause: None,
            hurt_by: None,
        });
    player_view(
        table,
        Observation::new(state, viewer),
        moment,
        StopsSetting::default(),
        &[],
    )
}

fn sides<'a, T: 'a>(of: impl Iterator<Item = (Side, &'a T)>) -> Vec<u8> {
    of.map(|(side, _)| u8::try_from(side.index()).unwrap())
        .collect()
}

/// The teammates and enemies of the viewer, as sides.
fn table_of(view: &PlayerView) -> (Vec<u8>, Vec<u8>) {
    (
        sides(view.players.teammates(Side::YOU)),
        sides(view.players.opponents()),
    )
}

fn active(view: &PlayerView) -> Vec<u8> {
    (0..u8::try_from(view.players.seats.len()).unwrap())
        .filter(|&side| view.is_active(Side::new(side)))
        .collect()
}

fn winners(view: &PlayerView) -> Vec<u8> {
    let super::Status::Over { outcome } = &view.status else {
        panic!("the game goes on");
    };
    (0..u8::try_from(view.players.seats.len()).unwrap())
        .filter(|&side| outcome.won(Side::new(side)))
        .collect()
}

#[test]
fn every_seat_of_a_game_of_shared_turns_is_told_its_team_turn_and_win() {
    let (table, mut state) = deal(TWO_HEADED_GIANT, 4);
    // Per seat: teammates, enemies, whose turn it is while P0 and P1 take theirs, and who
    // wins when their team does.
    let expected = [
        (Seat::P0, vec![1], vec![2, 3], vec![0, 1]),
        (Seat::P1, vec![3], vec![1, 2], vec![0, 3]),
        (Seat::P2, vec![1], vec![2, 3], vec![2, 3]),
        (Seat::P3, vec![3], vec![1, 2], vec![1, 2]),
    ];
    for (seat, teammates, enemies, team_of_p0) in &expected {
        let view = view(&table, &state, *seat);
        assert_eq!(table_of(&view), (teammates.clone(), enemies.clone()));
        assert!(view.turn.shared);
        assert_eq!(&active(&view), team_of_p0, "{seat:?}");
    }

    concede(&mut state, &table, &mut Scratch::recording(), Seat::P2);
    for (seat, _, _, team_of_p0) in &expected {
        let view = view(&table, &state, *seat);
        assert_eq!(&winners(&view), team_of_p0, "{seat:?}");
        let sent = serde_json::to_string(&view).unwrap();
        assert_eq!(serde_json::from_str::<PlayerView>(&sent).unwrap(), view);
    }
}

#[test]
fn teams_are_numbered_the_same_to_every_viewer() {
    let (table, state) = deal(TWO_HEADED_GIANT, 4);
    for viewer in [Seat::P0, Seat::P1, Seat::P2, Seat::P3] {
        let view = view(&table, &state, viewer);
        // Sides run in turn order from the viewer; the seats of the game are P0 to P3.
        let by_seat: Vec<_> = (0..4)
            .map(|seat| view.players.seats[(seat + 4 - viewer.index()) % 4].team)
            .collect();
        assert_eq!(by_seat, [Some(0), Some(0), Some(1), Some(1)], "{viewer:?}");
    }
}

#[test]
fn a_seat_of_each_team_with_separate_turns_is_told_its_team_and_win() {
    // TEAM_VS_TEAM: P0 and P1 against P2, P3 and P4.
    let (table, mut state) = deal(TEAM_VS_TEAM, 5);
    let p0 = view(&table, &state, Seat::P0);
    assert_eq!(table_of(&p0), (vec![1], vec![2, 3, 4]));
    let p2 = view(&table, &state, Seat::P2);
    assert_eq!(table_of(&p2), (vec![1, 2], vec![3, 4]));
    assert!(!p2.turn.shared);
    assert_eq!(active(&p2), [3], "P0 takes the first turn alone");
    assert!(!p0.turn.shared);
    assert_eq!(active(&p0), [0]);
    let mut scratch = Scratch::recording();
    for loser in [Seat::P0, Seat::P1] {
        concede(&mut state, &table, &mut scratch, loser);
    }
    assert_eq!(winners(&view(&table, &state, Seat::P0)), [2, 3, 4]);
    assert_eq!(winners(&view(&table, &state, Seat::P2)), [0, 1, 2]);

    // ALTERNATING_TEAMS: P0 and P2 against P1 and P3.
    let (table, mut state) = deal(ALTERNATING_TEAMS, 4);
    for viewer in [Seat::P0, Seat::P1] {
        let view = view(&table, &state, viewer);
        assert_eq!(table_of(&view), (vec![2], vec![1, 3]));
        assert!(!view.turn.shared);
    }
    for loser in [Seat::P0, Seat::P2] {
        concede(&mut state, &table, &mut scratch, loser);
    }
    assert_eq!(winners(&view(&table, &state, Seat::P0)), [1, 3]);
    assert_eq!(winners(&view(&table, &state, Seat::P1)), [0, 2]);
}

#[test]
fn a_player_alone_against_a_team_has_a_team_and_no_teammates() {
    let (table, state) = deal(ARCHENEMY, 4);
    let alone = view(&table, &state, Seat::P0);
    assert_eq!(table_of(&alone), (vec![], vec![1, 2, 3]));
    assert_eq!(alone.players.you().team, Some(0));
}

#[test]
fn the_result_falls_on_the_leader_who_ran_out_of_life() {
    // EMPEROR: P0, P1 and P2 against P3, P4 and P5, whose leader is P4. The team loses with
    // its leader, so P3 comes first in turn order but the loss happened to P4.
    let (table, mut state) = deal(EMPEROR, 6);
    let before = view(&table, &state, Seat::P0);
    state.board().set_life(Seat::P4, 0);
    state.end_game(Outcome::Win(Seat::P0));
    let after = view(&table, &state, Seat::P0);
    let super::Status::Over { outcome } = &after.status else {
        panic!("the game is over");
    };
    assert_eq!(
        outcome,
        &OutcomeView::Win {
            winner: Side::YOU,
            reason: LossReason::Life,
            by: None,
            with: vec![Side::new(1), Side::new(2)],
        }
    );
    assert_eq!(
        super::outcome::last_loser(Observation::new(&state, Seat::P0), Seat::P0),
        Seat::P4
    );
    let mut screen = Screen::default();
    screen.script(&before, &Heard::default());
    let script = screen.script(&after, &Heard::default());
    assert!(script.beats.iter().flatten().any(|step| matches!(
        step.act,
        Act::Dwell { subject: Subject::Player { player }, .. } if player == Side::new(4)
    )));
}

#[test]
fn a_game_without_teams_sends_nothing_of_teams() {
    let (table, mut state) = deal(Format::constructed(), 2);
    concede(&mut state, &table, &mut Scratch::recording(), Seat::P1);
    let sent = serde_json::to_string(&view(&table, &state, Seat::P0)).unwrap();
    for field in ["\"team\"", "\"shared\":true", "\"with\""] {
        assert!(!sent.contains(field), "{field} in {sent}");
    }
}
