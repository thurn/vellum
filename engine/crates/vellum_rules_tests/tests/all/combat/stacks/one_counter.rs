//! "If a source would deal damage to you, prevent that damage and put a charge counter on this
//! enchantment" with a stack of tokens: each token is a source, so each puts a counter
//! (CR 615.5).

use super::*;
use vellum_card::CounterKind;

pub(super) static HALO: CardDef = CardDef {
    name: "Single Halo",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::replacing(
            &Replacement::prevents_damage_for_a_counter(Players::You, CounterKind::Charge),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

#[test]
fn each_token_of_a_stack_puts_a_counter() {
    let mut g = LargeGame::new(21);
    let (attacker, defender) = (g.attacker, g.defender());
    let halo = g.put_card(defender, HALO.name);
    let stack = g.put_token_stack(attacker, &KNIGHT_TOKEN, 1_000);
    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::AttackAll(stack));
    g.finish_attackers();
    assert_eq!(g.pass_until_end_of_combat_or_over(), None);
    assert_eq!(g.s.player(defender).life(), 20);
    assert_eq!(g.s.counters_of(halo, CounterKind::Charge), 1_000);
}
