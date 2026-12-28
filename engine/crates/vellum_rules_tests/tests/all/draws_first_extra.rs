//! "The first time you would draw a card each turn except the first card you draw during each of your
//! draw steps, you draw four cards instead." (`Draws::FirstExceptDrawStepFirst`, see CR 614.1a), with
//! test-only cards.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Seat;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::table::Capability;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, Replay, Step, next};

/// The replacement itself.
static GENIUS: CardDef = card(
    "Test Genius",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::replacing(&Replacement::first_draw_except_draw_step_first(
                Players::You,
            ))
            .effect(&draw(you(), 4)),
        ])],
);

/// "If you would draw a card, you gain 1 life instead."
static GAINER: CardDef = card(
    "Test Draw Gainer",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::replacing(&Replacement::draws(Players::You)).effect(&gain_life(you(), 1))
        ])],
);

const fn drawing(abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(abilities)
}

static DRAW_NONE: CardDef = card(
    "Test Extra Draw None",
    &[drawing(&[Ability::spell().effect(&draw(you(), 0))])],
);
static DRAW_ONE: CardDef = card(
    "Test Extra Draw One",
    &[drawing(&[Ability::spell().effect(&draw(you(), 1))])],
);
static DRAW_THREE: CardDef = card(
    "Test Extra Draw Three",
    &[drawing(&[Ability::spell().effect(&draw(you(), 3))])],
);

static CARDS: CardTable =
    CardTable::new(&[&LAND, &GENIUS, &GAINER, &DRAW_NONE, &DRAW_ONE, &DRAW_THREE]);
static WITHOUT: CardTable = CardTable::new(&[&LAND, &DRAW_ONE]);

const DECK: &Decklist = &[
    (40, LAND.name),
    (3, GENIUS.name),
    (1, GAINER.name),
    (2, DRAW_NONE.name),
    (5, DRAW_ONE.name),
    (3, DRAW_THREE.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// How many cards `player` draws as they cast the spell `name` and it resolves.
fn drawn(g: &mut Game, player: Seat, name: &str) -> usize {
    let spell = g.give(player, name, Zone::Hand);
    let before = g.s.library(player).len();
    g.s.board().set_priority(player);
    g.pick(cast(spell));
    g.pass_both();
    while g.current().kind == DecisionKind::ChooseObject {
        g.choose(Choice(0));
    }
    assert!(g.s.stack().is_empty());
    before - g.s.library(player).len()
}

/// Casts one of the cards of this name, whichever of several alike the decision offers.
fn cast_named(g: &mut Game, name: &str) {
    let d = g.decide();
    let offered = (0..d.len())
        .filter_map(|i| d.candidates.option(Choice::at(i)))
        .find(|option| {
            matches!(option, Opt::Cast { slot, .. } if g.s.definition_name(&g.t, *slot) == name)
        });
    g.pick(offered.expect("a cast of that card"));
}

#[test]
fn only_the_first_draw_of_the_turn_is_replaced() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, GENIUS.name, Zone::Battlefield);
    assert_eq!(
        drawn(&mut g, them, DRAW_ONE.name),
        1,
        "their draws are theirs"
    );
    assert_eq!(drawn(&mut g, me, DRAW_NONE.name), 0, "no draw to replace");
    assert_eq!(drawn(&mut g, me, DRAW_ONE.name), 4);
    assert_eq!(drawn(&mut g, me, DRAW_ONE.name), 1);
    assert_eq!(drawn(&mut g, me, DRAW_THREE.name), 3);
    g.s.check_invariants(&g.t).expect("kernel invariants hold");
}

/// See CR 121.2: "that player performs that many individual card draws."
#[test]
fn of_three_cards_the_first_becomes_four() {
    let mut g = game();
    let me = g.me;
    g.give(me, GENIUS.name, Zone::Battlefield);
    assert_eq!(drawn(&mut g, me, DRAW_THREE.name), 6);
}

/// The second replaces the first of the four cards, and neither applies again (see CR 614.5).
#[test]
fn two_of_them_draw_seven() {
    let mut g = game();
    let me = g.me;
    g.give(me, GENIUS.name, Zone::Battlefield);
    g.give(me, GENIUS.name, Zone::Battlefield);
    assert_eq!(drawn(&mut g, me, DRAW_ONE.name), 7);
    assert_eq!(drawn(&mut g, me, DRAW_ONE.name), 1);
}

#[test]
fn one_that_comes_after_a_draw_waits_for_the_next_turn() {
    let mut g = game();
    let me = g.me;
    assert_eq!(drawn(&mut g, me, DRAW_ONE.name), 1);
    g.give(me, GENIUS.name, Zone::Battlefield);
    assert_eq!(drawn(&mut g, me, DRAW_ONE.name), 1);
}

/// A draw that was replaced would have happened, so the next one is not the first.
#[test]
fn a_draw_that_something_else_replaced_was_the_first() {
    let mut g = game();
    let me = g.me;
    let gainer = g.give(me, GAINER.name, Zone::Battlefield);
    assert_eq!(drawn(&mut g, me, DRAW_ONE.name), 0);
    g.s.move_object(&mut Sink::off(), gainer, Zone::Graveyard, Place::Top)
        .unwrap();
    g.give(me, GENIUS.name, Zone::Battlefield);
    assert_eq!(drawn(&mut g, me, DRAW_ONE.name), 1);
}

/// The count is of the player's draws and not of the permanent's uses.
#[test]
fn a_new_controller_has_a_first_draw_of_their_own() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let genius = g.give(me, GENIUS.name, Zone::Battlefield);
    assert_eq!(drawn(&mut g, me, DRAW_ONE.name), 4);
    g.s.board().set_controller(genius, them);
    assert_eq!(drawn(&mut g, them, DRAW_ONE.name), 4);
    assert_eq!(drawn(&mut g, them, DRAW_ONE.name), 1);
}

/// The first card drawn in the draw step is neither replaced nor counted, and one drawn before it,
/// in the upkeep, is the first of the turn.
#[test]
fn the_draw_steps_first_card_is_left_out() {
    for in_upkeep in [false, true] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        g.give(them, GENIUS.name, Zone::Battlefield);
        g.give(them, DRAW_ONE.name, Zone::Hand);
        let hand = |g: &Game| g.s.zone(ZoneKey::Of(them, Zone::Hand)).count();
        let mut before = hand(&g);
        let mut cast_in_upkeep = !in_upkeep;
        for _ in 0..60 {
            let d = g.decide();
            let turn = g.s.turn();
            if turn.active() == them && turn.step() == TurnStep::Draw && g.s.stack().is_empty() {
                break;
            }
            if !cast_in_upkeep
                && d.player == them
                && turn.active() == them
                && turn.step() == TurnStep::Upkeep
            {
                cast_in_upkeep = true;
                cast_named(&mut g, DRAW_ONE.name);
                // The spell leaves the hand.
                before -= 1;
            } else {
                g.choose(Choice(0));
            }
        }
        assert_eq!(g.s.turn().step(), TurnStep::Draw);
        let extra = if in_upkeep { 4 } else { 0 };
        assert_eq!(hand(&g), before + 1 + extra, "the step's own card is one");
        // Another draw in the step is the first of the others unless the upkeep had one.
        let library = g.s.library(them).len();
        g.give(them, DRAW_ONE.name, Zone::Hand);
        g.s.board().set_priority(them);
        cast_named(&mut g, DRAW_ONE.name);
        g.pass_both();
        let took = library - 1 - g.s.library(them).len();
        assert_eq!(took, if in_upkeep { 1 } else { 4 });
        assert_ne!(me, them);
    }
}

/// See CR 614.11: "These effects are applied even if no cards could be drawn".
#[test]
fn a_draw_from_an_empty_library_is_replaced_and_loses() {
    let mut g = game();
    let me = g.me;
    g.give(me, GENIUS.name, Zone::Battlefield);
    let spell = g.give(me, DRAW_ONE.name, Zone::Hand);
    while g.s.library(me).len() > 3 {
        let slot = g.s.library(me)[0];
        g.s.move_object(&mut Sink::off(), slot, Zone::Exile, Place::Top)
            .unwrap();
    }
    g.pick(cast(spell));
    g.choose(Choice(0));
    g.choose(Choice(0));
    assert!(g.s.library(me).is_empty());
    // State-based actions are checked as a player would receive priority.
    let step = next(&mut g.s, &g.t, &mut g.x, &mut Replay);
    assert!(
        matches!(step, Step::Over(_)),
        "the fourth draw found no card"
    );
}

#[test]
fn a_game_without_the_card_counts_nothing() {
    let g = Game::with(
        &WITHOUT,
        &[(50, LAND.name), (3, DRAW_ONE.name)],
        Profile::EXACT,
    );
    assert!(!g.t.can(Capability::FirstDrawsEachTurn));
    assert!(!g.t.can(Capability::Miracle));
}
