//! A throw that pauses on an optional instruction after the landing.

use vellum_card::Part;
use vellum_card::prelude::*;
use vellum_card::throw::Release;

use super::LAND;
use super::cast::Game;
use crate::facade::card::ObjectAbility;
use crate::facade::chance::{Chance, Random};
use crate::facade::{CardTable, DecisionKind, Opt, Profile, Scratch};

static THROWER: CardDef = card(
    "Test Thrower",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::activated(Cost::NONE).effect(&Effect::Throw(&Throw {
                onto: Filter::Any,
                hit: &[may(you(), &destroy(those()))],
            })),
        ])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &THROWER]);
const DECK: &[(u8, &str)] = &[(30, LAND.name), (1, THROWER.name)];

// The release lands on the left card of a two-card mat.
const LEFT: Release = Release {
    x: -3650,
    y: 7500,
    vx: 0,
    vy: -500,
    yaw: 0,
};

fn game(throws: &[Release]) -> Game {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    game.x = Scratch::recording();
    game.x
        .events
        .set_chance(Some(Chance::default().with_throws(throws)));
    game
}

fn activate(game: &mut Game) {
    let slot = game.give(game.me, THROWER.name, Zone::Battlefield);
    game.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    });
    game.pass_both();
}

#[test]
fn a_pause_keeps_the_landing_and_does_not_take_a_second_throw() {
    let mut game = game(&[LEFT, Release::default()]);
    let first = game.give(game.them, LAND.name, Zone::Battlefield);
    let second = game.give(game.them, LAND.name, Zone::Battlefield);
    activate(&mut game);
    game.pick(Opt::Player(game.them));
    assert_eq!(
        game.current().len(),
        2,
        "identical lands occupy distinct cells"
    );
    game.pick_object(second);
    assert_eq!(game.current().prompt.part, Part::Aim);
    game.pick(Opt::Number(0));
    assert_eq!(game.current().kind, DecisionKind::YesNo);
    game.pick(Opt::Yes);
    assert_eq!(game.s.object(first).zone(), Zone::Graveyard);
    assert_eq!(game.s.object(second).zone(), Zone::Battlefield);
    let recorded = game.x.events.chance.as_deref().unwrap().happened();
    assert_eq!(
        recorded
            .iter()
            .filter(|r| matches!(r, Random::Throw { .. }))
            .count(),
        1
    );
}

#[test]
fn the_source_alone_offers_no_mat() {
    let mut game = game(&[LEFT]);
    activate(&mut game);
    assert_eq!(game.current().kind, DecisionKind::Priority);
    assert!(
        game.x
            .events
            .chance
            .as_deref()
            .unwrap()
            .happened()
            .iter()
            .all(|r| !matches!(r, Random::Throw { .. }))
    );
}

#[test]
fn a_single_card_mat_is_visible_when_the_pick_is_automatic() {
    let mut game = game(&[LEFT]);
    let only = game.give(game.them, LAND.name, Zone::Battlefield);
    activate(&mut game);
    game.pick(Opt::Player(game.them));
    let aim = game.current();
    assert_eq!(aim.prompt.part, Part::Aim);
    assert_eq!(aim.about.sole(), Some(only));
}

#[test]
fn identical_tokens_created_together_occupy_distinct_cells() {
    use super::stacks::{large_game_of, refresh_and_decide};
    use vellum_kernel::event::Sink;
    use vellum_rules::zones::tokens;

    let (t, mut s) = large_game_of(&CARDS, DECK);
    let player = refresh_and_decide(&t, &mut s).player;
    let mut sink = Sink::off();
    let mut game = vellum_rules::game::Game::new(&mut s, &t, &mut sink);
    let lands = tokens::create(
        &mut game,
        player,
        tokens::predefined(&t, &LAND),
        2,
        tokens::TokenEntry::default(),
    )
    .unwrap();
    assert_eq!(vellum_rules::actions::throw::mat(&s, &t, lands).len(), 2);
}
