//! The generated scenarios of the cards built from library effects: they pass where the hand-written ones do, and they are the same each time.
//! Every ability is exercised by some scenario: each card's check (`crate::card_check`).

use vellum_engine::card::CardDef;
use vellum_engine::coverage::{self, address};
use vellum_scenario::{Json, Scenario};

use crate::card_check::plays_alike_in_every_slot_order;
use crate::{CARDS, derive};

#[path = "../../tests/fixtures/optional_payment.rs"]
mod optional_payment;

/// The cards with a Rust body, which get no generated scenarios: none since the port to
/// effect data.
const CUSTOM: &[&str] = &[];

/// `check` of each card's generated scenarios, the cards shared among threads: the failures,
/// in the order of the cards.
fn each_card(
    check: impl Fn(&'static CardDef, &'static [Scenario]) -> Vec<String> + Sync,
) -> Vec<String> {
    let cards = derive::all();
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    let chunk = cards.len().div_ceil(threads).max(1);
    std::thread::scope(|scope| {
        let handles: Vec<_> = cards
            .chunks(chunk)
            .map(|chunk| {
                let check = &check;
                scope.spawn(move || {
                    chunk
                        .iter()
                        .flat_map(|&(name, scenarios)| check(card(name), scenarios))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("a check panicked"))
            .collect()
    })
}

fn card(name: &str) -> &'static CardDef {
    CARDS
        .get(name)
        .unwrap_or_else(|| panic!("{name} is not a card"))
}

#[test]
fn the_cards_with_a_rust_body_are_listed() {
    assert_eq!(derive::custom(), CUSTOM);
}

/// Every card but those with a Rust body has generated scenarios, and each passes in the
/// strict runner under each numbering of the slots, as a hand-written one must.
#[test]
fn generated_scenarios_pass_in_every_slot_order() {
    let generated: Vec<&str> = derive::all().iter().map(|&(name, _)| name).collect();
    let expected: Vec<&str> = CARDS
        .cards()
        .iter()
        .map(|def| def.name)
        .filter(|name| !CUSTOM.contains(name))
        .collect();
    assert_eq!(generated, expected);
    let failures = each_card(|def, scenarios| {
        let mut failures: Vec<String> = scenarios
            .iter()
            .filter_map(|s| plays_alike_in_every_slot_order(def.name, s))
            .collect();
        // The combined back face of a meld pair is never a card in a hand or deck, so the
        // generator has no position to start it from.
        if scenarios.is_empty() && def.shape != vellum_card::definition::Shape::Melded {
            failures.push(format!("{} has no generated scenario", def.name));
        }
        failures
    });
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Generation reads the definition and nothing else: generated again, a card's scenarios
/// are the same.
#[test]
fn generating_twice_gives_the_same_scenarios() {
    let json = |scenarios: &[Scenario]| {
        let scenarios: Vec<Json<Scenario>> = scenarios.iter().map(Json).collect();
        serde_json::to_string(&scenarios).expect("serializes")
    };
    let failures = each_card(|def, scenarios| {
        let again = derive::for_card(def).scenarios;
        if json(&again) == json(scenarios) {
            Vec::new()
        } else {
            vec![format!(
                "{} generates other scenarios the second time",
                def.name
            )]
        }
    });
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Start each permission with an ordinary game action. A successful cast must have used
/// it: Snapcaster's spell is exiled on resolution, the Spellbinder's opponent adds a
/// second copy of the creature to the battlefield, and the Pathmaker's controller casts the
/// creature it exiled in their next turn.
#[test]
fn generated_openings_use_permissions_from_graveyard_and_exile() {
    use crate::{names, props};
    use vellum_engine::Zone;
    use vellum_scenario::{P0, P1};
    use vellum_scenario_types::{ME, THEM};

    let cases = [
        (
            names::SNAPCASTER_MAGE,
            P0,
            props::SORCERY.card,
            ME.has(Zone::Exile, props::SORCERY.card, 1),
        ),
        (
            names::ELITE_SPELLBINDER,
            P1,
            props::VANILLA.card,
            THEM.controls(props::VANILLA.card, 2),
        ),
        // "Until the end of your next turn, you may play that card": cast in the next turn.
        (
            names::ALANIAS_PATHMAKER,
            P0,
            props::VANILLA.card,
            ME.controls(props::VANILLA.card, 1),
        ),
    ];
    for (source, caster, spell, assertion) in cases {
        let generated = derive::for_card(card(source));
        let used = generated.scenarios.iter().any(|scenario| {
            if !scenario.actions.iter().any(|action| matches!(
                action, vellum_scenario::Action::Cast { player, card, .. } if *player == caster && *card == spell
            )) {
                return false;
            }
            let mut actions = scenario.actions.to_vec();
            actions.push(assertion);
            vellum_scenario::run(&CARDS, &scenario.actions(Vec::leak(actions))).is_ok()
        });
        assert!(
            used,
            "{source} never generated a successful cast with the permission"
        );
    }
}

#[test]
fn a_generated_cast_uses_exile_after_the_next_draw() {
    use vellum_engine::Zone;
    use vellum_scenario::{Slots, trace_with};

    let generated = derive::for_card(card(crate::names::BLAZING_CRESCENDO));
    let used = generated.scenarios.iter().any(|scenario| {
        Slots::ALL.into_iter().all(|slots| {
            let trace = trace_with(&CARDS, scenario, slots).unwrap();
            trace.iter().any(|position| {
                position.turn == scenario.setup.turn + 2 && position.cast_from == Some(Zone::Exile)
            })
        })
    });
    assert!(used, "no next-turn cast from exile in every slot order");
}

#[test]
fn generated_scenarios_pay_for_a_targeted_reflexive_ability() {
    use optional_payment::PAYER;
    use vellum_engine::{CardTable, DecisionKind};
    use vellum_scenario::{Action, P0, Pick};

    static TEST_CARDS: &[&CardDef] = &[&PAYER];
    let cards = Box::leak(Box::new(CardTable::overriding(&CARDS, TEST_CARDS)));
    let generated = derive::for_card_with(cards, &PAYER);
    assert!(generated.failures.is_empty(), "{:?}", generated.failures);
    let mut paid = false;
    let mut declined = false;
    let mut could_not_pay = false;
    for scenario in &generated.scenarios {
        let payment = scenario.actions.iter().position(|action| {
            matches!(
                action,
                Action::Answer {
                    kind: DecisionKind::YesNo,
                    ..
                }
            )
        });
        if scenario.setup.players[P0.index()].counters.is_empty() {
            assert!(payment.is_none(), "{}", scenario.name);
            could_not_pay |= scenario.actions.iter().any(|action| {
                matches!(
                    action,
                    Action::Answer {
                        kind: DecisionKind::Attacker,
                        pick: Pick::Card { .. },
                        ..
                    }
                )
            });
            continue;
        }
        let Some(payment) = payment else { continue };
        coverage::start();
        vellum_scenario::run(cards, scenario).unwrap();
        let hits = coverage::take();
        let reached_reflexive = hits.contains(&address(&PAYER.front().abilities[1]));
        match scenario.actions[payment] {
            Action::Answer {
                pick: Pick::Yes, ..
            } => {
                assert!(reached_reflexive, "{}", scenario.name);
                paid |= scenario.actions[payment + 1..].iter().any(|action| {
                    matches!(
                        action,
                        Action::Answer {
                            kind: DecisionKind::Target,
                            ..
                        }
                    )
                });
            }
            Action::Answer { pick: Pick::No, .. } => {
                assert!(!reached_reflexive, "{}", scenario.name);
                declined = true;
            }
            _ => unreachable!("a payment is answered with yes or no"),
        }
    }
    assert!(
        paid && declined && could_not_pay,
        "paid: {paid}, declined: {declined}, could not pay: {could_not_pay}"
    );
}

#[test]
fn generated_scenarios_resolve_delays_created_by_spells_and_activations() {
    use vellum_card::prelude::*;
    use vellum_engine::{CardTable, Zone};
    use vellum_scenario::{Action, Pick, prelude::ME};

    static SPELL: CardDef = Face::EMPTY
        .named("Test Spell with a Delayed Draw")
        .types(Types::SORCERY)
        .cost(mana("{U}"))
        .abilities(&[
            Ability::spell().effect(&may(you(), &delay(1))),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next())
                .effect(&draw(you(), 1)),
        ])
        .card();
    static ARTIFACT: CardDef = Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .named("Test Artifact with a Delayed Draw")
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::activated(tap_and_sacrifice()).effect(&may(you(), &delay(1))),
            Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
        ])
        .card();
    static TEST_CARDS: &[&CardDef] = &[&SPELL, &ARTIFACT];
    let cards = Box::leak(Box::new(CardTable::overriding(&CARDS, TEST_CARDS)));
    for (def, upkeep) in [(&SPELL, 5), (&ARTIFACT, 4)] {
        let generated = derive::for_card_with(cards, def);
        assert!(generated.failures.is_empty(), "{:?}", generated.failures);
        let mut accepted = false;
        let mut declined = false;
        for scenario in generated.scenarios {
            let Some(pick) = scenario.actions.iter().find_map(|action| match action {
                Action::Answer {
                    pick: pick @ (Pick::Yes | Pick::No),
                    ..
                } => Some(pick),
                _ => None,
            }) else {
                continue;
            };
            let mut actions = scenario.actions.to_vec();
            let paid = matches!(pick, Pick::Yes);
            let casts = actions
                .iter()
                .filter(|a| matches!(a, Action::Cast { .. }))
                .count();
            let hand = scenario.setup.players[0].hand.len() - casts + usize::from(paid);
            actions.push(ME.has_cards(Zone::Hand, u8::try_from(hand).unwrap()));
            let trace =
                vellum_scenario::trace(cards, &scenario.actions(Vec::leak(actions))).unwrap();
            let end = trace.last().unwrap();
            if paid {
                assert_eq!(
                    (end.turn, end.step),
                    (upkeep, TurnStep::Upkeep),
                    "{}",
                    scenario.name
                );
                accepted = true;
            } else {
                assert_eq!(
                    (end.turn, end.step),
                    (scenario.setup.turn, scenario.setup.step),
                    "{}",
                    scenario.name
                );
                declined = true;
            }
        }
        assert!(accepted && declined, "{}", def.name);
    }
}

#[test]
fn a_next_turn_delay_waits_through_an_additional_upkeep_this_turn() {
    use vellum_card::prelude::*;
    use vellum_engine::CardTable;
    use vellum_scenario::prelude::{ME, P0, Resolve, advance_to};

    const NAME: &str = "Test Additional Upkeep with a Next-Turn Delay";
    static SPELL: CardDef = Face::EMPTY
        .named(NAME)
        .types(Types::INSTANT)
        .cost(mana("{U}"))
        .abilities(&[
            Ability::spell().effect(&sequence(&[
                Effect::AdditionalStep(TurnStep::Upkeep),
                delay(1),
            ])),
            Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep))
                .effect(&gain_life(you(), 1)),
        ])
        .card();
    const SCENARIO: Scenario =
        Scenario::new("The next turn's upkeep follows an extra upkeep this turn")
            .at(3, P0, TurnStep::Upkeep)
            .battlefield(P0, &[crate::names::ISLAND])
            .hand(P0, &[NAME])
            .actions(&[
                ME.casts(NAME),
                Resolve,
                advance_to(3, TurnStep::Draw),
                ME.life(20),
                advance_to(4, TurnStep::Upkeep),
                Resolve,
                ME.life(21),
            ]);
    static TEST_CARDS: &[&CardDef] = &[&SPELL];
    let cards = Box::leak(Box::new(CardTable::overriding(&CARDS, TEST_CARDS)));
    vellum_scenario::run(cards, &SCENARIO).unwrap();
}

#[test]
fn generated_conspire_casts_can_target_a_creature_that_pays_the_cost() {
    use vellum_card::prelude::*;
    use vellum_engine::{CardTable, DecisionKind};
    use vellum_scenario::{Action, P0, Pick};

    static SPELL: CardDef = Face::EMPTY
        .named("Test Targeted Conspire Spell")
        .types(Types::SORCERY)
        .cost(mana("{3}{R}"))
        .colors(Colors::RED)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3))])
        .casting(&[CastingOption::Conspire])
        .card();

    static TEST_CARDS: &[&CardDef] = &[&SPELL];
    let cards = Box::leak(Box::new(CardTable::overriding(&CARDS, TEST_CARDS)));
    let generated = derive::for_card_with(cards, &SPELL);
    assert!(generated.failures.is_empty(), "{:?}", generated.failures);

    let scenario = generated.scenarios.iter().find(|scenario| {
        scenario.actions.windows(2).any(|actions| {
            matches!(
                actions,
                [Action::Answer {
                    player: P0,
                    kind: DecisionKind::Target,
                    pick: Pick::Card { card: target },
                }, Action::Answer {
                    player: P0,
                    kind: DecisionKind::ChooseObject,
                    pick: Pick::Card { card: payment },
                }] if target == payment
            )
        })
    });
    let scenario = scenario.expect("a generated cast targets a creature it taps for conspire");
    vellum_scenario::run(cards, scenario).unwrap();
}

#[test]
fn generated_casts_return_each_named_payment_candidate() {
    use vellum_card::prelude::*;
    use vellum_engine::{CardTable, DecisionKind};
    use vellum_scenario::{Action, P0, Pick, Slots, prelude::ME};

    static SPELL: CardDef = Face::EMPTY
        .named("Test Return-Cost Counterspell")
        .types(Types::INSTANT)
        .cost(mana("{1}{U}"))
        .abilities(&[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target()))])
        .casting(&[CastingOption::Alternative {
            condition: None,
            cost: ManaCost::NONE,
            parts: &[CostPart::return_to_hand(Filter::Subtype(Subtype::Island))],
        }])
        .card();

    static TEST_CARDS: &[&CardDef] = &[&SPELL];
    let cards = Box::leak(Box::new(CardTable::overriding(&CARDS, TEST_CARDS)));
    let generated = derive::for_card_with(cards, &SPELL);
    assert!(generated.failures.is_empty(), "{:?}", generated.failures);

    let mut returned = std::collections::BTreeSet::new();
    for scenario in generated.scenarios {
        let Some(card) = scenario.actions.iter().find_map(|action| match *action {
            Action::Answer {
                player: P0,
                kind: DecisionKind::ChooseObject,
                pick: Pick::Card { card },
            } => Some(card),
            _ => None,
        }) else {
            continue;
        };
        let mut actions = scenario.actions.to_vec();
        actions.push(ME.has(Zone::Hand, card, 1));
        let remaining = scenario.setup.players[0]
            .permanents
            .iter()
            .filter(|permanent| permanent.card == card)
            .count()
            - 1;
        actions.push(ME.controls(card, u8::try_from(remaining).unwrap()));
        let scenario = scenario.actions(Vec::leak(actions));
        let dealt = vellum_scenario::trace_with(cards, &scenario, Slots::Dealt).unwrap();
        for slots in Slots::ALL {
            let trace = vellum_scenario::trace_with(cards, &scenario, slots).unwrap();
            assert_eq!(
                format!("{trace:?}"),
                format!("{dealt:?}"),
                "{}",
                scenario.name
            );
        }
        returned.insert(card);
    }
    assert!(
        returned.len() >= 2,
        "generated return payments: {returned:?}"
    );
}

#[test]
fn spent_kind_openings_keep_a_stable_name_across_witnesses() {
    use vellum_card::prelude::*;
    use vellum_engine::CardTable;
    use vellum_scenario::{Action, P0};

    static WITNESS_ALPHA: CardDef = Face::EMPTY
        .named("Test Black Witness Alpha")
        .types(Types::CREATURE)
        .cost(mana("{B}"))
        .power_toughness(1, 1)
        .card();
    static WITNESS_BETA: CardDef = Face::EMPTY
        .named("Test Black Witness Beta")
        .types(Types::CREATURE)
        .cost(mana("{B}"))
        .power_toughness(1, 1)
        .card();

    static POOL_ALPHA: &[&CardDef] = &[&WITNESS_ALPHA];
    static POOL_BETA: &[&CardDef] = &[&WITNESS_BETA];
    const ISLAND_ONLY: &[vellum_scenario::Permanent] =
        &[vellum_scenario::Permanent::new(crate::names::ISLAND)];

    fn find<'a>(scenarios: &'a [Scenario], needle: &str) -> &'a Scenario {
        scenarios
            .iter()
            .find(|scenario| scenario.name.contains(needle))
            .unwrap_or_else(|| panic!("missing scenario containing {needle:?}"))
    }

    let cards_alpha = Box::leak(Box::new(CardTable::overriding(&CARDS, POOL_ALPHA)));
    let cards_beta = Box::leak(Box::new(CardTable::overriding(&CARDS, POOL_BETA)));
    let sewers = self::card("Undercity Sewers");

    let generated_alpha = derive::for_card_with(cards_alpha, sewers);
    let generated_beta = derive::for_card_with(cards_beta, sewers);
    assert!(
        generated_alpha.failures.is_empty(),
        "{:?}",
        generated_alpha.failures
    );
    assert!(
        generated_beta.failures.is_empty(),
        "{:?}",
        generated_beta.failures
    );

    let blue_alpha = find(&generated_alpha.scenarios, "spend Blue mana");
    let black_alpha = find(&generated_alpha.scenarios, "spend Black mana");
    let black_beta = find(&generated_beta.scenarios, "spend Black mana");

    // Two eligible witnesses produce the same scenario name (and therefore the same
    // recording key) for one source and color, while different colors stay distinct.
    assert_eq!(black_alpha.name, black_beta.name);
    assert_ne!(blue_alpha.name, black_alpha.name);
    assert!(!black_alpha.name.contains(WITNESS_ALPHA.name));
    assert!(!black_beta.name.contains(WITNESS_BETA.name));

    let cast_spell = |scenario: &Scenario| {
        scenario.actions.iter().find_map(|action| match *action {
            Action::Cast {
                player: P0, card, ..
            } => Some(card),
            _ => None,
        })
    };
    assert_eq!(cast_spell(black_alpha), Some(WITNESS_ALPHA.name));
    assert_eq!(cast_spell(black_beta), Some(WITNESS_BETA.name));
    assert!(
        black_alpha.setup.players[0]
            .hand
            .contains(&WITNESS_ALPHA.name)
    );
    assert!(
        black_beta.setup.players[0]
            .hand
            .contains(&WITNESS_BETA.name)
    );

    // Scenario contents still change with the witness, so content-hashed checks invalidate.
    let json_alpha = serde_json::to_string(&Json(black_alpha)).expect("serializes");
    let json_beta = serde_json::to_string(&Json(black_beta)).expect("serializes");
    assert_ne!(json_alpha, json_beta);

    vellum_scenario::run(cards_alpha, black_alpha).unwrap();
    vellum_scenario::run(cards_beta, black_beta).unwrap();

    // Swapping out the source's black mana leaves the witness uncast.
    let mut wrong_mana = *black_alpha;
    wrong_mana.setup.players[0].permanents = ISLAND_ONLY;
    assert!(vellum_scenario::run(cards_alpha, &wrong_mana).is_err());
}
