//! "Whenever this creature is dealt 3 or more damage" on a stack of tokens that blocks: each token
//! counts only the damage dealt to it, and a token dealt none of it does not trigger.

use super::*;

const HURT: &[Ability] = &[
    Ability::triggered(&Trigger::is_dealt_at_least(Subject::This, 3)).effect(&gain_life(you(), 10)),
];

pub(super) static FRAIL: CardDef = CardDef {
    name: "Frail Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(1),
        has_mana_cost: true,
        abilities: HURT,
        ..Face::EMPTY
    }],
    tokens: &[],
};

pub(super) static STURDY: CardDef = CardDef {
    name: "Sturdy Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(3),
        has_mana_cost: true,
        abilities: HURT,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// The defending player's life after a stack of `count` tokens blocks `attacker`.
fn life_after(attacker: &str, blockers: &'static CardDef, count: u64) -> i64 {
    let mut g = LargeGame::new(21);
    let (a, defender) = (g.attacker, g.defender());
    let attacking = g.put_card(a, attacker);
    let blocking = g.put_token_stack(defender, blockers, count);
    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::attack(attacking));
    g.finish_attackers();
    loop {
        match g.step() {
            Step::Decide(d) if d.kind == DecisionKind::Blocker => break,
            Step::Decide(d) if d.kind == DecisionKind::Priority => {
                apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
            }
            other => panic!("unexpected step before blockers: {other:?}"),
        }
    }
    let blocker = g.s.permanent_at(blocking).unwrap();
    let attacker = g.s.permanent_at(attacking).unwrap();
    g.s.declare_blocker(blocker);
    g.s.block(blocker, attacker).unwrap();
    assert!(g.pass_until_end_of_combat_or_over().is_none());
    vellum_kernel::Number::to_i64(g.s.player(defender).life())
}

#[test]
fn each_token_of_a_stack_counts_only_the_damage_dealt_to_it() {
    // A 5/5 with trample deals 1 damage to each of three 0/1 tokens and 2 to the player: the
    // 3 damage in all was not dealt to any one of them.
    assert_eq!(life_after("Beast", &FRAIL, 3), 18);
    // A 10/10 with trample deals 3 damage to each of two 0/3 tokens and 4 to the player.
    assert_eq!(life_after("Colossus", &STURDY, 2), 20 - 4 + 20);
    // A 5/5 with trample deals all its damage to one of them. The other was dealt none.
    assert_eq!(life_after("Beast", &STURDY, 2), 20 + 10);
}
