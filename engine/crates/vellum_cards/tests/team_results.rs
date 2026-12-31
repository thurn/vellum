//! Who loses, leaves and wins a game between teams ([CR 104.2c]): "a team with at least one player
//! still in the game wins the game if all other teams have left the game." The formats differ in who
//! loses with whom: each player alone, a team that shares its totals ([CR 810.8a]), or a team with
//! its leader ([CR 104.3i]).
//!
//! These are here and not among the rules tests because they play printed cards.
//!
//! [CR 104.2c]: https://yawgatog.com/resources/magic-rules/#R1042c
//! [CR 104.3i]: https://yawgatog.com/resources/magic-rules/#R1043i
//! [CR 810.8a]: https://yawgatog.com/resources/magic-rules/#R8108a

use vellum_card::PlayerDesignation;
use vellum_cards::{CARDS, names};
use vellum_engine::event::{Event, LossCause};
use vellum_engine::{
    Choice, DecisionKind, Decklist, Format, GameTable, Large, LargeSlot, Number as _, Opt, Outcome,
    PlayerSet, Profile, Replay, Scratch, Seat, State, Step, TurnStep, Zone, ZoneKey, apply,
    concede, next,
};
use vellum_module_testing::teams::{
    ALTERNATING_TEAMS, EMPEROR, TEAM_VS_TEAM, THREE_HEADED_GIANT, TWO_HEADED_GIANT,
};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const P2: Seat = Seat::P2;
const P3: Seat = Seat::P3;
const P4: Seat = Seat::P4;
const P5: Seat = Seat::P5;

/// Palace Jailer is in it for the monarch that some tests name.
const DECK: &Decklist = &[
    (30, names::PLAINS),
    (2, names::PLATINUM_ANGEL),
    (2, names::EXQUISITE_ARCHANGEL),
    (2, names::LICHS_MIRROR),
    (2, names::IMMORTAL_COIL),
    (2, names::FELIDAR_SOVEREIGN),
    (2, names::ABYSSAL_PERSECUTOR),
    (2, names::PHYREXIAN_UNLIFE),
    (2, names::SHAHRAZAD),
    (2, names::PALACE_JAILER),
];

struct Game {
    t: GameTable,
    s: State<Large>,
    x: Scratch<Large>,
}

impl Game {
    /// A game of `format` between `seats` players, at the precombat main phase of P0's turn.
    fn new(format: Format, seats: usize) -> Game {
        Game::at(format, seats, P0, TurnStep::PrecombatMain)
    }

    /// [`Game::new`], at `step` of the turn of `active`.
    fn at(format: Format, seats: usize, active: Seat, step: TurnStep) -> Game {
        let mut g = Game::dealt(format, seats);
        g.s.board().begin_at(5, active, step);
        g
    }

    /// [`Game::new`], before the turn of `active`, so that what happens at its steps triggers.
    fn before_turn_of(active: Seat, format: Format, seats: usize) -> Game {
        let mut g = Game::dealt(format, seats);
        g.s.board().begin_before_turn(5, active);
        g
    }

    fn dealt(format: Format, seats: usize) -> Game {
        let t = GameTable::for_seats(format, &CARDS, &vec![DECK; seats], &[]).unwrap();
        let s = State::<Large>::deal(&t, 1, Profile::EXACT).unwrap();
        let x = Scratch::recording();
        Game { t, s, x }
    }

    /// Moves a card `name` from the library of `player` to `zone`.
    fn put(&mut self, player: Seat, name: &str, zone: Zone) -> LargeSlot {
        let card = (self.s.library(player).iter().copied())
            .find(|&slot| self.s.definition_name(&self.t, slot) == name)
            .unwrap();
        self.s.board().place(card, zone).unwrap();
        card
    }

    fn controls(&mut self, player: Seat, name: &str) -> LargeSlot {
        self.put(player, name, Zone::Battlefield)
    }

    fn set_life(&mut self, player: Seat, life: i64) {
        self.s.board().set_life(player, life);
    }

    fn life(&self, player: Seat) -> i64 {
        self.s.player(player).life().to_i64()
    }

    fn concede(&mut self, player: Seat) {
        concede(&mut self.s, &self.t, &mut self.x, player);
    }

    /// Passes priority, and answers any other question with its first option, until the game ends
    /// or, at a question, `until` holds. Then returns the outcome so far.
    fn play_until(&mut self, until: impl Fn(&State<Large>) -> bool) -> Option<Outcome> {
        for _ in 0..500 {
            let d = match next(&mut self.s, &self.t, &mut self.x, &mut Replay) {
                Step::Over(outcome) => return Some(outcome),
                Step::Decide(d) => d,
            };
            if until(&self.s) {
                return None;
            }
            let pass = (d.kind == DecisionKind::Priority).then(|| {
                d.candidates
                    .options()
                    .position(|option| option == Opt::Pass)
            });
            let choice = Choice::at(pass.flatten().unwrap_or(0));
            apply(&mut self.s, &self.t, &mut self.x, &mut Replay, choice);
        }
        panic!("the game went on: {:?}", self.s.turn());
    }

    /// Checks state-based actions, and goes on to the next question.
    fn check(&mut self) -> Option<Outcome> {
        let outcome = self.play_until(|_| true);
        self.s
            .check_invariants(&self.t)
            .expect("the kernel's invariants hold");
        outcome
    }

    /// P0's library is empty as they draw for their turn, which is at its upkeep.
    fn draw_from_empty(&mut self) -> Option<Outcome> {
        for slot in self.s.library(P0).to_vec() {
            self.s.board().place(slot, Zone::Graveyard).unwrap();
        }
        self.play_until(|s| s.turn().step() > TurnStep::Draw)
    }

    /// Who lost, each with why, and who was reported as the winner, in the events so far.
    fn reported(&mut self) -> (Vec<(Seat, LossCause<Large>)>, Vec<Seat>) {
        let (mut lost, mut won) = (Vec::new(), Vec::new());
        for event in self.x.events.drain() {
            match event {
                Event::Lose { player, cause } | Event::LeftGame { player, cause } => {
                    lost.push((player, cause));
                }
                Event::Win { player } => won.push(player),
                _ => {}
            }
        }
        (lost, won)
    }

    /// Asserts that the game goes on between `players`, and that nothing of anyone else's is left.
    fn assert_goes_on_between(&self, players: &[Seat]) {
        let players = PlayerSet::of(players.iter().copied());
        assert_eq!(self.s.outcome(), None);
        assert_eq!(self.s.players(), players);
        for player in self.s.seated().without_all(players).in_seat_order() {
            for zone in [Zone::Library, Zone::Hand, Zone::Graveyard] {
                let zone = ZoneKey::Of(player, zone);
                assert!(self.s.zone(zone).is_empty(), "{player:?} left cards");
            }
            assert!(
                !(self.s.battlefield().iter()).any(|&p| self.s.object(p).owner() == Some(player)),
                "{player:?} left permanents"
            );
        }
    }

    /// Asserts that the game is over, that the outcome names `named` and that `team` won.
    fn assert_won(&self, named: Seat, team: &[Seat]) {
        assert_eq!(self.s.outcome(), Some(Outcome::Win(named)));
        assert_eq!(self.s.winners(), PlayerSet::of(team.iter().copied()));
    }
}

/// See CR 104.3g: "a team loses the game if all players on that team have lost the game." P0 and P2
/// are one team.
#[test]
fn a_teammate_plays_on_and_wins_for_the_player_who_lost() {
    let mut g = Game::new(ALTERNATING_TEAMS, 4);
    g.controls(P0, names::PLAINS);
    g.set_life(P0, 0);
    g.check();
    g.assert_goes_on_between(&[P1, P2, P3]);
    assert_eq!(g.reported(), (vec![(P0, LossCause::Life)], vec![]));
    g.concede(P1);
    g.assert_goes_on_between(&[P2, P3]);
    g.concede(P3);
    g.assert_won(P2, &[P0, P2]);
    let (lost, won) = g.reported();
    assert_eq!(lost, [(P1, LossCause::Concede), (P3, LossCause::Concede)]);
    assert_eq!(won, [P2]);
}

#[test]
fn a_team_of_two_wins_when_all_three_enemies_have_left() {
    let mut g = Game::new(TEAM_VS_TEAM, 5);
    g.concede(P0);
    for enemy in [P2, P3] {
        g.concede(enemy);
        assert_eq!(g.s.outcome(), None);
    }
    g.concede(P4);
    g.assert_won(P1, &[P0, P1]);
}

/// See CR 810.8b: "If a player concedes, their team leaves the game immediately. That team loses the
/// game."
#[test]
fn a_concession_is_the_teams() {
    for loser in [P0, P1] {
        let mut g = Game::new(TWO_HEADED_GIANT, 4);
        // It stops no concession.
        g.controls(P1, names::PLATINUM_ANGEL);
        g.concede(loser);
        g.assert_won(P2, &[P2, P3]);
        let lost = vec![(P0, LossCause::Concede), (P1, LossCause::Concede)];
        assert_eq!(g.reported(), (lost, vec![P2]));
    }
    let mut g = Game::new(THREE_HEADED_GIANT, 6);
    g.concede(P4);
    g.assert_won(P0, &[P0, P1, P2]);
}

#[test]
fn a_draw_from_an_empty_library_loses_for_the_team() {
    let mut g = Game::at(TWO_HEADED_GIANT, 4, P0, TurnStep::Upkeep);
    g.draw_from_empty();
    g.assert_won(P2, &[P2, P3]);
    let lost = vec![(P0, LossCause::Library), (P1, LossCause::Library)];
    assert_eq!(g.reported(), (lost, vec![P2]));
}

/// Immortal Coil: "When there are no cards in your graveyard, you lose the game."
#[test]
fn an_effect_that_makes_a_player_lose_makes_the_team_lose() {
    let mut g = Game::new(TWO_HEADED_GIANT, 4);
    g.controls(P0, names::IMMORTAL_COIL);
    g.play_until(|s| s.turn().step() > TurnStep::PrecombatMain);
    g.assert_won(P2, &[P2, P3]);
    let mut g = Game::new(ALTERNATING_TEAMS, 4);
    g.controls(P0, names::IMMORTAL_COIL);
    g.play_until(|s| !s.players().contains(P0));
    g.assert_goes_on_between(&[P1, P2, P3]);
}

/// See CR 104.4d: "the game is a draw if all remaining teams lose simultaneously."
#[test]
fn both_teams_losing_at_once_is_a_draw() {
    let mut g = Game::new(TWO_HEADED_GIANT, 4);
    g.set_life(P0, 0);
    g.set_life(P3, 0);
    assert_eq!(g.check(), Some(Outcome::Draw));
    assert!(g.s.winners().is_empty());
    let mut g = Game::new(ALTERNATING_TEAMS, 4);
    g.concede(P0);
    for player in [P1, P2, P3] {
        g.set_life(player, 0);
    }
    assert_eq!(g.check(), Some(Outcome::Draw));
}

/// See CR 810.8a: "If an effect says that a player can't lose the game, that player's team can't lose
/// the game." Phyrexian Unlife protects from 0 life alone.
#[test]
fn an_effect_that_keeps_one_teammate_from_losing_keeps_the_other() {
    let mut g = Game::at(TWO_HEADED_GIANT, 4, P0, TurnStep::Upkeep);
    let angel = g.controls(P1, names::PLATINUM_ANGEL);
    g.set_life(P0, 0);
    g.draw_from_empty();
    g.assert_goes_on_between(&[P0, P1, P2, P3]);
    assert!(
        !g.s.player(P0).drew_from_empty(),
        "the failed draw is forgotten"
    );
    g.s.board().place(angel, Zone::Graveyard).unwrap();
    g.play_until(|_| false);
    g.assert_won(P2, &[P2, P3]);

    for draws in [false, true] {
        let mut g = Game::at(TWO_HEADED_GIANT, 4, P0, TurnStep::Upkeep);
        g.controls(P1, names::PHYREXIAN_UNLIFE);
        g.set_life(P0, 0);
        if draws {
            g.draw_from_empty();
            g.assert_won(P2, &[P2, P3]);
        } else {
            g.check();
            g.assert_goes_on_between(&[P0, P1, P2, P3]);
        }
    }

    // Teammates who don't share their totals lose each for themselves.
    let mut g = Game::new(ALTERNATING_TEAMS, 4);
    g.controls(P2, names::PLATINUM_ANGEL);
    g.set_life(P0, 0);
    g.check();
    g.assert_goes_on_between(&[P1, P2, P3]);
}

/// Felidar Sovereign: "At the beginning of your upkeep, if you have 40 or more life, you win the
/// game." Abyssal Persecutor: "You can't win the game and your opponents can't lose the game."
#[test]
fn a_team_wins_by_an_effect_unless_a_teammate_it_wins_with_cant() {
    for (format, wins) in [(TWO_HEADED_GIANT, false), (ALTERNATING_TEAMS, true)] {
        let mut g = Game::before_turn_of(P0, format, 4);
        let mate = (g.s.teammates_of(P0).in_seat_order().next()).unwrap();
        g.controls(P0, names::FELIDAR_SOVEREIGN);
        g.controls(mate, names::ABYSSAL_PERSECUTOR);
        g.set_life(P0, 50);
        g.set_life(mate, 50);
        g.play_until(|s| s.turn().number() >= 5 && s.turn().step() > TurnStep::Draw);
        if wins {
            g.assert_won(P0, &[P0, mate]);
        } else {
            g.assert_goes_on_between(&[P0, P1, P2, P3]);
        }
    }
}

/// See the ruling on Lich's Mirror: "you'll do what Lich's Mirror says and your teammate won't do
/// anything. This is true even if the reason your team would lose is because your teammate tried to
/// draw a card with an empty library".
#[test]
fn a_replaced_loss_saves_the_team_and_only_its_controller_acts() {
    let mut g = Game::at(TWO_HEADED_GIANT, 4, P0, TurnStep::Upkeep);
    g.controls(P1, names::LICHS_MIRROR);
    g.controls(P1, names::PLAINS);
    let kept = g.controls(P0, names::PLAINS);
    g.draw_from_empty();
    g.assert_goes_on_between(&[P0, P1, P2, P3]);
    assert_eq!(g.s.object(kept).zone(), Zone::Battlefield);
    assert_eq!(g.life(P1), 20);
    assert!(!g.s.battlefield().iter().any(|&p| g.s.controller(p) == P1));

    // The team has one loss, so one Archangel replaces it.
    let mut g = Game::new(TWO_HEADED_GIANT, 4);
    let angels = [P0, P1].map(|player| g.controls(player, names::EXQUISITE_ARCHANGEL));
    g.set_life(P0, 0);
    g.play_until(|_| true);
    assert_eq!(g.s.outcome(), None);
    let zones = angels.map(|slot| g.s.object(slot).zone());
    assert_eq!(zones, [Zone::Exile, Zone::Battlefield]);
}

/// See CR 104.3i: "a team loses the game if its emperor loses the game." P1 and P4 are the emperors.
#[test]
fn a_general_leaves_alone_and_an_emperor_with_both_generals() {
    let mut g = Game::new(EMPEROR, 6);
    g.set_life(P0, 0);
    g.check();
    g.assert_goes_on_between(&[P1, P2, P3, P4, P5]);

    let mut g = Game::new(EMPEROR, 6);
    g.set_life(P1, 0);
    g.check();
    g.assert_won(P3, &[P3, P4, P5]);
    let lost = [P0, P1, P2]
        .map(|player| (player, LossCause::Life))
        .to_vec();
    assert_eq!(g.reported(), (lost, vec![P3]));

    let mut g = Game::new(EMPEROR, 6);
    g.concede(P4);
    g.assert_won(P0, &[P0, P1, P2]);
}

/// See CR 101.2: "the 'can't' effect takes precedence."
#[test]
fn a_general_who_cant_lose_stays_without_their_emperor() {
    for concedes in [false, true] {
        let mut g = Game::new(EMPEROR, 6);
        g.controls(P0, names::PLATINUM_ANGEL);
        g.controls(P2, names::PLAINS);
        if concedes {
            g.concede(P1);
        } else {
            g.set_life(P1, 0);
        }
        g.check();
        g.assert_goes_on_between(&[P0, P3, P4, P5]);
        g.concede(P4);
        g.assert_won(P0, &[P0, P1, P2]);
    }
}

#[test]
fn a_generals_archangel_replaces_the_loss_that_the_emperors_brings() {
    let mut g = Game::new(EMPEROR, 6);
    let angel = g.controls(P2, names::EXQUISITE_ARCHANGEL);
    g.set_life(P2, 7);
    g.set_life(P1, 0);
    g.check();
    g.assert_goes_on_between(&[P2, P3, P4, P5]);
    assert_eq!(g.s.object(angel).zone(), Zone::Exile);
    assert_eq!(g.life(P2), 20);

    // The emperor's own saves everyone, and asks nothing of a general.
    let mut g = Game::new(EMPEROR, 6);
    let angels = [P1, P2].map(|player| g.controls(player, names::EXQUISITE_ARCHANGEL));
    g.set_life(P1, 0);
    g.check();
    g.assert_goes_on_between(&[P0, P1, P2, P3, P4, P5]);
    let zones = angels.map(|slot| g.s.object(slot).zone());
    assert_eq!(zones, [Zone::Exile, Zone::Battlefield]);
}

/// The emperor P1 is the monarch on their own turn. Their general P2, who is next, leaves with them,
/// so the crown goes to P3 at once and never to P2. P0's Angel keeps the game going.
#[test]
fn the_crown_passes_over_a_teammate_who_leaves_too() {
    let mut g = Game::at(EMPEROR, 6, P1, TurnStep::PrecombatMain);
    g.controls(P0, names::PLATINUM_ANGEL);
    let _ = g.s.take_designation(P1, PlayerDesignation::Monarch);
    g.concede(P1);
    let crowned: Vec<Seat> =
        g.x.events
            .drain()
            .filter_map(|event| match event {
                Event::DesignationTaken { player, .. } => Some(player),
                _ => None,
            })
            .collect();
    assert_eq!(crowned, [P3]);
}

/// Shahrazad: "Each player who doesn't win the subgame loses half their life, rounded up." P0 has
/// left the subgame when their teammate P2 wins it.
#[test]
fn a_team_wins_a_subgame() {
    let mut g = Game::new(ALTERNATING_TEAMS, 4);
    for _ in 0..2 {
        g.controls(P0, names::PLAINS);
    }
    let spell = g.put(P0, names::SHAHRAZAD, Zone::Hand);
    let Step::Decide(d) = next(&mut g.s, &g.t, &mut g.x, &mut Replay) else {
        panic!("the game ended");
    };
    let cast = (d.candidates.options())
        .position(|option| matches!(option, Opt::Cast { slot, .. } if slot == spell))
        .expect("Shahrazad can be cast");
    apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice::at(cast));
    g.play_until(State::in_subgame);
    for player in [P0, P1, P3] {
        g.concede(player);
    }
    g.check();
    g.assert_goes_on_between(&[P0, P1, P2, P3]);
    assert_eq!(
        [P0, P1, P2, P3].map(|player| g.life(player)),
        [20, 10, 20, 10]
    );
}
