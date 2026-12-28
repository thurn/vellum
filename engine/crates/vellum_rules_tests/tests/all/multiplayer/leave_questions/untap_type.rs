//! A player leaves with the permanent that has the active player choose which card type untaps
//! (CR 502.3): its question goes with it, the answers already given hold, and another player's
//! such permanent still asks.

use vellum_card::{Governed, RuleChange, When};

use super::*;

/// "Each player chooses artifact, creature, or land during their untap step. That player can
/// untap only permanents of the chosen type this step."
static MATRIX: CardDef = card(
    "Test Matrix",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::UntapOnlyChosenType(&[Types::ARTIFACT, Types::CREATURE, Types::LAND]),
            when: When::AsUsual,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &MATRIX]);
const DECK: &Decklist = &[(40, "Test Land"), (10, "Test Bear"), (5, "Test Matrix")];

/// The places in [`vellum_kernel::chosen::CARD_TYPES`].
const CREATURE: u32 = 2;
const LANDS: u32 = 6;

/// A game in which `controllers` each have a [`MATRIX`] and P1, whose untap step asks its first
/// question, has a tapped land and a tapped creature.
fn asked(controllers: &[Seat]) -> Table {
    let mut g = Table::with(&CARDS, DECK, TurnStep::End);
    for &seat in controllers {
        g.put(seat, "Test Matrix", 1, Zone::Battlefield);
    }
    for name in ["Test Land", "Test Bear"] {
        g.put(Seat::P1, name, 1, Zone::Battlefield);
        let slot = *g.s.battlefield().last().unwrap();
        g.s.board().set_tapped(slot, true);
    }
    while !matches!(g.s.pending(), Pending::UntapOfType { .. }) {
        g.decide();
        if !matches!(g.s.pending(), Pending::UntapOfType { .. }) {
            g.answer_first();
        }
    }
    g
}

fn choose(g: &mut Table, card_type: u32) {
    let d = g.decide();
    assert_eq!((d.player, d.prompt.purpose), (Seat::P1, Purpose::CardType));
    let picked = (0..d.len())
        .map(Choice::at)
        .find(|&c| d.candidates.option(c) == Some(Opt::Number(card_type.into())))
        .expect("the type is offered");
    apply(&mut g.s, &g.t, &mut g.x, &mut Replay, picked);
}

/// How many permanents P1 has tapped once their untap step is over.
fn tapped_after(g: &mut Table) -> usize {
    g.decide();
    assert_eq!(*g.s.pending(), Pending::None);
    assert_eq!(g.s.check_invariants(&g.t), Ok(()));
    let s = &g.s;
    (s.battlefield().iter())
        .filter(|&&slot| s.controller(slot) == Seat::P1 && s.object(slot).is_tapped())
        .count()
}

#[test]
fn with_the_only_such_permanent_gone_everything_untaps() {
    let mut g = asked(&[Seat::P2]);
    g.concede(Seat::P2);
    assert_eq!(tapped_after(&mut g), 0);
}

#[test]
fn an_answer_holds_when_the_next_to_ask_leaves() {
    let mut g = asked(&[Seat::P2, Seat::P3]);
    choose(&mut g, LANDS);
    g.concede(Seat::P3);
    assert_eq!(tapped_after(&mut g), 1, "the creature stays tapped");
}

#[test]
fn another_still_asks_when_one_that_was_answered_leaves() {
    let mut g = asked(&[Seat::P2, Seat::P3]);
    choose(&mut g, LANDS);
    g.concede(Seat::P2);
    choose(&mut g, CREATURE);
    assert_eq!(tapped_after(&mut g), 2, "neither is of both types");
}
