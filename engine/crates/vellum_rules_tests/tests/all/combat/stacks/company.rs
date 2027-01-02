//! Creatures that can't attack or block without others (see CR 508.1c and CR 509.1b), as tokens of one
//! stack: each token is a creature of its own, and company for the rest.

use super::*;
use vellum_card::Objects;

const fn rule(what: Governed) -> RuleChange {
    RuleChange {
        players: Players::You,
        what,
        when: When::AsUsual,
    }
}

static NOT_ALONE: RuleChange = rule(Governed::Alone {
    attack: true,
    block: true,
    creatures: Objects::This,
});
static NEEDS_TWO: RuleChange = rule(Governed::UnlessOthers {
    attack: true,
    block: true,
    creatures: Objects::This,
    others: 2,
});
static NEEDS_A_FLIER: RuleChange = rule(Governed::UnlessAlso {
    attack: true,
    block: true,
    creatures: Objects::This,
    with: Filter::Keywords(Keywords::FLYING),
});
/// It has flying itself, so another token of the stack is what it needs.
static WING: CardDef = vellum_card::card(
    "Wing Token",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .keywords(Keywords::FLYING)
        .abilities(&[Ability::rule_change(&NEEDS_A_FLIER)])],
);
static SHY: CardDef = vellum_card::card(
    "Shy Token",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::rule_change(&NOT_ALONE)])],
);
static SQUAD: CardDef = vellum_card::card(
    "Squad Token",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::rule_change(&NEEDS_TWO)])],
);
/// "This creature must be blocked by two or more creatures if able."
static GIANT: CardDef = vellum_card::card(
    "Giant Token",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::rule_change(
            &const {
                vellum_card::prelude::blocked_by(
                    Objects::This,
                    vellum_card::BlockedBy::AtLeastIfAble(2),
                )
            },
        )])],
);
static BRUTE: CardDef = vellum_card::card(
    "Brute Token",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .keywords(Keywords::MENACE)],
);
static GUARD: CardDef = vellum_card::card(
    "Guard Token",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(1, 1)],
);
/// A land that lists the tokens, so that the game knows them.
static BARRACKS: CardDef = CardDef {
    name: "Barracks",
    shape: Shape::Single,
    faces: &[Face::EMPTY.types(Types::LAND)],
    tokens: &[&SHY, &SQUAD, &WING, &GIANT, &BRUTE, &GUARD],
};
static BARRACKS_TABLE: CardTable = CardTable::new(&[&BARRACKS]);

fn game() -> LargeGame {
    LargeGame::with(&BARRACKS_TABLE, &[(40, "Barracks")], 1)
}

/// Once one token is declared, as many more as it needs must be, and are declared unasked.
#[test]
fn tokens_of_a_stack_attack_together() {
    for (token, enough) in [(&SHY, 2), (&SQUAD, 3), (&WING, 2)] {
        let mut g = game();
        let stack = g.put_token_stack(g.attacker, token, enough);
        g.pass_to_attackers();
        g.pick(DecisionKind::Attacker, Opt::attack(stack));
        // Nobody can block, so each of them deals 1 damage.
        assert_eq!(g.pass_until_end_of_combat_or_over(), None);
        let dealt = 20 - g.s.player(g.defender()).life();
        assert_eq!(dealt.unsigned_abs(), enough, "{}", token.name);

        // One fewer can't attack, so nobody is asked before the turn is over.
        let mut g = game();
        g.put_token_stack(g.attacker, token, enough - 1);
        while let Step::Decide(d) = g.step() {
            assert_ne!(d.kind, DecisionKind::Attacker, "{}", token.name);
            if g.s.turn().step() >= TurnStep::PostcombatMain {
                break;
            }
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
        }
    }
}

#[test]
fn tokens_of_a_stack_block_together() {
    let mut g = game();
    let attackers = g.put_token_stack(g.attacker, &SHY, 2);
    let squad = g.put_token_stack(g.defender(), &SQUAD, 3);
    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::attack(attackers));
    // The three can all block the same attacker, and once one does the others must block too.
    let mut asked = 0;
    while let Step::Decide(d) = g.step() {
        if g.s.turn().step() >= TurnStep::PostcombatMain {
            break;
        }
        if d.kind == DecisionKind::Blocker {
            let options = LargeGame::options(&d);
            assert!(options.contains(&Opt::Block(squad)), "{options:?}");
            // Only the declaration of no blocker may end before all three block.
            assert_eq!(options.contains(&Opt::Done), asked == 0, "{options:?}");
            asked += 1;
            g.pick(DecisionKind::Blocker, Opt::Block(squad));
        } else if d.kind == DecisionKind::BlockTarget {
            let vellum_engine::Candidates::Objects(candidates) = d.candidates else {
                unreachable!();
            };
            let mut order: Vec<_> =
                g.s.battlefield()
                    .iter()
                    .copied()
                    .filter(|&a| candidates.contains(a))
                    .collect();
            order.sort_unstable();
            let target = order
                .iter()
                .position(|&a| g.s.battlefield().iter().any(|&b| g.s.object(b).blocks(a)))
                .unwrap_or(0);
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice::at(target));
        } else {
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
        }
    }
    assert!(asked > 0);
    // The attacker they block deals nothing to the player, and the other deals 1.
    assert_eq!(g.s.player(g.defender()).life(), 19);
}

/// Two tokens of one stack are the two creatures that an attacker must be blocked by, or that one
/// with menace may be, beside another attacker.
#[test]
fn tokens_of_a_stack_are_the_several_blockers_an_attacker_asks_for() {
    for (first, forced) in [(&GIANT, true), (&BRUTE, false)] {
        let mut g = game();
        let attackers = [first, &BRUTE].map(|token| g.put_token_stack(g.attacker, token, 1));
        let guards = g.put_token_stack(g.defender(), &GUARD, 2);
        g.pass_to_attackers();
        for attacker in attackers {
            g.pick(DecisionKind::Attacker, Opt::attack(attacker));
        }
        let mut asked = false;
        while let Step::Decide(d) = g.step() {
            if g.s.turn().step() >= TurnStep::PostcombatMain {
                break;
            }
            if d.kind == DecisionKind::Blocker {
                asked = true;
                let options = LargeGame::options(&d);
                assert_eq!(options, [Opt::Done, Opt::Block(guards)]);
            }
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
        }
        // Both have to block the first attacker, which leaves nothing to ask, or neither blocks.
        assert_eq!(asked, !forced, "{}", first.name);
        let through = if forced { 1 } else { 2 };
        assert_eq!(g.s.player(g.defender()).life(), 20 - through);
    }
}
