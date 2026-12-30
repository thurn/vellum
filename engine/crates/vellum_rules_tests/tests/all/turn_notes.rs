//! "Note the mana value of each card as it's put into exile. [This]'s power is equal to the greatest
//! number noted for it this turn." ([`vellum_card::Amount::GreatestExiledThisTurn`]), with
//! test-only cards.

use vellum_card::phrases::power_is;
use vellum_card::prelude::{
    Ability, Amount, CardDef, Comparison, Condition, Face, LayerSpec, Modification, Objects,
    Players, Span, Tally, Types, card, creature, mana, permanents,
};

use super::LAND;
use super::cast::Game;
use crate::facade::bitboard::Bitboard;
use crate::facade::ids::{Slot, SlotId as _};
use crate::facade::replacement::event::{self, Entry, Reason};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Profile};

static WATCHER: CardDef = card(
    "Test Watcher",
    &[Face::EMPTY
        .cost(mana("{4}"))
        .types(Types::CREATURE)
        .power_toughness(0, 5)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::GreatestExiledThisTurn(Objects::This))],
        })])],
);
static TWO: CardDef = card(
    "Test Two",
    &[Face::EMPTY.cost(mana("{2}")).types(Types::ARTIFACT)],
);
static FIVE: CardDef = card(
    "Test Five",
    &[Face::EMPTY.cost(mana("{5}")).types(Types::ARTIFACT)],
);
/// "Creatures lose all abilities."
static HUSH: CardDef = card(
    "Test Hush",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(creature()),
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })])],
);

/// "Creatures get +1/+0 as long as a card was put into exile this turn."
static RALLY: CardDef = card(
    "Test Rally",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(creature()),
            condition: Some(Condition::Compare(
                Amount::Tally(
                    Players::EachPlayer,
                    Tally::CardsPutIntoExile,
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(1, 0)],
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &WATCHER, &TWO, &FIVE, &HUSH, &RALLY]);
const DECK: &Decklist = &[
    (24, "Test Land"),
    (4, "Test Watcher"),
    (4, "Test Two"),
    (4, "Test Five"),
    (4, "Test Hush"),
    (4, "Test Rally"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn power(g: &mut Game, slot: Slot) -> i32 {
    g.current();
    i32::from(g.s.power(&g.t, slot))
}

fn moves(g: &mut Game, slots: &[Slot], to: Zone) {
    g.current();
    let batch = slots.iter().copied().collect::<Bitboard>();
    let events = &mut g.x.events;
    event::move_batch(
        &mut g.s,
        &g.t,
        events,
        batch,
        to,
        Reason::Exile,
        Entry::default(),
    )
    .unwrap();
}

/// Of cards exiled together the greatest counts, whoever owns them, for each permanent that
/// watches. One off the battlefield has power 0, and so has one that enters later in the turn.
#[test]
fn each_permanent_notes_the_cards_exiled_while_it_is_there() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = g.give(me, "Test Watcher", Zone::Battlefield);
    let theirs = g.give(them, "Test Watcher", Zone::Battlefield);
    let in_hand = g.give(me, "Test Watcher", Zone::Hand);
    let two = g.give(me, "Test Two", Zone::Hand);
    let five = g.give(them, "Test Five", Zone::Graveyard);
    moves(&mut g, &[two, five], Zone::Exile);
    assert_eq!((power(&mut g, mine), power(&mut g, theirs)), (5, 5));
    assert_eq!(power(&mut g, in_hand), 0);
    moves(&mut g, &[in_hand], Zone::Battlefield);
    assert_eq!(power(&mut g, in_hand), 0);
    let later = g.give(me, "Test Two", Zone::Hand);
    moves(&mut g, &[later], Zone::Exile);
    assert_eq!((power(&mut g, mine), power(&mut g, in_hand)), (5, 2));
}

/// "An object that moves from one zone to another becomes a new object with no memory of, or relation
/// to, its previous existence." (see CR 400.7) So a permanent that was exiled and returned has lost
/// what it had noted, and never noted its own card.
#[test]
fn a_permanent_that_left_and_returned_has_noted_nothing() {
    let mut g = game();
    let me = g.me;
    let watcher = g.give(me, "Test Watcher", Zone::Battlefield);
    let five = g.give(me, "Test Five", Zone::Hand);
    moves(&mut g, &[five], Zone::Exile);
    assert_eq!(power(&mut g, watcher), 5);
    moves(&mut g, &[watcher], Zone::Exile);
    moves(&mut g, &[watcher], Zone::Battlefield);
    assert_eq!(power(&mut g, watcher), 0);
}

/// The note stays with the permanent as another player gains control of it, and the next turn begins
/// without one.
#[test]
fn a_note_outlasts_a_change_of_control_and_ends_with_the_turn() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let watcher = g.give(me, "Test Watcher", Zone::Battlefield);
    let five = g.give(me, "Test Five", Zone::Hand);
    moves(&mut g, &[five], Zone::Exile);
    g.s.board().set_controller(watcher, them);
    assert_eq!(power(&mut g, watcher), 5);
    g.s.begin_turn(&g.t).unwrap();
    assert_eq!(power(&mut g, watcher), 0);
}

/// A token exiled from the battlefield is no card (see CR 111.6), a card put into a graveyard is not
/// put into exile, and a permanent notes nothing while it has lost its abilities.
#[test]
fn what_is_no_card_put_into_exile_is_not_noted() {
    let mut g = game();
    let me = g.me;
    let watcher = g.give(me, "Test Watcher", Zone::Battlefield);
    let model = g.give(me, "Test Five", Zone::Hand);
    let what = g.s.copiable(model);
    let token = Slot::pool()
        .find(|&slot| g.s.object(slot).zone() == Zone::Nowhere)
        .unwrap();
    g.s.make_token(&g.t, token, me, what).unwrap();
    moves(&mut g, &[token], Zone::Exile);
    assert_eq!(power(&mut g, watcher), 0);
    moves(&mut g, &[model], Zone::Graveyard);
    assert_eq!(power(&mut g, watcher), 0);
    let hush = g.give(me, "Test Hush", Zone::Battlefield);
    moves(&mut g, &[model], Zone::Exile);
    moves(&mut g, &[hush], Zone::Graveyard);
    assert_eq!(power(&mut g, watcher), 0);
}

/// A card exiled face down "has no characteristics" there (see CR 406.3), so it has no mana value to
/// note.
#[test]
fn a_card_exiled_face_down_is_not_noted() {
    let mut g = game();
    let me = g.me;
    let watcher = g.give(me, "Test Watcher", Zone::Battlefield);
    let five = g.give(me, "Test Five", Zone::Hand);
    let two = g.give(me, "Test Two", Zone::Hand);
    g.current();
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    let hidden = Bitboard::single(five);
    crate::facade::zones::exile_face_down_by(&mut game, me, hidden, Reason::Exile).unwrap();
    assert_eq!(g.s.object(five).zone(), Zone::Exile);
    assert_eq!(power(&mut g, watcher), 0);
    moves(&mut g, &[two], Zone::Exile);
    assert_eq!(power(&mut g, watcher), 2);
}

/// A count of the cards exiled this turn, which a static ability reads, changes as the same cards
/// are noted. Which permanents have the ability to note them was settled before.
#[test]
fn a_note_is_made_beside_a_count_that_the_layers_read() {
    let mut g = game();
    let me = g.me;
    let watcher = g.give(me, "Test Watcher", Zone::Battlefield);
    g.give(me, "Test Rally", Zone::Battlefield);
    let five = g.give(me, "Test Five", Zone::Hand);
    let two = g.give(me, "Test Two", Zone::Hand);
    moves(&mut g, &[two], Zone::Exile);
    assert_eq!(power(&mut g, watcher), 3);
    let hush = g.give(me, "Test Hush", Zone::Battlefield);
    moves(&mut g, &[five], Zone::Exile);
    moves(&mut g, &[hush], Zone::Graveyard);
    assert_eq!(power(&mut g, watcher), 3, "noted 2 alone, and +1/+0");
}
