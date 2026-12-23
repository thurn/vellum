//! "The number of cards you own in exile" as a power ([CR 604.3]): "Characteristic-defining
//! abilities function in all zones." It is read of the controller of a permanent and of the owner
//! of a card elsewhere, and a token in exile is not a card ([CR 111.6]): "A token isn't a card".
//!
//! [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
//! [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043

use vellum_card::phrases::power_is;
use vellum_card::prelude::{
    Ability, Amount, CardDef, Face, Filter, LayerSpec, Objects, Players, Types, Zone as CardZone,
    card,
};
use vellum_kernel::event::Sink;
use vellum_kernel::zone::Place;

use super::LAND;
use super::cast::Game;
use crate::facade::ids::{Slot, SlotId as _};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Profile};

static WANDERER: CardDef = card(
    "Test Wanderer",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(0, 4)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&Objects::All {
                zone: CardZone::Exile,
                filter: Filter::Owned(&Players::You),
            }))],
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &WANDERER]);
const DECK: &Decklist = &[(36, "Test Land"), (4, "Test Wanderer")];

fn power(g: &mut Game, slot: Slot) -> i32 {
    g.current();
    i32::from(g.s.power(&g.t, slot))
}

fn exile(g: &mut Game, slot: Slot) {
    (g.s.move_object(&mut Sink::off(), slot, Zone::Exile, Place::Top)).unwrap();
}

/// The power follows cards into exile and out of it, and a card in hand reads its owner's.
#[test]
fn a_power_follows_the_cards_you_own_in_exile() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let mine = g.give(me, "Test Wanderer", Zone::Battlefield);
    let in_hand = g.give(me, "Test Wanderer", Zone::Hand);
    let theirs = g.give(them, "Test Wanderer", Zone::Battlefield);
    assert_eq!(power(&mut g, mine), 0);
    let lands = [(); 3].map(|()| g.give(me, "Test Land", Zone::Hand));
    for land in lands {
        exile(&mut g, land);
    }
    assert_eq!((power(&mut g, mine), power(&mut g, in_hand)), (3, 3));
    assert_eq!(power(&mut g, theirs), 0);
    (g.s.move_object(&mut Sink::off(), lands[0], Zone::Hand, Place::Top)).unwrap();
    assert_eq!((power(&mut g, mine), power(&mut g, in_hand)), (2, 2));
}

/// "You" is whoever controls the permanent now, not its owner.
#[test]
fn a_power_counts_the_controllers_cards_in_exile() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let mine = g.give(me, "Test Wanderer", Zone::Battlefield);
    let land = g.give(me, "Test Land", Zone::Hand);
    exile(&mut g, land);
    assert_eq!(power(&mut g, mine), 1);
    g.s.board().set_controller(mine, them);
    assert_eq!(power(&mut g, mine), 0);
}

/// A token in exile, in the moment before it ceases to exist, is no card.
#[test]
fn a_token_in_exile_is_not_counted() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let land = g.give(me, "Test Land", Zone::Hand);
    exile(&mut g, land);
    let what = g.s.copiable(land);
    let token = Slot::pool()
        .find(|&slot| g.s.object(slot).zone() == Zone::Nowhere)
        .unwrap();
    g.s.make_token(&g.t, token, me, what).unwrap();
    exile(&mut g, token);
    assert_eq!(g.s.cards_owned_in_exile(Some(me)), 1);
    assert_eq!(g.s.cards_owned_in_exile(None), 0);
}
