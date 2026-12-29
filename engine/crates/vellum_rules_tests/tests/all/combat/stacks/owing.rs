//! "This creature can't attack or block unless you pay {2}." of the tokens of a stack: each is paid
//! for by itself (see CR 509.1d).

use super::*;
use crate::facade::profile::Breakpoint;
use vellum_card::Objects;

pub(super) static MERCENARY: CardDef = CardDef {
    name: "Mercenary Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::rule_change(
            &const {
                RuleChange {
                    players: Players::You,
                    what: Governed::CombatCostOn(Objects::This, ManaCost::generic(2)),
                    when: When::AsUsual,
                }
            },
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

pub(super) static PROWLER: CardDef = CardDef {
    name: "Prowler",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        keywords: Keywords::MENACE,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Creatures can't attack you." and "Creatures can't attack planeswalkers you control unless their
/// controller pays {1} for each creature they control that's attacking a planeswalker you control."
pub(super) static CLOISTER: CardDef = CardDef {
    name: "Cloister",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::rule_change(
                &const {
                    RuleChange {
                        players: Players::You,
                        what: Governed::PlayerBeAttacked,
                        when: When::Never,
                    }
                },
            ),
            Ability::rule_change(
                &const {
                    RuleChange {
                        players: Players::You,
                        what: Governed::WalkerAttackTax(1),
                        when: When::AsUsual,
                    }
                },
            ),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

pub(super) static ABBOT: CardDef = CardDef {
    name: "Abbot",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(4),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// How many tokens of a stack of three block a creature with menace, for a player with `lands`.
fn blocking_with(lands: usize) -> u64 {
    let mut g = LargeGame::new(23);
    let (attacker, defender) = (g.attacker, g.defender());
    let prowler = g.put_card(attacker, PROWLER.name);
    let stack = g.put_token_stack(defender, &MERCENARY, 3);
    for _ in 0..lands {
        g.put_card(defender, "Plains");
    }
    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::attack(prowler));
    g.finish_attackers();
    g.s.set_profile(Profile {
        breakpoint: Some(Breakpoint {
            turn: g.s.turn().number(),
            step: TurnStep::DeclareBlockers,
        }),
        ..Profile::EXACT
    });
    loop {
        match g.step() {
            Step::Decide(d) if d.kind == DecisionKind::Blocker => break,
            Step::Decide(d) if d.kind == DecisionKind::Priority => {
                if g.s.turn().step() >= TurnStep::DeclareBlockers {
                    return 0;
                }
                apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
            }
            other => panic!("no blockers were asked for: {other:?}"),
        }
    }
    g.pick(DecisionKind::Blocker, Opt::Block(stack));
    // A second token has to follow, so nothing more is asked before the attack is blocked.
    let _ = g.step();
    (g.s.battlefield().iter())
        .filter(|&&slot| g.s.object(slot).blocks(prowler))
        .map(|&slot| g.s.multiplicity(slot))
        .sum()
}

#[test]
fn a_stack_blocks_a_menacing_attacker_only_if_two_tokens_are_paid_for() {
    assert_eq!(blocking_with(3), 0);
    assert_eq!(blocking_with(4), 2);
}

/// One token owes {2} for itself and {2} for attacking the player with the tax. The others of its
/// stack stay home, so four lands are enough for one of five, three are not, and the whole stack is
/// never offered.
#[test]
fn one_token_of_a_stack_attacks_where_its_own_cost_and_the_tax_can_be_paid() {
    for (lands, offered) in [(3, false), (4, true)] {
        let mut g = LargeGame::new(29);
        let (attacker, defender) = (g.attacker, g.defender());
        g.put_card(defender, "Tax Prison");
        let stack = g.put_token_stack(attacker, &MERCENARY, 5);
        // It keeps the declaration open where nothing else can be paid for.
        let prowler = g.put_card(attacker, PROWLER.name);
        for _ in 0..lands {
            g.put_card(attacker, "Plains");
        }
        g.pass_to_attackers();
        let d = g.expect(DecisionKind::Attacker);
        let options = LargeGame::options(&d);
        assert!(options.contains(&Opt::attack(prowler)), "{options:?}");
        assert_eq!(
            options.contains(&Opt::attack(stack)),
            offered,
            "{options:?}"
        );
        assert!(!options.contains(&Opt::AttackAll(stack)), "{options:?}");
    }
}

/// A stack that can attack nothing but a taxed planeswalker sends as many tokens as are paid for,
/// though the whole stack can't be: each of five owes {1}, and there are two lands.
#[test]
fn some_of_a_stack_attack_a_taxed_planeswalker_where_the_player_is_barred() {
    let mut g = LargeGame::new(31);
    let (attacker, defender) = (g.attacker, g.defender());
    g.put_card(defender, CLOISTER.name);
    let abbot = g.put_card(defender, ABBOT.name);
    (g.s.board())
        .set_counters(abbot, vellum_card::CounterKind::Loyalty, 4u32.into())
        .unwrap();
    let stack = g.put_token_stack(attacker, &SOLDIER, 5);
    for _ in 0..2 {
        g.put_card(attacker, "Plains");
    }
    g.pass_to_attackers();
    for _ in 0..2 {
        let d = g.expect(DecisionKind::Attacker);
        let options = LargeGame::options(&d);
        assert!(!options.contains(&Opt::AttackAll(stack)), "{options:?}");
        g.pick(DecisionKind::Attacker, Opt::attack(stack));
    }
    let attacking: u64 = (g.s.battlefield().iter())
        .filter(|&&slot| g.s.object(slot).is_attacking())
        .map(|&slot| g.s.multiplicity(slot))
        .sum();
    assert_eq!(attacking, 2);
}
