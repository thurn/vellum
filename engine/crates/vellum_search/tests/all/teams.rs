//! Scoring a position in a game with teams: teammates have one value, their team's.

use vellum_cards::{CARDS, names};
use vellum_engine::{
    Decklist, Format, GameTable, Large, LargeSlot, Outcome, Profile, Seat, SlotId, State, Zone,
    ZoneKey, rederive,
};
use vellum_module_testing::teams::{ARCHENEMY, EMPEROR};
use vellum_search::{CardValues, Values, evaluate, outcome_values};

const DECK: &Decklist = &[(20, names::SWAMP), (20, names::HILL_GIANT)];

fn deal(format: Format, seats: usize) -> (GameTable, State<Large>, CardValues) {
    let decks = vec![DECK; seats];
    let sideboards: Vec<&Decklist> = vec![&[]; seats];
    let t = GameTable::for_seats(format, &CARDS, &decks, &sideboards).unwrap();
    let s = State::<Large>::deal(&t, 5, Profile::EXACT).unwrap();
    let values = CardValues::new(&t);
    (t, s, values)
}

/// Puts a creature of `owner`'s from their library onto the battlefield.
fn creature(t: &GameTable, s: &mut State<Large>, owner: Seat) {
    let slot = (s.library(owner).iter().copied())
        .chain({
            let hand = s.zone(ZoneKey::Of(owner, Zone::Hand));
            <LargeSlot as SlotId>::all().filter(move |&slot| hand.contains(slot))
        })
        .find(|&slot| s.definition_name(t, slot) == names::HILL_GIANT)
        .expect("a Hill Giant");
    s.board().place(slot, Zone::Battlefield).unwrap();
    rederive(s, t).unwrap();
}

/// The sum of one value for each team, taking its first seat.
fn one_per_team(s: &State<Large>, values: &Values) -> f64 {
    s.seated()
        .in_seat_order()
        .filter(|&p| s.team(p).in_seat_order().next() == Some(p))
        .map(|p| values[p.index()])
        .sum()
}

#[test]
fn teammates_have_one_value_and_the_teams_values_sum_to_one() {
    for (format, seats) in [(ARCHENEMY, 4), (EMPEROR, 6)] {
        let (t, mut s, values) = deal(format, seats);
        creature(&t, &mut s, Seat::P2);
        let scores = evaluate(&s, t.format(), &values);
        for p in s.seated().in_seat_order() {
            for q in s.team(p).in_seat_order() {
                assert_eq!(scores[p.index()], scores[q.index()]);
            }
        }
        assert!((one_per_team(&s, &scores) - 1.0).abs() < 1e-12);
    }
}

#[test]
fn a_win_is_each_members_and_a_draw_is_shared_by_team() {
    let (_, mut s, _) = deal(ARCHENEMY, 4);
    let win = outcome_values(Outcome::Win(Seat::P1), &s);
    assert_eq!(win[..4], [0.0, 1.0, 1.0, 1.0]);
    let draw = outcome_values(Outcome::Draw, &s);
    assert_eq!(draw[..4], [0.5; 4]);
    // A teammate who has left wins, or draws, with their team.
    s.mark_left(Seat::P2);
    assert_eq!(outcome_values(Outcome::Win(Seat::P1), &s), win);
    assert_eq!(outcome_values(Outcome::Draw, &s), draw);
}

#[test]
fn the_archenemy_gains_as_any_enemy_leaves() {
    let (t, s, values) = deal(ARCHENEMY, 4);
    let before = evaluate(&s, t.format(), &values)[0];
    for enemy in [Seat::P1, Seat::P2, Seat::P3] {
        let mut without = s.clone();
        without.mark_left(enemy);
        assert!(evaluate(&without, t.format(), &values)[0] > before);
    }
}

#[test]
fn an_emperors_life_is_worth_more_than_a_stronger_generals() {
    let (t, mut s, values) = deal(EMPEROR, 6);
    // P0 is a general well ahead of P1, their emperor.
    creature(&t, &mut s, Seat::P0);
    creature(&t, &mut s, Seat::P0);
    let team = |s: &State<Large>| evaluate(s, t.format(), &values)[Seat::P1.index()];
    let before = team(&s);
    let [general, emperor] = [Seat::P0, Seat::P1].map(|p| {
        let mut hurt = s.clone();
        hurt.board().set_life(p, 15_i32.into());
        before - team(&hurt)
    });
    assert!(emperor > general, "{emperor} against {general}");
}
