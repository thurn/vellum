//! A stack of tokens that deals damage and attacks is as many sources and attackers as it has tokens.

use vellum_card::{CounterKind, Tally};
use vellum_kernel::state::{Continuous, Duration, Shield, ShieldFilter, ShieldLimit, ShieldScope};
use vellum_kernel::{Number as _, UnsignedNumber as _};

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

/// A token with toxic 1.
pub(super) static MITE: CardDef = CardDef {
    name: "Mite Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::toxic(1)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// The life and poison counters of a player attacked by a stack of five of [`MITE`], once
/// `prevented` of the damage was prevented.
fn after_five_mites(prevented: u8) -> (i64, u64) {
    let mut g = LargeGame::new(1);
    let (a, defender) = (g.attacker, g.defender());
    let stack = g.put_token_stack(a, &MITE, 5);
    if prevented > 0 {
        let shield = Shield {
            limit: ShieldLimit::Next(prevented),
            scope: ShieldScope::To,
            filter: ShieldFilter::Any,
        };
        let card = g.s.copiable(stack).record(&g.t).0;
        let prevent = Continuous::Prevent(vellum_kernel::state::Subject::Player(defender), shield);
        g.s.start_effect(card, prevent, Duration::EndOfTurn)
            .unwrap();
    }

    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::AttackAll(stack));
    g.finish_attackers();
    assert_eq!(g.pass_until_end_of_combat_or_over(), None);

    let poison = g.s.player_counters_of(defender, CounterKind::Poison);
    (g.s.player(defender).life().to_i64(), poison.to_u64())
}

#[test]
fn each_token_of_a_stack_with_toxic_gives_poison_counters() {
    assert_eq!(after_five_mites(0), (15, 5));
}

#[test]
fn a_token_whose_damage_was_prevented_gives_no_poison_counters() {
    assert_eq!(after_five_mites(3), (18, 2));
}
