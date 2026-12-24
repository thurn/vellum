//! A stack of tokens that deals damage and attacks is as many sources and attackers as it has tokens.

use vellum_card::Tally;

use super::*;

/// Reads how many sources of its controller's dealt damage this turn, and how many creatures
/// attacked.
pub(super) static SOURCE_COUNTER: CardDef = CardDef {
    name: "Source Counter",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
                &Effect::GainLife {
                    player: you(),
                    amount: Amount::Sum(
                        &Amount::Tally(
                            Players::You,
                            Tally::DamageSources,
                            vellum_card::Span::ThisTurn,
                        ),
                        &Amount::Tally(
                            Players::You,
                            Tally::CreaturesAttacked,
                            vellum_card::Span::ThisTurn,
                        ),
                    ),
                },
            ),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

#[test]
fn each_token_of_a_stack_is_a_source_of_damage_and_an_attacker() {
    let mut g = LargeGame::new(1);
    let a = g.attacker;
    let stack = g.put_token_stack(a, &SOLDIER, 5);

    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::AttackAll(stack));
    g.finish_attackers();
    assert_eq!(g.pass_until_end_of_combat_or_over(), None);

    let counted = |count| (g.s).counted(&g.t, count, vellum_card::Span::ThisTurn, a);
    assert_eq!(counted(Count::DamageSources), 5);
    assert_eq!(counted(Count::CreaturesAttacked), 5);
    assert!(g.s.was_damage_source(g.s.object_ref(stack)));
    g.s.check_invariants(&g.t).unwrap();
}
