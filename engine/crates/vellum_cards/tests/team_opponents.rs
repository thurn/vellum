//! A card that says "opponent" leaves out a teammate ([CR 102.3]): "a player's teammates are the
//! other players on their team, and the player's opponents are all players not on their team."
//! "Each other player" and "each player" include them. P0 and P1 are one team, P2 and P3 the
//! other. No scenario deals teams.
//!
//! [CR 102.3]: https://yawgatog.com/resources/magic-rules/#R1023

use vellum_cards::{CARDS, names};
use vellum_engine::{
    Choice, GameTable, Large, Opt, Profile, Replay, Scratch, Seat, State, Step, TurnStep, Zone,
    apply, next,
};
use vellum_kernel::format::{
    DeckRoles, Format, FormatRules, SeatRange, TeamHands, TeamRules, Teams,
};

const TEAMS: Format = Format::new(FormatRules {
    seats: SeatRange { min: 4, max: 4 },
    decks: DeckRoles::Library,
    maximum_sideboard: 0,
    teams: Teams::Of(TeamRules {
        of_seat: [0, 0, 1, 1, 0, 0],
        shared_turns: false,
        shared_totals: false,
        leaders: [false; Seat::MAX],
        hands: TeamHands::Hidden,
        first_team_skips_draw: false,
        deploy_creatures: false,
    }),
    ..Format::CONSTRUCTED.rules()
});

const SEATS: [Seat; 4] = [Seat::P0, Seat::P1, Seat::P2, Seat::P3];

struct Game {
    t: GameTable,
    s: State<Large>,
    x: Scratch<Large>,
    /// The players offered as a target by the first decision that offered any.
    targets: Vec<Seat>,
}

impl Game {
    /// A game in which each of the `cards` is in its player's zone. P0 also has six lands of
    /// each color the spells here need.
    fn new(cards: &[(Seat, &str, Zone)]) -> Self {
        let deck: &[(u8, &str)] = &[
            (6, names::SWAMP),
            (6, names::MOUNTAIN),
            (4, names::PLAINS),
            (4, names::GRIZZLY_BEARS),
            (4, names::SYPHON_SOUL),
            (4, names::FLAME_RIFT),
            (4, names::SIZZLE),
            (4, names::DURESS),
            (4, names::UNDERWORLD_DREAMS),
            (4, names::ELESH_NORN_GRAND_CENOBITE),
            (4, names::WARS_TOLL),
        ];
        let t = GameTable::for_seats(TEAMS, &CARDS, &[deck; 4], &[]).unwrap();
        let s = State::<Large>::deal(&t, 1, Profile::EXACT).unwrap();
        let mut game = Game {
            t,
            s,
            x: Scratch::new(),
            targets: Vec::new(),
        };
        let lands = [names::SWAMP, names::MOUNTAIN].into_iter();
        for land in lands.flat_map(|name| [name; 4]) {
            game.put(Seat::P0, land, Zone::Battlefield);
        }
        for &(player, name, zone) in cards {
            game.put(player, name, zone);
        }
        game
    }

    fn put(&mut self, player: Seat, name: &str, zone: Zone) {
        let card = (self.s.library(player).iter().copied())
            .find(|&slot| self.s.definition_name(&self.t, slot) == name)
            .unwrap();
        self.s.board().place(card, zone).unwrap();
    }

    fn options(&mut self) -> Vec<Opt<Large>> {
        match next(&mut self.s, &self.t, &mut self.x, &mut Replay) {
            Step::Decide(d) => d.candidates.options().collect(),
            Step::Over(outcome) => panic!("the game ended: {outcome:?}"),
        }
    }

    fn take(&mut self, choice: usize) {
        let choice = Choice::at(choice);
        apply(&mut self.s, &self.t, &mut self.x, &mut Replay, choice);
    }

    /// Answers one decision: casts `spell` if it is offered, and otherwise passes, or takes the
    /// first option where there is no passing.
    fn answer(&mut self, spell: Option<&str>) -> bool {
        let d = match next(&mut self.s, &self.t, &mut self.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(outcome) => panic!("the game ended: {outcome:?}"),
        };
        let options: Vec<Opt<Large>> = d.candidates.options().collect();
        if self.targets.is_empty() {
            self.targets = (options.iter())
                .filter_map(|option| match *option {
                    Opt::Player(player) => Some(player),
                    _ => None,
                })
                .collect();
        }
        let cast = options.iter().position(|option| {
            matches!(*option, Opt::Cast { slot, .. }
                if Some(self.s.definition_name(&self.t, slot)) == spell)
        });
        let pass = options.iter().position(|option| *option == Opt::Pass);
        let choice = cast.or(pass).unwrap_or(0);
        apply(
            &mut self.s,
            &self.t,
            &mut self.x,
            &mut Replay,
            Choice::at(choice),
        );
        cast.is_some()
    }

    /// P0 casts `spell` in their main phase, and it resolves.
    fn cast(mut self, spell: &str) -> Self {
        self.put(Seat::P0, spell, Zone::Hand);
        self.s
            .board()
            .begin_at(3, Seat::P0, TurnStep::PrecombatMain);
        assert!(self.answer(Some(spell)), "{spell} wasn't offered");
        while !self.s.stack().is_empty() {
            self.answer(None);
        }
        self
    }

    fn life(&self) -> [i64; 4] {
        SEATS.map(|player| i64::from(self.s.player(player).life()))
    }
}

#[test]
fn each_opponent_leaves_out_a_teammate() {
    let game = Game::new(&[]).cast(names::SIZZLE);
    assert_eq!(game.life(), [20, 20, 17, 17]);
}

#[test]
fn each_other_player_includes_a_teammate() {
    let game = Game::new(&[]).cast(names::SYPHON_SOUL);
    assert_eq!(game.life(), [26, 18, 18, 18]);
}

#[test]
fn each_player_includes_a_teammate() {
    let game = Game::new(&[]).cast(names::FLAME_RIFT);
    assert_eq!(game.life(), [16, 16, 16, 16]);
}

#[test]
fn target_opponent_offers_no_teammate() {
    let game = Game::new(&[]).cast(names::DURESS);
    assert_eq!(game.targets, [Seat::P2, Seat::P3]);
}

/// Elesh Norn gives the creatures "your opponents control" -2/-2, which a 2/2 doesn't survive.
#[test]
fn an_opponent_controls_leaves_out_a_teammates_creature() {
    let bears = SEATS.map(|player| (player, names::GRIZZLY_BEARS, Zone::Battlefield));
    let mut game = Game::new(&bears);
    game.put(
        Seat::P0,
        names::ELESH_NORN_GRAND_CENOBITE,
        Zone::Battlefield,
    );
    let game = game.cast(names::FLAME_RIFT);
    let alive = SEATS.map(|player| {
        game.s.battlefield().iter().any(|&slot| {
            game.s.controller(slot) == player
                && game.s.definition_name(&game.t, slot) == names::GRIZZLY_BEARS
        })
    });
    assert_eq!(alive, [true, true, false, false]);
}

#[test]
fn whenever_an_opponent_draws_leaves_out_a_teammate() {
    for (player, life) in [(Seat::P1, 20), (Seat::P2, 19)] {
        let mut game = Game::new(&[(Seat::P0, names::UNDERWORLD_DREAMS, Zone::Battlefield)]);
        // Something for the player to do, so that they are asked for priority.
        game.put(player, names::SWAMP, Zone::Hand);
        game.s.board().begin_at(3, player, TurnStep::Upkeep);
        while game.s.turn().step() != TurnStep::PrecombatMain {
            game.answer(None);
        }
        assert_eq!(i64::from(game.s.player(player).life()), life, "{player:?}");
    }
}

/// War's Toll makes all of an opponent's creatures attack if one does, so a teammate may stop
/// after their first attacker.
#[test]
fn a_teammates_attack_is_under_no_requirement_of_an_opponents_attack() {
    for (player, may_stop) in [(Seat::P1, true), (Seat::P2, false)] {
        let bears = (player, names::GRIZZLY_BEARS, Zone::Battlefield);
        let toll = (Seat::P0, names::WARS_TOLL, Zone::Battlefield);
        let mut game = Game::new(&[toll, bears, bears]);
        game.s
            .board()
            .begin_at(3, player, TurnStep::BeginningOfCombat);
        let attack = loop {
            let options = game.options();
            match (options.iter()).position(|option| matches!(option, Opt::Attack { .. })) {
                Some(attack) => break attack,
                None => {
                    game.answer(None);
                }
            }
        };
        game.take(attack);
        let mut options = game.options();
        if options
            .iter()
            .any(|option| matches!(option, Opt::AttackPlayer(_)))
        {
            game.take(0);
            options = game.options();
        }
        assert_eq!(
            options.contains(&Opt::Done),
            may_stop,
            "{player:?} {options:?}"
        );
    }
}
