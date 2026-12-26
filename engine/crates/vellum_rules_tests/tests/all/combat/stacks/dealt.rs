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

/// "Whenever a creature dealt damage by this creature this turn dies, you gain 10 life."
pub(super) static HUNTER: CardDef = CardDef {
    name: "Hunter Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(5),
        toughness: Some(5),
        has_mana_cost: true,
        abilities: &[Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::DealtDamageByThisThisTurn,
            ])),
        ))
        .effect(&gain_life(you(), 10))],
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
    block_with(&mut g, attacking, blocking);
    vellum_kernel::Number::to_i64(g.s.player(defender).life())
}

/// Plays the combat in which the stack `blocking` blocks `attacking`.
fn block_with(g: &mut LargeGame, attacking: LargeSlot, blocking: LargeSlot) {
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
}

/// The dealer kills one of the two tokens. The other was dealt no damage, so it is no "creature
/// dealt damage by this creature" when something else kills it later in the turn.
#[test]
fn a_token_dealt_none_of_the_damage_does_not_remember_its_source() {
    let mut g = LargeGame::new(21);
    let (a, defender) = (g.attacker, g.defender());
    let attacking = g.put_token_stack(a, &HUNTER, 1);
    let blocking = g.put_token_stack(defender, &STURDY, 2);
    block_with(&mut g, attacking, blocking);
    assert_eq!(g.s.multiplicity(blocking), 1);
    // The token that died was dealt the damage.
    assert_eq!(vellum_kernel::Number::to_i64(g.s.player(a).life()), 30);
    let dealer = g.s.object_ref(attacking);
    let damaged = g.s.linked(vellum_kernel::state::LinkKind::Damaged, dealer);
    assert!(!damaged.contains(blocking));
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
