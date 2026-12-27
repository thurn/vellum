//! "Starting with you, each player may pay any amount of life. Repeat this process until no one
//! pays life" ([`PlayersEffect::PayLifeInTurns`]), and "for each 1 life they paid this way"
//! ([`Amount::LifePaidThisWayBy`]), read here as energy counters.
//!
//! [`PlayersEffect::PayLifeInTurns`]: vellum_card::PlayersEffect::PayLifeInTurns

use vellum_card::prelude::{
    Ability, Amount, CardDef, CounterKind, Effect, Face, Governed, ManaCost, PlayerRules, Players,
    RuleChange, Types, When, card, each_player, for_each_player, pay_life_in_turns, sequence,
    that_player,
};
use vellum_kernel::format::Format;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::Purpose;
use crate::facade::ids::Seat;
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay, Scratch,
    State, Step, apply, next,
};

const ENERGY: CounterKind = CounterKind::Energy;

static PLAGUE: CardDef = card(
    "Test Plague",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&sequence(&[
            Effect::Keyword(&pay_life_in_turns(each_player())),
            for_each_player(
                each_player(),
                &Effect::AddPlayerCounters {
                    player: that_player(),
                    kind: ENERGY,
                    count: Amount::LifePaidThisWayBy(Players::ThatPlayer),
                },
            ),
        ]))])],
);
/// "Your life total can't change."
static STEADY: CardDef = card(
    "Test Steady",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LIFE_CANT_CHANGE),
            when: When::AsUsual,
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &PLAGUE, &STEADY]);
const DECK: &Decklist = &[(40, LAND.name), (10, PLAGUE.name), (10, STEADY.name)];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// The spell of the player with priority resolves.
fn resolve(g: &mut Game, caster: Seat) {
    let spell = g.give(caster, PLAGUE.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
}

/// `player` is asked and pays `life`. They may pay any amount up to `most`, the life they have
/// left. The position between two questions of a resolution is still the one it began in.
fn pays_of(g: &mut Game, player: Seat, life: u8, most: usize) {
    let question = g.current();
    assert_eq!(question.prompt.purpose, Purpose::PayAnyLife);
    assert_eq!((question.player, question.len()), (player, most + 1));
    g.pick(Opt::Number(life));
}

/// [`pays_of`] where the most is not what the test is about.
fn pays(g: &mut Game, player: Seat, life: u8) {
    let most = g.current().len() - 1;
    pays_of(g, player, life, most);
}

fn energy(g: &Game) -> [u8; 2] {
    [g.me, g.them].map(|player| g.s.player_counters_of(player, ENERGY))
}

#[test]
fn the_rounds_go_on_until_a_whole_one_passes_with_nothing_paid() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    resolve(&mut g, me);
    // Each payment lowers what the player may pay the next time.
    for (player, life, most) in [
        (me, 3, 20),
        (them, 0, 20),
        (me, 0, 17),
        (them, 5, 20),
        (me, 2, 17),
        (them, 0, 15),
        (me, 0, 15),
        (them, 0, 15),
    ] {
        pays_of(&mut g, player, life, most);
    }
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!([me, them].map(|player| g.s.player(player).life()), [15, 15]);
    assert_eq!(energy(&g), [5, 5]);
}

#[test]
fn nobody_paying_at_once_ends_it_after_one_round() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    resolve(&mut g, me);
    pays(&mut g, me, 0);
    pays(&mut g, them, 0);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(energy(&g), [0, 0]);
}

/// "Starting with you" is the spell's controller, whoever's turn it is.
#[test]
fn the_controller_is_asked_first_on_another_players_turn() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.main(me);
    g.choose(Choice(0));
    resolve(&mut g, them);
    pays(&mut g, them, 1);
    pays(&mut g, me, 0);
    pays(&mut g, them, 0);
    pays(&mut g, me, 0);
    assert_eq!(energy(&g), [0, 1]);
}

/// A player may pay all their life. They have none to pay in the next round, so they aren't asked,
/// and what they paid for is made before they lose.
#[test]
fn a_player_who_pays_everything_still_gets_what_they_paid_for() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    resolve(&mut g, me);
    pays(&mut g, me, 20);
    pays(&mut g, them, 0);
    pays(&mut g, them, 0);
    assert_eq!(energy(&g), [20, 0]);
}

#[test]
fn a_player_whose_life_total_cant_change_isnt_asked() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(them, STEADY.name, Zone::Battlefield);
    resolve(&mut g, me);
    pays(&mut g, me, 1);
    pays(&mut g, me, 0);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(energy(&g), [1, 0]);
}

/// Each spell counts only what was paid as it resolved.
#[test]
fn a_second_spell_starts_again_from_nothing() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    resolve(&mut g, me);
    for (player, life) in [(me, 2), (them, 0), (me, 0), (them, 0)] {
        pays(&mut g, player, life);
    }
    resolve(&mut g, me);
    for (player, life) in [(me, 0), (them, 1), (me, 0), (them, 0)] {
        pays(&mut g, player, life);
    }
    assert_eq!(energy(&g), [2, 1]);
}

#[test]
fn three_players_are_asked_in_turn_order_from_the_controller() {
    let decks = [DECK; 3];
    let sideboards: [&Decklist; 3] = [&[]; 3];
    let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
    let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P1, TurnStep::PrecombatMain);
    let owned =
        s.zone(ZoneKey::Of(Seat::P1, Zone::Library)) | s.zone(ZoneKey::Of(Seat::P1, Zone::Hand));
    let spell = (crate::fixture_slots(owned))
        .find(|&slot| s.definition_name(&t, slot) == PLAGUE.name)
        .expect("a card of that name");
    s.board().place(spell, Zone::Hand).unwrap();
    let mut x = Scratch::new();
    let mut asked = Vec::new();
    let mut cast_it = false;
    let mut answers = [0_u8, 4, 0, 0, 0, 0].into_iter();
    loop {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended");
        };
        let wanted = if d.prompt.purpose == Purpose::PayAnyLife {
            asked.push(d.player);
            Opt::Number(answers.next().expect("one more round than expected").into())
        } else if !cast_it && d.player == Seat::P1 {
            cast_it = true;
            Opt::Cast {
                slot: spell,
                face: crate::facade::card::FaceIx::FRONT,
                costs: vellum_card::Castings::NONE,
            }
        } else if asked.is_empty() {
            Opt::Pass
        } else {
            break;
        };
        let choice = (0..d.len())
            .map(Choice::at)
            .find(|&c| d.candidates.option(c) == Some(wanted))
            .unwrap_or_else(|| panic!("{wanted:?} not offered in {d:?}"));
        apply(&mut s, &t, &mut x, &mut Replay, choice);
    }
    let round = [Seat::P1, Seat::P2, Seat::P0];
    assert_eq!(asked, [round, round].concat());
    let energy = round.map(|player| s.player_counters_of(player, ENERGY));
    assert_eq!(energy, [0, 4, 0]);
}
