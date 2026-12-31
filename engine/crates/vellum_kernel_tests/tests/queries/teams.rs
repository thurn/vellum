//! Who is on whose team ([`State::team`] and what is asked of it), in games of two to six seats
//! without teams and in each team format of the Comprehensive Rules.

use vellum_card::Players;
use vellum_kernel::decision::Outcome;
use vellum_kernel::filter::is_for_without_teams;
use vellum_kernel::format::{StartingPlayer, TeamHands, TeamRules, Teams};
use vellum_kernel::{Bitboard, Large, Layout, Misfit, PlayerSet, Small};
use vellum_module_testing::teams::{ALL, ALTERNATING_TEAMS, ARCHENEMY, EMPEROR, TWO_HEADED_GIANT};

use super::*;

/// A game of `format` dealt to `seats` seats.
fn deal<L: Layout>(format: Format, seats: usize) -> (GameTable, State<L>) {
    let deck: &[(u8, &str)] = &[(60, "Test Bear")];
    let t = GameTable::for_seats(format, &CARDS, &vec![deck; seats], &[]).unwrap();
    let s = State::deal(&t, 7, Profile::EXACT).unwrap();
    (t, s)
}

/// The team rules of `format`, those of a team of one for each seat if it has none.
fn rules_of(format: Format) -> TeamRules {
    match format.teams() {
        Teams::Of(rules) => rules,
        Teams::None => TeamRules {
            of_seat: [0, 1, 2, 3, 4, 5],
            shared_turns: false,
            shared_totals: false,
            leaders: [false; Seat::MAX],
            hands: TeamHands::Hidden,
            first_team_skips_draw: false,
            deploy_creatures: false,
        },
    }
}

/// Holds every answer of `s` to the format's rules, read again here one player at a time, where
/// the players of `gone` have left.
fn assert_teams<L: Layout>(format: Format, s: &State<L>, seats: usize, gone: &[Seat], what: &str) {
    let rules = rules_of(format);
    let dealt = &Seat::ALL[..seats];
    let here: Vec<Seat> = (dealt.iter().copied())
        .filter(|seat| !gone.contains(seat))
        .collect();
    let same = |a: Seat, b: Seat| rules.of_seat[a.index()] == rules.of_seat[b.index()];
    let set = |of: &[Seat], keep: &dyn Fn(Seat) -> bool| {
        PlayerSet::of(of.iter().copied().filter(|&seat| keep(seat)))
    };
    assert_eq!(s.players(), set(&here, &|_| true), "{what}");
    assert_eq!(s.shares_turns(), rules.shared_turns, "{what}");
    assert_eq!(s.shares_totals(), rules.shared_totals, "{what}");
    assert_eq!(s.opens_hands(), rules.hands != TeamHands::Hidden, "{what}");
    for &player in dealt {
        let what = format!("{what}, {player:?}");
        let mates = set(&here, &|other| same(player, other) && other != player);
        assert_eq!(s.team(player), set(dealt, &|o| same(player, o)), "{what}");
        assert_eq!(s.teammates_of(player), mates, "{what}");
        assert_eq!(
            s.opponents_of(player),
            set(&here, &|other| !same(player, other)),
            "{what}"
        );
        let first = here.iter().copied().find(|&other| same(player, other));
        assert_eq!(s.primary(player), first.unwrap_or(player), "{what}");
        let together = rules.shared_totals || rules.leaders[player.index()];
        let mut losers = PlayerSet::only(player);
        if together {
            losers = losers.union(mates);
        }
        assert_eq!(s.lose_together(player), losers, "{what}");
        for &other in dealt {
            assert_eq!(s.are_opponents(player, other), !same(player, other));
            assert_eq!(
                s.is_for(&Players::EachOpponent, other, player),
                !same(player, other)
            );
            for players in [Players::You, Players::EachPlayer] {
                assert_eq!(
                    s.is_for(&players, other, player),
                    is_for_without_teams(&players, other, player)
                );
            }
        }
        let seen = match rules.hands {
            TeamHands::Hidden => PlayerSet::NOBODY,
            TeamHands::All => mates,
            TeamHands::Neighbors => {
                // Walk both ways round the table to the first player still in the game.
                let next = |step: usize| {
                    (1..seats)
                        .map(|n| dealt[(player.index() + n * step) % seats])
                        .find(|seat| here.contains(seat))
                };
                let beside = [next(1), next(seats - 1)];
                set(&here, &|other| {
                    beside.contains(&Some(other)) && same(player, other) && other != player
                })
            }
        };
        assert_eq!(s.sees_hand_of(player), seen, "{what}");
    }
}

/// Checks `format` with `seats` seats as dealt, after each departure and two of them, and in a
/// subgame and a restarted game begun after one.
fn check(name: &str, format: Format, seats: usize) {
    let what = format!("{name} with {seats} seats");
    let (t, s) = deal::<Large>(format, seats);
    assert_teams(format, &s, seats, &[], &what);
    if seats == 2 {
        return;
    }
    for &gone in &Seat::ALL[..seats] {
        let what = format!("{what} without {gone:?}");
        let mut s = s.clone();
        s.mark_left(gone);
        assert_teams(format, &s, seats, &[gone], &what);
        let subgame = s.deal_subgame(format).unwrap();
        assert_teams(
            format,
            &subgame,
            seats,
            &[gone],
            &format!("{what}, subgame"),
        );
        let next = s.next_player(gone);
        let mut restarted = s.clone();
        restarted.restart(&t, next, Bitboard::EMPTY).unwrap();
        assert_teams(
            format,
            &restarted,
            seats,
            &[gone],
            &format!("{what}, restarted"),
        );
        s.mark_left(next);
        assert_teams(format, &s, seats, &[gone, next], &what);
    }
}

#[test]
fn without_teams_each_player_is_a_team_of_one() {
    let (_, small) = deal::<Small>(Format::CONSTRUCTED, 2);
    assert_teams(Format::CONSTRUCTED, &small, 2, &[], "Small");
    for seats in 2..=Seat::MAX {
        check("no teams", Format::CONSTRUCTED, seats);
    }
}

#[test]
fn every_team_format_says_who_is_on_whose_team() {
    for (name, format) in ALL {
        let seats = format.seats();
        for seats in seats.min..=seats.max {
            check(name, format, seats.into());
        }
    }
}

/// Written out, so that the test does not only compare one reading of the format with another.
#[test]
fn the_team_formats_answer_as_their_rules_say() {
    let [p0, p1, p2, p3, p4, p5] = Seat::ALL;
    let of = |players: &[Seat]| PlayerSet::of(players.iter().copied());

    let (_, mut s) = deal::<Large>(TWO_HEADED_GIANT, 4);
    assert_eq!(s.opponents_of(p0), of(&[p2, p3]));
    assert_eq!(s.lose_together(p3), of(&[p2, p3]));
    assert_eq!((s.primary(p1), s.primary(p3)), (p0, p2));
    assert_eq!(s.sees_hand_of(p1), of(&[p0]));
    s.mark_left(p0);
    assert_eq!(s.primary(p1), p1);

    // The general who leaves goes alone, and an emperor takes the generals along (CR 104.3i).
    let (_, s) = deal::<Large>(EMPEROR, 6);
    assert_eq!(s.lose_together(p3), of(&[p3]));
    assert_eq!(s.lose_together(p4), of(&[p3, p4, p5]));

    // Teammates who sit apart see no hand until the player between them has left.
    let (_, mut s) = deal::<Large>(ALTERNATING_TEAMS, 4);
    assert_eq!(s.opponents_of(p0), of(&[p1, p3]));
    assert_eq!(s.sees_hand_of(p0), PlayerSet::NOBODY);
    s.mark_left(p1);
    assert_eq!(s.sees_hand_of(p0), of(&[p2]));
    assert_eq!(s.sees_hand_of(p2), of(&[p0]));
}

/// The seat of the outcome stands for its team, with those who had lost (CR 104.2c).
#[test]
fn a_team_wins_with_those_who_had_lost() {
    let [_, _, p2, p3, ..] = Seat::ALL;
    let (_, mut s) = deal::<Large>(TWO_HEADED_GIANT, 4);
    assert!(s.winners().is_empty());
    s.mark_left(p2);
    s.end_game(Outcome::Win(p3));
    assert_eq!(s.winners(), PlayerSet::of([p2, p3]));
    s.end_game(Outcome::Draw);
    assert!(s.winners().is_empty());

    let (_, mut s) = deal::<Large>(Format::CONSTRUCTED, 4);
    s.end_game(Outcome::Win(p3));
    assert_eq!(s.winners(), PlayerSet::only(p3));
}

#[test]
fn each_seat_begins_at_its_own_life_total() {
    for seats in 3..=Seat::MAX {
        let (t, mut s) = deal::<Large>(ARCHENEMY, seats);
        let assert_lives = |s: &State<Large>| {
            for (i, seat) in s.seated().in_seat_order().enumerate() {
                assert_eq!(s.player(seat).life(), if i == 0 { 40 } else { 20 });
            }
        };
        assert_lives(&s);
        assert_lives(&s.deal_subgame(ARCHENEMY).unwrap());
        s.restart(&t, Seat::P0, Bitboard::EMPTY).unwrap();
        assert_lives(&s);
    }
}

/// A game between teams is dealt in Large, whose seating records them, even with two seats, and
/// keeps them as it is copied.
#[test]
fn teams_need_large() {
    let duel = Format::new(FormatRules {
        seats: SeatRange { min: 2, max: 2 },
        starts: StartingPlayer::MiddleOfRandomTeam,
        teams: Teams::Of(TeamRules {
            hands: TeamHands::All,
            ..rules_of(Format::CONSTRUCTED)
        }),
        ..Format::CONSTRUCTED.rules()
    });
    let (t, s) = deal::<Large>(duel, 2);
    assert_eq!(
        State::<Small>::deal(&t, 7, Profile::EXACT).err(),
        Some(Misfit::Teams)
    );
    assert_teams(duel, &s, 2, &[], "a duel between teams");
    let copy = s.try_relayout::<Large>(&t).unwrap();
    assert_teams(duel, &copy, 2, &[], "its copy");
}
