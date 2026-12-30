//! Space sculptor with several opponents: who assigns when (see CR 704.5u, see CR 101.4), and what
//! happens as a player leaves.

use super::*;
use vellum_card::effect::build::{create_tokens, each_player};
use vellum_card::{Keywords, Purpose, Sector};

pub(super) static SCULPTOR: CardDef = vellum_card::card(
    "Test Sculptor",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .keywords(Keywords::SPACE_SCULPTOR)],
);

static RALLY_ALL: Effect = for_each_player(each_player(), &create_tokens(that_player(), &HUMAN, 2));
/// "{0}: Each player creates two Humans."
static RALLY: Ability = Ability::activated(Cost::NONE).effect(&RALLY_ALL);

pub(super) static HORN: CardDef = vellum_card::card(
    "Test Horn",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[RALLY])],
)
.creating(&[&HUMAN]);

const SCULPTED_DECK: &Decklist = &[
    (30, "Test Land"),
    (4, "Test Bear"),
    (2, "Test Sculptor"),
    (1, "Test Horn"),
];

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

/// Tokens that enter together for every player wait for no priority: each player assigns both of
/// their own, those without a sculptor first.
#[test]
fn tokens_that_enter_together_are_assigned_player_by_player() {
    let mut g = pod_with(SCULPTED_DECK, 4, Seat::P1);
    g.put(Seat::P2, "Test Sculptor");
    let horn = g.put(Seat::P1, "Test Horn");
    g.resolve(horn, &RALLY, None);
    let mut asked = Vec::new();
    loop {
        let d = g.decide();
        if d.prompt.purpose != Purpose::Sector {
            assert_eq!(d.kind, DecisionKind::Priority);
            break;
        }
        asked.push(d.player);
        let sector = (asked.len() % 2) as u16;
        g.pick(&d, Opt::Number(sector.into()));
    }
    let pairs = [Seat::P1, Seat::P3, Seat::P0, Seat::P2].map(|seat| [seat; 2]);
    assert_eq!(asked, pairs.concat());
}

/// The sectors end as the only player with a sculptor leaves the game with it, and stay while
/// another player still has one.
#[test]
fn sectors_end_when_the_last_player_with_a_sculptor_leaves() {
    let mut g = pod_with(SCULPTED_DECK, 4, Seat::P0);
    for seat in [Seat::P1, Seat::P2] {
        g.put(seat, "Test Sculptor");
    }
    let bear = g.put(Seat::P3, "Test Bear");
    let d = g.decide();
    assert_eq!((d.player, d.prompt.purpose), (Seat::P3, Purpose::Sector));
    g.pick(&d, Opt::Number(2));
    for (leaver, left) in [(Seat::P1, Some(Sector::Gamma)), (Seat::P2, None)] {
        g.decide();
        crate::facade::concede(&mut g.s, &g.t, &mut g.x, leaver);
        assert_eq!(g.decide().kind, DecisionKind::Priority);
        assert_eq!(g.s.sector_of(bear), left);
    }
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
