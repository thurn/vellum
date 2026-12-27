//! A player leaves while one target is being chosen for each opponent who has one.

use super::*;

/// A free sorcery: "For each opponent, destroy target creature that player controls."
static CULL: CardDef = card(
    "Test Cull",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::creature().one_for_each_opponent()])
            .effect(&destroy(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CULL_CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &WOLF, &CULL]);
const CULL_DECK: &Decklist = &[
    (30, "Test Land"),
    (10, "Test Bear"),
    (10, "Test Wolf"),
    (10, "Test Cull"),
];

/// CR 800.4a: P2 leaves before P0 has chosen a target. One target fewer can then be chosen, so
/// the question is never left open with no option.
#[test]
fn an_opponent_leaves_while_one_target_of_each_is_chosen() {
    let mut g = Table::with(&CULL_CARDS, CULL_DECK, TurnStep::PostcombatMain);
    g.put(Seat::P0, "Test Cull", 1, Zone::Hand);
    for player in [Seat::P1, Seat::P2] {
        g.put(player, "Test Bear", 1, Zone::Battlefield);
        g.put(player, "Test Wolf", 1, Zone::Battlefield);
    }
    g.reach(|p, _| matches!(p, Pending::Casting(c) if matches!(c.step, CastStep::Target { .. })));
    g.concede(Seat::P2);
    g.plays_on_without(Seat::P2);
}
