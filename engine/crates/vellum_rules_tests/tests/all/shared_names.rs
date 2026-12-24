//! `Filter::SharesNameWithAnother` ([CR 201.2a]): another permanent the inner filter accepts, no
//! name for a face-down one, and a stack of identical tokens, whose members share a name.
//!
//! [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a

use vellum_card::{CardDef, Face, Filter, ManaCost, Players, Types, Words};
use vellum_kernel::filter::Evaluate;

use super::LAND;
use super::cast::Game;
use super::stacks::{WHITE_TOKEN_SOURCE, large_game, put_token_stack_on_battlefield};
use crate::facade::card::FaceIx;
use crate::facade::continuous::layers;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Profile, Seat};

static BEAR: CardDef = vellum_card::prelude::card(
    "Test Named Bear",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR]);
const DECK: &Decklist = &[(30, LAND.name), (4, BEAR.name)];

static YOURS: Filter = Filter::Whose(&Players::You);
const LIKE_ANOTHER_OF_YOURS: Filter = Filter::SharesNameWithAnother(&YOURS);

#[test]
fn only_another_permanent_the_inner_filter_accepts_shares_the_name() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.main(me);
    let passes = |g: &mut Game, slot| {
        g.current();
        LIKE_ANOTHER_OF_YOURS.matches(&g.s, &g.t, slot, me, &Words::NONE)
    };
    let first = g.give(me, BEAR.name, Zone::Battlefield);
    let theirs = g.give(them, BEAR.name, Zone::Battlefield);
    // Mine shares its name with theirs alone, which isn't one I control.
    assert!(!passes(&mut g, first));
    assert!(passes(&mut g, theirs));
    let second = g.give(me, BEAR.name, Zone::Battlefield);
    assert!(passes(&mut g, first));
    assert!(passes(&mut g, second));
    // A face-down permanent has no name, and neither does another face-down one.
    g.s.board().set_face(first, FaceIx::DOWN);
    assert!(!passes(&mut g, first));
    assert!(!passes(&mut g, second));
    g.s.board().set_face(second, FaceIx::DOWN);
    assert!(!passes(&mut g, first));
}

#[test]
fn each_token_of_a_stack_shares_its_name_with_the_others() {
    for (count, shares) in [(1, false), (2, true)] {
        let (t, mut s) = large_game();
        let me = Seat::P0;
        let token = put_token_stack_on_battlefield(&t, &mut s, me, &WHITE_TOKEN_SOURCE, count);
        layers::refresh(&mut s, &t, &mut Sink::default()).unwrap();
        let passes = LIKE_ANOTHER_OF_YOURS.matches(&s, &t, token, me, &Words::NONE);
        assert_eq!(passes, shares, "{count} tokens");
    }
}
