//! Copies created blocking a stack of attacking tokens: each token of the stack is a creature, so
//! each copy blocks one of them (see CR 509.4).

use super::*;
use vellum_card::effect::build::{create_copies_blocking, permanents};

static MIRROR: CardDef = vellum_card::card(
    "Test Mirror",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::activated(Cost::NONE).effect(&create_copies_blocking(
                you(),
                permanents(Filter::Attacking),
            )),
        ])],
);

static COPIED: CardTable = CardTable::new(&[&LAND, &SOLDIER, &MIRROR]);

const MIRRORS: &Decklist = &[(36, "Plains"), (4, "Test Mirror")];

#[test]
fn each_copy_of_a_stack_of_attackers_blocks_one_of_its_tokens() {
    let mut g = LargeGame::with(&COPIED, MIRRORS, 7);
    let (attacker, defender) = (g.attacker, g.defender());
    let stack = g.put_token_stack(attacker, &SOLDIER, 3);
    let mirror = g.put_card(defender, MIRROR.name);
    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::AttackAll(stack));
    g.finish_attackers();
    let mut activated = false;
    while !activated || !g.s.stack().is_empty() {
        let Step::Decide(d) = g.step() else {
            panic!("the game ended");
        };
        assert_eq!(d.kind, DecisionKind::Priority);
        let activate = LargeGame::options(&d)
            .into_iter()
            .position(|option| matches!(option, Opt::Activate { slot, .. } if slot == mirror));
        let choice = match activate {
            Some(at) if !activated => {
                activated = true;
                at
            }
            _ => 0,
        };
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(choice as u16));
    }
    let mut blocked = Vec::new();
    for &slot in g.s.battlefield() {
        if g.s.object(slot).is_blocking() {
            assert_eq!(g.s.controller(slot), defender);
            assert_eq!(g.s.multiplicity(slot), 1);
            blocked.extend(g.s.object(slot).blocked_attackers().iter());
        }
    }
    blocked.sort_unstable();
    blocked.dedup();
    assert_eq!(blocked.len(), 3, "each copy blocks its own token");
}
