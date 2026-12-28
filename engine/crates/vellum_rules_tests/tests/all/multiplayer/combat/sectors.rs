//! Space sculptor with several opponents: who assigns when (see CR 704.5u, see CR 101.4), and what
//! happens as a player leaves.

use super::*;
use vellum_card::{Keywords, Purpose};

pub(super) static SCULPTOR: CardDef = vellum_card::card(
    "Test Sculptor",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .keywords(Keywords::SPACE_SCULPTOR)],
);

const SCULPTED_DECK: &Decklist = &[(30, "Test Land"), (4, "Test Bear"), (2, "Test Sculptor")];

/// Those without a sculptor choose first, in turn order, and then those with one.
#[test]
fn players_without_a_sculptor_assign_first_in_turn_order() {
    let mut g = pod_with(SCULPTED_DECK, 6, Seat::P2);
    for seat in [Seat::P2, Seat::P4] {
        g.put(seat, "Test Sculptor");
    }
    for seat in &Seat::ALL[..6] {
        g.put(*seat, "Test Bear");
    }
    let mut asked = Vec::new();
    loop {
        let d = g.decide();
        if d.prompt.purpose != Purpose::Sector {
            break;
        }
        assert_eq!(g.s.controller(d.about.sole().unwrap()), d.player);
        asked.push(d.player);
        g.pick(&d, Opt::Number(0));
    }
    let expected = [Seat::P3, Seat::P5, Seat::P0, Seat::P1, Seat::P2, Seat::P4];
    assert_eq!(asked, expected);
}

/// The player asked leaves the game with their creatures, and the next one is asked.
#[test]
fn the_next_player_assigns_when_the_one_asked_leaves() {
    let mut g = pod_with(SCULPTED_DECK, 4, Seat::P0);
    g.put(Seat::P0, "Test Sculptor");
    g.put(Seat::P1, "Test Bear");
    g.put(Seat::P2, "Test Bear");
    assert_eq!(g.decide().player, Seat::P1);
    crate::facade::concede(&mut g.s, &g.t, &mut g.x, Seat::P1);
    let d = g.decide();
    assert_eq!((d.player, d.prompt.purpose), (Seat::P2, Purpose::Sector));
}
