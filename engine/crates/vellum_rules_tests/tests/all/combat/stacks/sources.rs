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
            limit: ShieldLimit::Next(prevented.into()),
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

/// "If a source you control would deal damage to an opponent, it deals that much damage plus 2
/// instead."
pub(super) static TORCH: CardDef = vellum_card::definition::card(
    "Test Torch",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&vellum_card::phrases::damage_plus(
            &TO_AN_OPPONENT,
            2,
        ))])],
);

/// The life of a player attacked by five 1/1 tokens that each deal 2 more, while the next
/// `prevented` damage to that player, or to the attacking player, is prevented.
fn after_five_with_torch(prevented: u8, to_defender: bool) -> i64 {
    let mut g = LargeGame::new(1);
    let (a, defender) = (g.attacker, g.defender());
    g.put_card(a, TORCH.name);
    let stack = g.put_token_stack(a, &SOLDIER, 5);
    if prevented > 0 {
        let shield = Shield {
            limit: ShieldLimit::Next(prevented.into()),
            scope: ShieldScope::To,
            filter: ShieldFilter::Any,
        };
        let card = g.s.copiable(stack).record(&g.t).0;
        let player = if to_defender { defender } else { a };
        let prevent = Continuous::Prevent(vellum_kernel::state::Subject::Player(player), shield);
        g.s.start_effect(card, prevent, Duration::EndOfTurn)
            .unwrap();
    }
    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::AttackAll(stack));
    g.finish_attackers();
    if to_defender {
        // The defender orders the shield, shown by its card, and the added damage.
        while let Step::Decide(d) = g.step()
            && d.kind != DecisionKind::ChooseObject
        {
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
        }
        g.pick(DecisionKind::ChooseObject, Opt::Object(stack));
    }
    assert_eq!(g.pass_until_end_of_combat_or_over(), None);
    g.s.player(defender).life().to_i64()
}

/// A prevention shield in the game has the whole stack's damage replaced as one amount.
#[test]
fn each_token_of_a_stack_deals_the_added_damage_while_a_shield_waits() {
    assert_eq!(after_five_with_torch(0, false), 5);
    assert_eq!(after_five_with_torch(1, false), 5);
}

/// Prevented first, 3 of the 5 damage leaves two tokens that deal 1 and 2 more each.
#[test]
fn a_token_whose_damage_was_prevented_deals_no_added_damage() {
    assert_eq!(after_five_with_torch(3, true), 14);
}

/// Noncombat damage to a stack whose controller shares a shield with their permanents: each token
/// uses the shield up for its own damage (see CR 615.7).
#[test]
fn a_shared_shield_prevents_damage_to_one_token_after_another() {
    let mut g = LargeGame::new(1);
    let (a, source) = (g.attacker, g.defender());
    let stack = g.put_token_stack(a, &SOLDIER, 5);
    let source = g.put_token_stack(source, &MITE, 1);
    let shield = Shield {
        limit: ShieldLimit::Next(3_u8.into()),
        scope: ShieldScope::ToYours,
        filter: ShieldFilter::Any,
    };
    let card = g.s.copiable(stack).record(&g.t).0;
    let prevent = Continuous::Prevent(vellum_kernel::state::Subject::Player(a), shield);
    g.s.start_effect(card, prevent, Duration::EndOfTurn)
        .unwrap();
    let (source, to) = (g.s.object_ref(source), g.s.object_ref(stack));
    let to = crate::facade::replacement::event::Recipient::Permanent(to);
    let mut sink = crate::facade::replacement::event::Sink::off();
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut sink).unwrap();
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut sink);
    crate::facade::combat::damage::deal(&mut game, source, to, 2_u8.into(), false).unwrap();
    assert!(!g.s.has_prevention_shields());
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut sink).unwrap();
    let dealt = |n: u64| {
        let s = &g.s;
        let marked = |slot| s.controller(slot) == a && s.object(slot).damage().to_u64() == n;
        s.each_token(s.in_zone(Zone::Battlefield).filter(marked))
            .count()
    };
    assert_eq!([dealt(0), dealt(1), dealt(2)], [1, 1, 3]);
}

/// Reads how many creatures dealt a player damage this turn.
pub(super) static DEALER_COUNTER: CardDef = CardDef {
    name: "Dealer Counter",
    faces: &[Face {
        abilities: &[
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
                &Effect::GainLife {
                    player: you(),
                    amount: Amount::Tally(
                        Players::EachPlayer,
                        Tally::DistinctCreaturesDealtDamageTo,
                        vellum_card::Span::ThisTurn,
                    ),
                },
            ),
        ],
        ..SOURCE_COUNTER.faces[0]
    }],
    ..SOURCE_COUNTER
};

#[test]
fn tokens_of_a_stack_that_deal_damage_one_at_a_time_are_each_a_creature() {
    let mut g = LargeGame::new(1);
    let (a, defender) = (g.attacker, g.defender());
    let stack = g.put_token_stack(a, &SOLDIER, 5);
    let source = g.s.object_ref(stack);
    let to = crate::facade::replacement::event::Recipient::Player(defender);
    let mut sink = crate::facade::replacement::event::Sink::off();
    // Each of five triggers of the five tokens deals 1, and then all of them deal 1 again.
    let counted = [1_u8, 1, 1, 1, 1, 5].map(|amount| {
        crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut sink).unwrap();
        let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut sink);
        crate::facade::combat::damage::deal(&mut game, source, to, amount.into(), false).unwrap();
        let count = Count::CreaturesDealingDamage;
        (g.s).counted(&g.t, count, vellum_card::Span::ThisTurn, defender)
    });
    assert_eq!(counted, [1, 2, 3, 4, 5, 5]);
    g.s.check_invariants(&g.t).unwrap();
}
