//! An effect on the next time "that creature" would deal damage
//! ([`vellum_card::Rewrite::MultiplyNext`]) where a stack of identical tokens attacks: each token
//! triggers for itself, so each is changed once.

use vellum_card::effect::build::{multiply_next_combat_damage, that_card};

use super::*;

/// "Whenever a creature attacks, the next time that creature would deal combat damage this turn, it
/// deals double that damage instead."
static FURY: CardDef = vellum_card::definition::card(
    "Test Fury",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::of(
            TriggerEvent::Attacks,
            Subject::A(Filter::Types(Types::CREATURE)),
        ))
        .effect(&multiply_next_combat_damage(that_card(), 2))])],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &SOLDIER, &FURY]);
const CARDS_DECK: &Decklist = &[(56, "Plains"), (4, "Test Fury")];

#[test]
fn each_attacking_token_of_a_stack_deals_double_damage_once() {
    let mut g = LargeGame::with(&CARDS, CARDS_DECK, 1);
    let (a, defender) = (g.attacker, g.defender());
    g.put_card(a, FURY.name);
    let stack = g.put_token_stack(a, &SOLDIER, 3);
    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::AttackAll(stack));
    g.finish_attackers();
    assert_eq!(g.pass_until_end_of_combat_or_over(), None);
    assert_eq!(g.s.player(defender).life(), 14);
}
