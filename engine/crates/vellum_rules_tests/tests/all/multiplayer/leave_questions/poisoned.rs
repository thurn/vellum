//! "For each opponent who has three or more poison counters as you cast this spell": whose cards
//! are offered, and what a later change of the counters or of the table does to a chosen card.

use super::*;
use vellum_card::TargetKind;
use vellum_card::effect::build::{onto_battlefield_under, put_onto_battlefield, you};

/// A free sorcery: "For each opponent who has three or more poison counters as you cast this
/// spell, put up to one target creature card from that player's graveyard onto the battlefield
/// under your control."
static RAISE: CardDef = card(
    "Test Raise",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::Types(Types::CREATURE),
            )
            .for_each_poisoned_opponent(3)])
            .effect(&put_onto_battlefield(&onto_battlefield_under(
                target(),
                you(),
            )))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static RAISE_CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &WOLF, &RAISE]);
const RAISE_DECK: &Decklist = &[
    (30, "Test Land"),
    (10, "Test Bear"),
    (10, "Test Wolf"),
    (10, "Test Raise"),
];

/// P0 has the spell in hand. P1 and P2 have three poison counters and P3 two, and each of the
/// three has two creature cards in their graveyard.
fn dealt() -> Table {
    let mut g = Table::with(&RAISE_CARDS, RAISE_DECK, TurnStep::PostcombatMain);
    // No card here gives poison counters.
    g.t.enable_starting_player_counters();
    g.put(Seat::P0, "Test Raise", 1, Zone::Hand);
    for (player, poison) in [(Seat::P1, 3), (Seat::P2, 3), (Seat::P3, 2)] {
        g.put(player, "Test Bear", 1, Zone::Graveyard);
        g.put(player, "Test Wolf", 1, Zone::Graveyard);
        g.s.add_player_counters(player, CounterKind::Poison, poison)
            .unwrap();
    }
    g
}

/// Casts the spell and answers that it has `count` targets.
fn announce(g: &mut Table, count: u16) {
    let d =
        g.reach(|p, _| matches!(p, Pending::Casting(c) if matches!(c.step, CastStep::TargetCount)));
    assert_eq!(
        d.len(),
        3,
        "none, one or two: one for each qualifying player"
    );
    g.answer(count);
}

/// Chooses the first card offered for each of `count` targets, and returns their owners.
fn choose(g: &mut Table, count: usize) -> Vec<Seat> {
    (0..count)
        .map(|_| {
            let d = g.decide();
            assert_eq!(d.kind, DecisionKind::Target);
            let slot = d.candidates.object(Choice(0)).expect("a card");
            g.answer_first();
            g.s.object(slot).owner().expect("an owner")
        })
        .collect()
}

fn resolve(g: &mut Table) {
    while !g.s.stack().is_empty() {
        assert_eq!(g.decide().kind, DecisionKind::Priority);
        g.answer_first();
    }
}

/// CR 601.2c: at most one card is chosen from each graveyard of a player with three counters.
/// CR 608.2b: a player who loses the counters before the spell resolves has still been chosen.
#[test]
fn a_target_outlasts_its_owners_poison() {
    let mut g = dealt();
    announce(&mut g, 2);
    let mut owners = choose(&mut g, 2);
    owners.sort();
    assert_eq!(owners, [Seat::P1, Seat::P2]);
    g.s.remove_player_counters(Seat::P1, CounterKind::Poison, 3);
    resolve(&mut g);
    assert_eq!(g.controls(Seat::P0), 2);
}

/// CR 608.2b: a card that left its graveyard is an illegal target, and the other still moves.
#[test]
fn a_poisoned_opponents_card_that_left_is_not_put_onto_the_battlefield() {
    let mut g = dealt();
    announce(&mut g, 2);
    choose(&mut g, 2);
    let gone = g.s.stack()[0].targets.as_slice()[0].as_object().unwrap();
    g.s.board().place(gone.slot, Zone::Exile).unwrap();
    resolve(&mut g);
    assert_eq!(g.controls(Seat::P0), 1);
}

/// CR 601.2c: the caster may announce no targets, as the card says up to one for each player.
#[test]
fn no_card_of_a_poisoned_opponent_need_be_chosen() {
    let mut g = dealt();
    announce(&mut g, 0);
    resolve(&mut g);
    assert_eq!(g.controls(Seat::P0), 0);
}

/// CR 800.4a: a qualifying player leaves while the targets are chosen, and their cards with them.
#[test]
fn a_poisoned_opponent_leaves_while_the_cards_are_chosen() {
    let mut g = dealt();
    announce(&mut g, 2);
    g.concede(Seat::P2);
    g.plays_on_without(Seat::P2);
}
