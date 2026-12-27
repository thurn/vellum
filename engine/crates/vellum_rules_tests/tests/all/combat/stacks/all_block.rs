//! "Can't be blocked unless all creatures defending player controls block it" with a stack of
//! tokens: each token is a creature that has to block, and one that can (see CR 509.1b).

use super::*;
use vellum_card::{BlockedBy, Objects};

pub(super) static KRAKEN: CardDef = CardDef {
    name: "Kraken",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(8),
        toughness: Some(8),
        abilities: &[Ability::rule_change(
            &const { vellum_card::phrases::blocked_by(Objects::This, BlockedBy::AllDefendingCreatures) },
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

#[test]
fn every_token_of_a_stack_blocks_together() {
    let mut g = LargeGame::new(22);
    let (attacker, defender) = (g.attacker, g.defender());
    let kraken = g.put_card(attacker, KRAKEN.name);
    let stack = g.put_token_stack(defender, &KNIGHT_TOKEN, 3);
    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::attack(kraken));
    g.finish_attackers();
    loop {
        match g.step() {
            Step::Decide(d) if d.kind == DecisionKind::Blocker => break,
            Step::Decide(d) if d.kind == DecisionKind::Priority => {
                apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
            }
            other => panic!("no blockers were asked for: {other:?}"),
        }
    }
    g.pick(DecisionKind::Blocker, Opt::Block(stack));
    // The others have to follow, so nothing more is asked before the damage.
    let _ = g.step();
    let blocking = (g.s.battlefield().iter())
        .filter(|&&slot| g.s.object(slot).blocks(kraken))
        .map(|&slot| g.s.multiplicity(slot))
        .sum::<u64>();
    assert_eq!(blocking, 3);
}
