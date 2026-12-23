//! The question of a "you may draw": it says how many cards the player would draw, and is not
//! asked when that is none.

use vellum_card::prelude::{
    Ability, Amount, CardDef, Effect, Face, Filter, Players, Purpose, Types, card, draw, may,
    permanents_controlled_by, you,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Decklist, Profile};

/// "You may draw a card for each land you control."
static MAY_DRAW_FOR_LANDS: CardDef = card(
    "Test May Draw For Lands",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&may(
            you(),
            &Effect::Draw {
                player: you(),
                count: Amount::Count(&permanents_controlled_by(
                    &Players::You,
                    Filter::Types(Types::LAND),
                )),
            },
        ))])],
);

/// "You may have each opponent draw two cards."
static MAY_GIVE_TWO: CardDef = card(
    "Test May Give Two",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&may(you(), &draw(Players::EachOpponent, 2)))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &MAY_DRAW_FOR_LANDS, &MAY_GIVE_TWO]);

const DECK: &Decklist = &[
    (30, "Test Land"),
    (4, "Test May Draw For Lands"),
    (4, "Test May Give Two"),
];

/// Casts a `name` from the starting player's hand and lets it resolve up to its question.
fn resolve(g: &mut Game, name: &str) {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
}

#[test]
fn an_optional_draw_asks_with_the_number_of_cards() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    for lands in 1..=3 {
        g.give(me, "Test Land", Zone::Battlefield);
        resolve(&mut g, "Test May Draw For Lands");
        let prompt = g.current().prompt;
        assert_eq!((prompt.purpose, prompt.count), (Purpose::MayDraw, lands));
        let library = g.s.library(me).len();
        g.choose(Choice(0));
        assert_eq!(g.s.library(me).len(), library - usize::from(lands));
    }
}

#[test]
fn an_optional_draw_of_no_cards_is_not_asked() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    resolve(&mut g, "Test May Draw For Lands");
    assert!(g.s.stack().is_empty(), "the spell resolved without asking");
    assert_ne!(g.current().prompt.purpose, Purpose::MayDraw);
}

/// "Draw 2 cards?" would say that the asked player draws them.
#[test]
fn an_optional_draw_by_another_player_does_not_ask_as_ones_own() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let them = g.them;
    resolve(&mut g, "Test May Give Two");
    assert_eq!(g.current().prompt.purpose, Purpose::May);
    let library = g.s.library(them).len();
    g.choose(Choice(0));
    assert_eq!(g.s.library(them).len(), library - 2);
}
