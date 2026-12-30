//! "The number of opponents you have" is `Amount::PlayersWho` of every opponent with a
//! condition that always holds. A player who has left the game is no longer a player in it
//! ([CR 800.4a]), so the count falls. Six seats need the large layout.
//!
//! [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a

use vellum_card::{Amount, Condition, Cost, Effect, Players};
use vellum_kernel::format::Format;

use crate::facade::card::{Ability, CardDef, Face, Types};
use crate::facade::state::TurnStep;
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, GameTable, Large, Opt, Profile, Replay, Scratch, Seat, State, Step, apply,
    concede, next,
};

type Game = State<Large>;

static EVERY_OPPONENT: Condition = Condition::All(&[]);

static GAIN_FOR_EACH_OPPONENT: Effect = Effect::GainLife {
    player: Players::You,
    amount: Amount::PlayersWho(Players::EachOpponent, &EVERY_OPPONENT),
};

/// "{0}: You gain life equal to the number of opponents you have."
static CENSUS: CardDef = CardDef {
    name: "Test Census",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::NONE).effect(&GAIN_FOR_EACH_OPPONENT)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// Each player's life total, read in their place.
static LIFE: Amount = Amount::Life(Players::You);

static GAIN_FOR_EACH_PLAYER_AHEAD: Effect = Effect::GainLife {
    player: Players::You,
    amount: Amount::PlayersWithAtLeastMore(Players::EachPlayer, 2, &LIFE),
};

/// "{0}: You gain life equal to the number of players who have at least 2 more life than you."
static MARGIN: CardDef = CardDef {
    name: "Test Margin",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::NONE).effect(&GAIN_FOR_EACH_PLAYER_AHEAD)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&CENSUS, &MARGIN]);

const DECK: &[(u8, &str)] = &[(40, "Test Census")];

/// Activates the census once and resolves it.
fn count(t: &GameTable, s: &mut Game, x: &mut Scratch<Large>) {
    let mut activated = false;
    loop {
        let d = match next(s, t, x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        };
        if activated && s.stack().is_empty() {
            return;
        }
        let wanted = (0..d.len() as u16).map(Choice).find(|&c| {
            matches!(
                d.candidates.option(c),
                Some(Opt::Activate { .. }) if !activated
            ) || matches!(d.candidates.option(c), Some(Opt::Pass) if activated)
        });
        apply(s, t, x, &mut Replay, wanted.expect("offered"));
        activated = true;
    }
}

/// Six players, the first of them with a card of `deck` on the battlefield.
fn six(deck: &'static [(u8, &'static str)]) -> (GameTable, Game) {
    let decks = vec![deck; 6];
    let sideboards: Vec<&[(u8, &str)]> = vec![&[]; 6];
    let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
    let mut s = Game::deal(&t, 5, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    crate::facade::rederive(&mut s, &t).unwrap();
    let p = Seat::P0;
    let slot = crate::fixture_slots(s.zone(crate::facade::state::ZoneKey::Of(
        p,
        crate::facade::state::Zone::Library,
    )))
    .next()
    .unwrap();
    s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        slot,
        crate::facade::state::Zone::Battlefield,
        Place::Top,
    )
    .unwrap();
    crate::facade::rederive(&mut s, &t).unwrap();
    (t, s)
}

#[test]
fn the_count_of_opponents_falls_when_one_of_six_players_leaves() {
    let (t, mut s) = six(DECK);
    let mut x = Scratch::recording();
    let p = Seat::P0;
    count(&t, &mut s, &mut x);
    assert_eq!(s.player(p).life(), 25);

    let leaver = s.opponents_of(p).in_seat_order().nth(2).unwrap();
    concede(&mut s, &t, &mut x, leaver);
    count(&t, &mut s, &mut x);
    assert_eq!(s.player(p).life(), 29);
}

/// "At least two more than you" leaves out a player who has one more, and compares each player with
/// you as the ability resolves, so the life it gives you changes the next count.
#[test]
fn a_margin_of_two_leaves_out_a_player_who_has_one_more() {
    let (t, mut s) = six(&[(40, "Test Margin")]);
    let mut x = Scratch::recording();
    let p = Seat::P0;
    let ahead = [0, 1, 2, 2, 7];
    for (opponent, by) in s.opponents_of(p).in_seat_order().zip(ahead) {
        s.board().set_life(opponent, 20 + by);
    }
    count(&t, &mut s, &mut x);
    assert_eq!(s.player(p).life(), 23, "three have at least 22");
    count(&t, &mut s, &mut x);
    assert_eq!(s.player(p).life(), 24, "one has at least 25");
    let leader = s.opponents_of(p).in_seat_order().last().unwrap();
    concede(&mut s, &t, &mut x, leader);
    count(&t, &mut s, &mut x);
    assert_eq!(s.player(p).life(), 24, "a player who left is not counted");
}
