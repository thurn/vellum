//! "Reorder your graveyard as you choose" ([`PlayersEffect::ReorderGraveyard`]): the player picks
//! the lowest card first, and may stop at any card with the rest left as they were.
//!
//! [`PlayersEffect::ReorderGraveyard`]: vellum_card::PlayersEffect::ReorderGraveyard

use vellum_card::prelude::{
    Ability, CardDef, Effect, Face, ManaCost, Types, card, reorder_graveyard, you,
};
use vellum_kernel::format::Format;

use super::cast::{Game, cast};
use super::{LAND, Other as _, begin};
use crate::facade::card::Purpose;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, GameTable, Opt, Profile, Scratch, State};

static REORDER: CardDef = card(
    "Test Reorder",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::Keyword(&reorder_graveyard(you())))])],
);
static FIRST: CardDef = plain("Test First");
static SECOND: CardDef = plain("Test Second");
static THIRD: CardDef = plain("Test Third");

const fn plain(name: &'static str) -> CardDef {
    card(name, &[const { Face::EMPTY.types(Types::ARTIFACT) }])
}

static CARDS: CardTable = CardTable::new(&[&LAND, &REORDER, &FIRST, &SECOND, &THIRD]);
const DECK: &Decklist = &[
    (40, LAND.name),
    (4, REORDER.name),
    (4, FIRST.name),
    (4, SECOND.name),
    (4, THIRD.name),
];

/// A game whose active player has `cards` in their graveyard, the first lowest, and has the spell
/// resolving. Returns the spell last.
fn reordering<const N: usize>(cards: [&str; N]) -> (Game, [Slot; N], Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let cards = cards.map(|name| g.give(me, name, Zone::Graveyard));
    let spell = g.give(me, REORDER.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    (g, cards, spell)
}

#[test]
fn the_card_picked_goes_lowest_and_the_rest_keep_their_order() {
    let (mut g, [first, second, third], spell) = reordering([FIRST.name, SECOND.name, THIRD.name]);
    let before = [first, second, third].map(|slot| g.s.object_ref(slot));
    let question = g.current();
    assert_eq!(question.prompt.purpose, Purpose::PileOrder);
    assert_eq!(
        (question.player, question.kind),
        (g.me, DecisionKind::ChooseUpTo)
    );
    g.pick(Opt::Object(third));
    g.pick(Opt::Done);
    // The spell isn't in the graveyard while it resolves, so it ends on top.
    assert_eq!(g.s.graveyard(g.me), [third, first, second, spell]);
    assert!(
        before.into_iter().all(|card| g.s.is_current(card)),
        "no card is a new object"
    );
}

#[test]
fn every_order_can_be_chosen_and_the_last_card_asks_nothing() {
    let (mut g, [first, second, third], spell) = reordering([FIRST.name, SECOND.name, THIRD.name]);
    g.pick(Opt::Object(third));
    g.pick(Opt::Object(second));
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(g.s.graveyard(g.me), [third, second, first, spell]);
}

#[test]
fn a_player_who_wants_no_change_answers_once() {
    let (mut g, [first, second, third], spell) = reordering([FIRST.name, SECOND.name, THIRD.name]);
    g.pick(Opt::Done);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(g.s.graveyard(g.me), [first, second, third, spell]);
}

#[test]
fn fewer_than_two_cards_ask_nothing() {
    let (mut g, [], spell) = reordering([]);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(g.s.graveyard(g.me), [spell]);
    let (mut g, [first], spell) = reordering([FIRST.name]);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(g.s.graveyard(g.me), [first, spell]);
}

/// Where the players share one graveyard, its cards have no owner and the spell's controller
/// orders them.
#[test]
fn a_shared_graveyard_is_ordered_by_the_spells_controller() {
    let t = GameTable::new(Format::SHARED_DECK, &CARDS, [DECK, &[]]).unwrap();
    let mut s = State::new(&t, 5, Profile::EXACT).unwrap();
    begin(&t, &mut s);
    let me = s.turn().starting_player();
    let mut g = Game {
        t,
        s,
        x: Scratch::new(),
        me,
        them: me.other(),
    };
    g.main(me);
    let [first, second] = [FIRST.name, SECOND.name].map(|name| g.give(me, name, Zone::Graveyard));
    let spell = *(g.s.library(me).iter())
        .find(|&&slot| g.s.definition_name(&g.t, slot) == REORDER.name)
        .unwrap();
    g.s.claim(spell, me);
    g.s.board().place(spell, Zone::Hand).unwrap();
    g.pick(cast(spell));
    g.pass_both();
    assert_eq!(g.current().player, me);
    g.pick(Opt::Object(second));
    assert_eq!(g.s.graveyard(me), [second, first, spell]);
}
