//! What the generator covers, on the few cards each test names, and the cards it leaves out.
//! `tests/exhaust/every_scenario.rs` checks every card's generated scenarios, and each card's
//! check (`crate::card_check`) that some scenario exercises each of its abilities.

use vellum_card::TurnEffect;
use vellum_engine::card::CardDef;
use vellum_engine::coverage::{self, address};
use vellum_scenario::{Json, Scenario};

use crate::CARDS;
use vellum_cards::derive;

#[path = "../../tests/fixtures/optional_payment.rs"]
mod optional_payment;

/// The cards with a Rust body, which get no generated scenarios: none since the port to
/// effect data.
const CUSTOM: &[&str] = &[];

fn card(name: &str) -> &'static CardDef {
    CARDS
        .get(name)
        .unwrap_or_else(|| panic!("{name} is not a card"))
}

#[test]
fn the_cards_with_a_rust_body_are_listed() {
    assert_eq!(derive::custom(), CUSTOM);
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
            // One game goes on to the upkeep after the delayed draw's, where nothing may
            // trigger again. The only other card it draws is the draw step's between them.
            let waits = scenario.name.contains("wait through two upkeeps");
            let hand = scenario.setup.players[0].hand.len() - casts
                + usize::from(paid)
                + usize::from(waits);
            actions.push(ME.has_cards(Zone::Hand, u8::try_from(hand).unwrap()));
            let trace =
                vellum_scenario::trace(cards, &scenario.actions(Vec::leak(actions))).unwrap();
            let end = trace.last().unwrap();
            let expected = if waits {
                (upkeep + 2, TurnStep::Upkeep)
            } else if paid {
                (upkeep, TurnStep::Upkeep)
            } else {
                (scenario.setup.turn, scenario.setup.step)
            };
            assert_eq!((end.turn, end.step), expected, "{}", scenario.name);
            accepted |= paid;
            declined |= !paid;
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
                Effect::Turn(TurnEffect::AdditionalStep(TurnStep::Upkeep)),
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
            assert_eq!(trace, dealt, "{}", scenario.name);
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

/// Five kinds of cost that once left a card with a generated scenario nobody could play: the
/// engine paid none of the first four, and an opening activated the last one's ability after the
/// answer that sacrificed it. Each runs its scenarios, one of which activates the ability.
#[test]
fn generated_scenarios_pay_life_mana_exile_and_upkeep_costs() {
    use vellum_card::prelude::*;
    use vellum_engine::CardTable;
    use vellum_scenario::Action;

    const TAP_AND_LIFE: Cost = Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]);
    const LAND: Face = Face::EMPTY.types(Types::LAND);
    /// "{1}{G}: Add one mana of any color.", as Llanowar Envoy has.
    static ENVOY: CardDef = Face::EMPTY
        .named("Test Envoy")
        .types(Types::CREATURE)
        .cost(mana("{2}{G}"))
        .power_toughness(3, 2)
        .abilities(&[Ability::mana(
            Cost::mana(mana("{1}{G}")),
            ManaSet::any_color(1),
        )])
        .card();
    /// "{T}, Pay 1 life: Add one mana of any color.", as Mana Confluence has.
    static CONFLUENCE: CardDef = LAND
        .named("Test Confluence")
        .abilities(&[Ability::mana(TAP_AND_LIFE, ManaSet::any_color(1))])
        .card();
    /// "{T}: Add {C}." beside "{T}, Pay 1 life: Add {G}.", as Hashep Oasis has.
    static OASIS: CardDef = LAND
        .named("Test Oasis")
        .abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
            Ability::mana(TAP_AND_LIFE, ManaSet::one(ManaColor::Green)),
        ])
        .card();
    /// "{4}, {T}, Exile this artifact: Exile target creature.", as Brittle Effigy has.
    static EFFIGY: CardDef = Face::EMPTY
        .named("Test Effigy")
        .types(Types::ARTIFACT)
        .cost(mana("{1}"))
        .abilities(&[Ability::activated(Cost::of(
            mana("{4}"),
            &[CostPart::TAP, CostPart::This(CostAction::Exile)],
        ))
        .target(&TargetSpec::creature())
        .effect(&exile(target()))])
        .card();
    /// "Cumulative upkeep {1}" beside "{1}{G}: Draw a card.": its shape is Fyndhorn Pollen's.
    static POLLEN: CardDef = Face::EMPTY
        .named("Test Pollen")
        .types(Types::ENCHANTMENT)
        .cost(mana("{2}{G}"))
        .abilities(&[
            Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
            Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&draw(you(), 1)),
        ])
        .card();
    static TEST_CARDS: &[&CardDef] = &[&ENVOY, &CONFLUENCE, &OASIS, &EFFIGY, &POLLEN];
    let cards = Box::leak(Box::new(CardTable::overriding(&CARDS, TEST_CARDS)));
    for (def, index) in [
        (&ENVOY, 0),
        (&CONFLUENCE, 0),
        (&OASIS, 1),
        (&EFFIGY, 0),
        (&POLLEN, 1),
    ] {
        let generated = derive::for_card_with(cards, def);
        assert_eq!(generated.failures, Vec::<String>::new(), "{}", def.name);
        let used = generated.scenarios.iter().any(|scenario| {
            coverage::start();
            let played = vellum_scenario::run(cards, scenario);
            let hits = coverage::take();
            assert!(played.is_ok(), "{}: {played:?}", scenario.name);
            hits.contains(&address(&def.front().abilities[index]))
        });
        assert!(used, "{}: no scenario pays the cost", def.name);
        assert!(!generated.scenarios.is_empty(), "{}", def.name);
    }
    // The branch that pays the upkeep still activates the ability.
    let activated = derive::for_card_with(cards, &POLLEN)
        .scenarios
        .iter()
        .any(|scenario| {
            let turn = scenario.setup.turn;
            turn < 3
                && scenario.actions.iter().any(
                    |action| matches!(action, Action::Activate { card, .. } if *card == POLLEN.name),
                )
        });
    assert!(activated, "no scenario pays the upkeep, then activates");
}
