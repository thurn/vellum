//! A player leaves around the return of cards exiled until a permanent left the battlefield,
//! which choose something as they enter (CR 610.3, CR 614.12a).

use vellum_kernel::memos::{Link, Memo};

use super::*;

static JAIL_CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &GROVE]);
const JAIL_DECK: &Decklist = &[(40, "Test Land"), (10, "Test Bear"), (10, "Test Grove")];

/// P3 has a creature until whose leaving a land of each of `owners`, which asks for a color as it
/// enters, is exiled.
fn jail(owners: &[Seat]) -> Table {
    let mut g = Table::with(&JAIL_CARDS, JAIL_DECK, TurnStep::PostcombatMain);
    g.put(Seat::P3, "Test Bear", 1, Zone::Battlefield);
    let jailer = *g.s.battlefield().last().unwrap();
    let until = Memo::ExiledUntil(Link::to(g.s.object_ref(jailer)));
    for &owner in owners {
        g.put(owner, "Test Grove", 1, Zone::Exile);
        let exiled = g.s.zone(ZoneKey::Of(owner, Zone::Exile)).sole().unwrap();
        g.s.board().remember(exiled, until).unwrap();
    }
    g
}

fn asked(g: &mut Table) -> Seat {
    let d = g.decide();
    assert!(matches!(g.s.pending(), Pending::Returning(_)), "{d:?}");
    d.player
}

/// The permanent leaves with its owner, and the owner of the exiled card is asked.
#[test]
fn a_card_that_returns_as_a_player_leaves_asks_its_owner() {
    let mut g = jail(&[Seat::P1]);
    g.concede(Seat::P3);
    assert_eq!(asked(&mut g), Seat::P1);
    g.answer_first();
    assert_eq!(g.controls(Seat::P1), 1);
    g.plays_on_without(Seat::P3);
}

/// The only player asked leaves with their card, so nobody is asked, and the game goes on.
#[test]
fn the_player_asked_leaves_with_the_card_that_returns() {
    let mut g = jail(&[Seat::P1]);
    g.concede(Seat::P3);
    assert_eq!(asked(&mut g), Seat::P1);
    g.concede(Seat::P1);
    assert!(!matches!(g.s.pending(), Pending::Returning(_)));
    g.plays_on_without(Seat::P1);
}

/// A player who has answered leaves, and the next one's card still returns with their own answer.
#[test]
fn another_player_leaves_while_the_next_is_asked() {
    let mut g = jail(&[Seat::P0, Seat::P1]);
    g.concede(Seat::P3);
    assert_eq!(asked(&mut g), Seat::P0);
    g.answer_first();
    assert_eq!(asked(&mut g), Seat::P1);
    g.concede(Seat::P0);
    assert_eq!(asked(&mut g), Seat::P1);
    g.answer_first();
    assert_eq!(g.controls(Seat::P1), 1);
    g.plays_on_without(Seat::P0);
}
