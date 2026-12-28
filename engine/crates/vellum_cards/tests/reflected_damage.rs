//! Damage that a shield prevents and its spell deals back to the source, and excess damage that is
//! dealt to a creature's controller, when control changes, the source leaves, the source is a stack of
//! tokens or more than two play.

use crate::million_tokens::{
    choose, first_main, large_game, options, put_card, put_token_stack, total_by_name,
};
use vellum_card::ObjectAbility;
use vellum_cards::{CARDS, names};
use vellum_engine::ids::Seat;
use vellum_engine::state::CounterKind;
use vellum_engine::{
    DecisionKind, Format, GameTable, Large, Opt, Replay, Scratch, State, Step, TurnStep, Zone, next,
};
use vellum_scenario::prelude::{
    GameFormat, ME, P0, P1, P2, Permanent, Player, Resolve, Scenario, THEM,
};
use vellum_scenario::run;
use vellum_scenario_types::{advance_to, ends_in_draw};

const COMEUPPANCE: &str = names::COMEUPPANCE;
const REX: &str = names::RAVENOUS_TYRANNOSAURUS;
const RED: &str = names::MOUNTAIN;
const WHITE: &str = names::PLAINS;
const GIANT: &str = names::HILL_GIANT;
const BOLT: &str = names::LIGHTNING_BOLT;
const SORCERER: &str = names::PRODIGAL_SORCERER;
const FANATIC: &str = names::MOGG_FANATIC;
const THEFT: &str = names::TURN_AGAINST;

fn play(scenario: &Scenario) {
    if let Err(failure) = run(&CARDS, scenario) {
        panic!("{}: {failure}", scenario.name);
    }
}

#[test]
fn control_of_the_source_is_read_as_it_deals_damage() {
    play(
        &Scenario::new("Take control of a creature after the shield has begun")
            .battlefield(P0, &[WHITE, WHITE, WHITE, WHITE, RED, RED, RED])
            .hand(P0, &[COMEUPPANCE, names::THREATEN])
            .battlefield(P1, &[SORCERER])
            .actions(
                const {
                    &[
                        ME.casts(COMEUPPANCE),
                        Resolve,
                        ME.casts(names::THREATEN),
                        Resolve,
                        ME.activates(SORCERER, 0),
                        ME.targets_player(ME),
                        ME.life(19),
                        // It was dealt nothing, and went back as the turn ended.
                        THEM.controls(SORCERER, 1),
                    ]
                },
            ),
    );
}

#[test]
fn a_creature_source_that_left_is_dealt_nothing_and_neither_is_its_controller() {
    play(
        &Scenario::new("Sacrifice the creature to deal the damage")
            .battlefield(P0, &[WHITE; 4])
            .hand(P0, &[COMEUPPANCE])
            .battlefield(P1, &[FANATIC])
            .actions(
                const {
                    &[
                        ME.casts(COMEUPPANCE),
                        Resolve,
                        ME.passes(),
                        THEM.activates(FANATIC, 0),
                        THEM.targets_player(ME),
                        ME.life(20),
                        THEM.life(20),
                    ]
                },
            ),
    );
}

#[test]
fn a_creature_that_deals_noncombat_damage_is_dealt_it_and_not_its_controller() {
    play(
        &Scenario::new("An activated ability of a creature")
            .battlefield(P0, &[WHITE; 4])
            .hand(P0, &[COMEUPPANCE])
            .battlefield(P1, &[SORCERER])
            .actions(
                const {
                    &[
                        ME.casts(COMEUPPANCE),
                        Resolve,
                        ME.passes(),
                        THEM.activates(SORCERER, 0),
                        THEM.targets_player(ME),
                        ME.life(20),
                        THEM.life(20),
                        THEM.has(Zone::Graveyard, SORCERER, 1),
                    ]
                },
            ),
    );
}

#[test]
fn two_shields_of_one_player_deal_the_damage_back_once() {
    play(
        &Scenario::new("Cast the spell twice")
            .battlefield(P0, &[WHITE; 8])
            .hand(P0, &[COMEUPPANCE, COMEUPPANCE])
            .battlefield(P1, &[RED])
            .hand(P1, &[BOLT])
            .actions(
                const {
                    &[
                        ME.casts(COMEUPPANCE),
                        Resolve,
                        ME.casts(COMEUPPANCE),
                        Resolve,
                        ME.passes(),
                        THEM.casts(BOLT),
                        THEM.targets_player(ME),
                        ME.life(20),
                        THEM.life(17),
                    ]
                },
            ),
    );
}

#[test]
fn shields_of_two_players_deal_damage_back_and_forth_and_draw_the_game() {
    play(
        &Scenario::new("Both players cast the spell")
            .battlefield(P0, &[WHITE; 4])
            .hand(P0, &[COMEUPPANCE])
            .battlefield(P1, &[WHITE, WHITE, WHITE, WHITE, RED])
            .hand(P1, &[COMEUPPANCE, BOLT])
            .actions(
                const {
                    &[
                        ME.casts(COMEUPPANCE),
                        Resolve,
                        ME.passes(),
                        THEM.casts(COMEUPPANCE),
                        Resolve,
                        ME.passes(),
                        THEM.casts(BOLT),
                        THEM.targets_player(ME),
                        ends_in_draw(),
                    ]
                },
            ),
    );
}

#[test]
fn each_opponents_source_is_dealt_with_by_itself() {
    play(
        &Scenario::new("Two opponents each deal damage to the caster")
            .seats(3)
            .format(GameFormat::Commander)
            .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
            .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
            .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
            .battlefield(P0, &[WHITE; 4])
            .hand(P0, &[COMEUPPANCE])
            .battlefield(P1, &[RED])
            .hand(P1, &[BOLT])
            .battlefield(P2, &[SORCERER])
            .actions(
                const {
                    &[
                        ME.casts(COMEUPPANCE),
                        Resolve,
                        ME.passes(),
                        THEM.casts(BOLT),
                        THEM.targets_player(ME),
                        Player(P2).activates(SORCERER, 0),
                        Player(P2).targets_player(ME),
                        Resolve,
                        ME.life(40),
                        THEM.life(37),
                        Player(P2).life(40),
                        Player(P2).has(Zone::Graveyard, SORCERER, 1),
                    ]
                },
            ),
    );
}

#[test]
fn excess_damage_goes_to_whoever_controls_the_stolen_creature() {
    play(
        &Scenario::new("The defending player takes the target first")
            .battlefield(P0, &[REX, GIANT])
            .battlefield(P1, &[RED; 5])
            .hand(P1, &[THEFT])
            .actions(
                const {
                    &[
                        advance_to(1, TurnStep::BeginningOfCombat),
                        ME.passes(),
                        THEM.casts(THEFT),
                        THEM.targets(GIANT),
                        ME.attacks_with(REX),
                        ME.target_count(1),
                        ME.has(Zone::Graveyard, GIANT, 1),
                        ME.life(20),
                        // 3 of the 6 are excess, and then the attacker is not blocked.
                        THEM.life(20 - 3 - 6),
                    ]
                },
            ),
    );
}

#[test]
fn damage_already_marked_makes_more_of_it_excess() {
    play(
        &Scenario::new("A 3/5 was dealt 3 damage before the attack")
            .battlefield(P0, &[REX, RED])
            .hand(P0, &[BOLT])
            .permanents(
                P1,
                const { &[Permanent::new(names::GIANT_SPIDER).counters(CounterKind::PlusOne, 1)] },
            )
            .actions(
                const {
                    &[
                        ME.casts(BOLT),
                        ME.targets(names::GIANT_SPIDER),
                        advance_to(1, TurnStep::BeginningOfCombat),
                        ME.passes(),
                        ME.attacks_with(REX),
                        ME.target_count(1),
                        THEM.has(Zone::Graveyard, names::GIANT_SPIDER, 1),
                        // 4 of the 6 are excess, and then the attacker is not blocked.
                        THEM.life(20 - 4 - 6),
                    ]
                },
            ),
    );
}

/// P0 attacks P1 with a stack of `tokens` 1/1 Monks after P1 has cast `spells`, which P1 can pay for
/// and applies to the damage in that order. Returns the game after combat.
fn attacked_by_a_stack(tokens: u64, spells: &[&'static str]) -> (GameTable, State<Large>) {
    let (t, mut s) = large_game(
        &[(1, names::MONASTERY_MENTOR), (20, WHITE)],
        &[(1, COMEUPPANCE), (1, names::HEALING_SALVE), (20, WHITE)],
    );
    put_token_stack(&t, &mut s, Seat::P0, "Monk Token", tokens);
    for _ in 0..5 {
        put_card(&t, &mut s, Seat::P1, WHITE, Zone::Battlefield);
    }
    let mut left: Vec<_> = (spells.iter())
        .map(|name| put_card(&t, &mut s, Seat::P1, name, Zone::Hand))
        .collect();
    let mut first = left.clone();
    let mut attacked = false;
    for _ in 0..500 {
        if s.turn().step() == TurnStep::PostcombatMain {
            assert!(attacked && left.is_empty());
            return (t, s);
        }
        let mut x = Scratch::new();
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended: {:?}", s.outcome());
        };
        let wanted = options(&d).find(|&opt| match opt {
            Opt::Cast { slot, .. } => d.player == Seat::P1 && left.contains(&slot),
            Opt::AttackAll(_) => !attacked,
            Opt::Player(player) => player == Seat::P1,
            // Healing Salve's second mode.
            Opt::Number(mode) => d.kind == DecisionKind::Mode && mode == 1,
            Opt::Object(slot) => first.first() == Some(&slot),
            _ => false,
        });
        match wanted {
            Some(Opt::Cast { slot, .. }) => left.retain(|&spell| spell != slot),
            Some(Opt::AttackAll(_)) => attacked = true,
            Some(Opt::Object(_)) => drop(first.remove(0)),
            _ => {}
        }
        let fallback = options(&d).find(|opt| matches!(opt, Opt::Pass | Opt::Done));
        let first_offered = options(&d).next().expect("something to choose");
        let choice = wanted.or(fallback).unwrap_or(first_offered);
        choose(&t, &mut s, &d, |opt| opt == choice);
    }
    panic!("combat did not end");
}

#[test]
fn each_token_of_an_attacking_stack_is_dealt_its_own_damage() {
    let (t, s) = attacked_by_a_stack(1_000_000, &[COMEUPPANCE]);
    assert_eq!(s.player(Seat::P1).life(), 20);
    assert_eq!(total_by_name(&t, &s, "Monk Token"), 0);
}

/// Another shield took 3 of the damage, so 3 of the tokens would have dealt none.
#[test]
fn tokens_whose_damage_another_shield_prevented_are_dealt_none() {
    let (t, s) = attacked_by_a_stack(10, &[names::HEALING_SALVE, COMEUPPANCE]);
    assert_eq!(s.player(Seat::P1).life(), 20);
    assert_eq!(total_by_name(&t, &s, "Monk Token"), 3);
}

/// Healing Salve takes 3 before the first Comeuppance. The second deals 1 to all ten,
/// including the seven split off by the first.
#[test]
fn two_players_reflect_damage_to_the_same_stack_after_a_partial_prevention() {
    assert_eq!(survivors([1, 0]), (0, 3));
}

/// One spell deals 1 to seven tokens and the other deals 1 to four. The four that take
/// both die. The result is the same whichever shield goes first.
#[test]
fn two_partial_reflections_can_split_either_part_of_a_stack() {
    assert_eq!(survivors([1, 2]), (3, 3));
    assert_eq!(survivors([2, 1]), (3, 3));
}

/// Lukka makes ten 1/2 tokens deal 1 damage each to both opponents. Each opponent applies
/// their Healing Salves before Comeuppance. Count survivors with zero and one damage marked.
fn survivors(salves: [usize; 2]) -> (u64, u64) {
    const LUKKA: &str = names::LUKKA_COPPERCOAT_OUTCAST;
    const TOKEN: &str = names::BLINDING_MAGE;
    let t = GameTable::for_seats(
        Format::constructed(),
        &CARDS,
        &[
            &[(1, LUKKA), (1, TOKEN), (20, WHITE)],
            &[(1, COMEUPPANCE), (2, names::HEALING_SALVE), (20, WHITE)],
            &[(1, COMEUPPANCE), (2, names::HEALING_SALVE), (20, WHITE)],
        ],
        &[],
    )
    .unwrap();
    let mut s = first_main(&t);
    let lukka = put_card(&t, &mut s, Seat::P0, LUKKA, Zone::Battlefield);
    s.board()
        .set_counters(lukka, CounterKind::Loyalty, 7)
        .unwrap();
    let mut spells = Vec::new();
    let mut prevent_first = Vec::new();
    for (player, count) in [Seat::P1, Seat::P2].into_iter().zip(salves) {
        for _ in 0..4 + count {
            put_card(&t, &mut s, player, WHITE, Zone::Battlefield);
        }
        spells.push(put_card(&t, &mut s, player, COMEUPPANCE, Zone::Hand));
        for _ in 0..count {
            put_card(&t, &mut s, player, names::HEALING_SALVE, Zone::Hand);
        }
        let hand = s.hand_by_definition(player);
        let copies = hand
            .iter()
            .copied()
            .filter(|&slot| s.definition_name(&t, slot) == names::HEALING_SALVE);
        prevent_first.extend(copies.take(count));
    }
    spells.extend_from_slice(&prevent_first);
    put_token_stack(&t, &mut s, Seat::P0, TOKEN, 10);
    let mut activated = false;
    for _ in 0..500 {
        let Step::Decide(d) = next(&mut s, &t, &mut Scratch::new(), &mut Replay) else {
            panic!("the game ended: {:?}", s.outcome());
        };
        if activated && s.stack().is_empty() && d.kind == DecisionKind::Priority {
            assert!(spells.is_empty());
            for player in [Seat::P1, Seat::P2] {
                assert_eq!(s.player(player).life(), 20);
            }
            let mut survivors = (0, 0);
            for &slot in s.battlefield() {
                if s.definition_name(&t, slot) == TOKEN {
                    match s.object(slot).damage() {
                        0 => survivors.0 += s.multiplicity(slot),
                        1 => survivors.1 += s.multiplicity(slot),
                        _ => panic!("a token survived lethal damage"),
                    }
                }
            }
            return survivors;
        }
        let wanted = options(&d).find(|&opt| match opt {
            Opt::Activate {
                slot,
                ability: ObjectAbility::Own(i),
            } => slot == lukka && i.index() == 2,
            Opt::Cast { slot, .. } => spells.contains(&slot),
            Opt::Player(player) => player == d.player,
            Opt::Number(mode) => d.kind == DecisionKind::Mode && mode == 1,
            Opt::Object(slot) => prevent_first.contains(&slot),
            _ => false,
        });
        match wanted {
            Some(Opt::Activate { .. }) => activated = true,
            Some(Opt::Cast { slot, .. }) => spells.retain(|&spell| spell != slot),
            _ => {}
        }
        let fallback = options(&d).find(|opt| matches!(opt, Opt::Pass | Opt::Done));
        let choice = wanted.or(fallback).or_else(|| options(&d).next()).unwrap();
        choose(&t, &mut s, &d, |opt| opt == choice);
    }
    panic!("Lukka's ability did not resolve");
}
