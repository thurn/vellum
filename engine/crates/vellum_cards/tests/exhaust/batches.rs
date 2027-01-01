//! A stack of identical tokens should play like that many individual tokens. Make the
//! tokens during play so both games start from the same position without any stacks.

use std::sync::LazyLock;

use vellum_card::effect::build::{
    create_tokens_arriving, damage_from, prevent_damage, target, you,
};
use vellum_card::phrases::{creature_you_control, damage_plus};
use vellum_card::{
    Ability, Amount, Arrival, CardDef, Cost, DamageMatch, Dealing, Effect, Face, Filter, Keywords,
    ManaCost, Objects, Players, PreventSide, Prevention, Recipients, Subject, TargetSpec, Trigger,
    Types, card,
};
use vellum_cards::{CARDS, names};
use vellum_engine::card::Flow;
use vellum_engine::{CardTable, CustomBody, Game, Large, Layout, Resolution, custom_body};
use vellum_rules::game::life;
use vellum_scenario::prelude::{
    Action, CounterKind, DecisionKind, ME, P0, P1, Pick, Resolve, Scenario, THEM, TurnStep, Zone,
    advance_to,
};
use vellum_scenario::{Batching, Live, Paired, paired_games, plays_alike_with_batches};

const CREATURE: Face = Face::EMPTY.types(Types::CREATURE);
const SPELL: Face = Face::EMPTY.types(Types::SORCERY).cost(ManaCost::NONE);
const MAKER: Face = SPELL.cost(ManaCost::X);
static BITER: CardDef = card(
    "Test Biter",
    &[CREATURE.power_toughness(2, 2).keywords(Keywords::LIFELINK)],
);
static MITE: CardDef = card(
    "Test Mite",
    &[CREATURE
        .power_toughness(1, 1)
        .abilities(&[Ability::toxic(1)])],
);
static BEAR: CardDef = card("Test Bear", &[CREATURE.power_toughness(2, 2)]);
static WALL: CardDef = card("Test Wall", &[CREATURE.power_toughness(0, 100)]);

const fn make(token: &'static CardDef) -> Effect {
    create_tokens_arriving(you(), token, Amount::X, Arrival::NONE)
}

static BITERS: CardDef = card(
    "Make Biters",
    &[MAKER.abilities(&[Ability::spell().effect(&make(&BITER))])],
)
.creating(&[&BITER]);
static MITES: CardDef = card(
    "Make Mites",
    &[MAKER.abilities(&[Ability::spell().effect(&make(&MITE))])],
)
.creating(&[&MITE]);
static BEARS: CardDef = card(
    "Make Bears",
    &[MAKER.abilities(&[Ability::spell().effect(&make(&BEAR))])],
)
.creating(&[&BEAR]);

const PACK: Objects = Objects::All {
    zone: Zone::Battlefield,
    filter: creature_you_control(),
};
static BITE: CardDef = card(
    "Test Pack Spell",
    &[SPELL.abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Not(&creature_you_control())))
        .effect(&damage_from(
            PACK,
            &Recipients::Permanents(target()),
            Amount::Power(PACK),
        ))])],
);

static TORCH: CardDef = card(
    "Test Torch",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&damage_plus(
            &DamageMatch {
                source: Filter::Whose(&Players::You),
                to: Some(Recipients::Players(Players::EachOpponent)),
                combat: None,
            },
            2,
        ))])],
);
static SHIELD: CardDef = card(
    "Test Shield",
    &[SPELL.abilities(&[Ability::spell().effect(&prevent_damage(
        Recipients::Players(you()),
        Prevention::Next(1),
        None,
        PreventSide::To,
        false,
    ))])],
);
static GROWTH: CardDef = card(
    "Test Growth",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(
            &const { Trigger::deals_in_all(Subject::A(creature_you_control()), Dealing::Combat) },
        )
        .effect(&Effect::AddCounters {
            objects: Objects::TriggeredOn,
            kind: CounterKind::PlusOne,
            count: Amount::Carried,
        })])],
);

/// Gains 1 life for each slot that holds a creature, so a stack counts once: a stack bug.
struct LifePerSlot;

impl CustomBody for LifePerSlot {
    fn resolve<L: Layout>(game: &mut Game<'_, L>, resolution: &mut Resolution<'_, L>) -> Flow {
        let s = game.state();
        let slots = (s.battlefield().iter())
            .filter(|&&slot| s.derived(slot).types.contains(Types::CREATURE))
            .count();
        let slots = u8::try_from(slots).expect("a small board");
        life::gain(game, resolution.controller(), slots.into())?;
        Ok(())
    }
}

static SLOT_CENSUS: CardDef = card(
    "Test Slot Census",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::activated(Cost::TAP).custom(custom_body::<LifePerSlot>())])],
);
static TOKEN_CENSUS: CardDef = card(
    "Test Token Census",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::activated(Cost::TAP).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Count(&PACK),
        })])],
);

static FIXTURE_CARDS: &[&CardDef] = &[
    &BITER,
    &MITE,
    &BEAR,
    &WALL,
    &BITERS,
    &MITES,
    &BEARS,
    &BITE,
    &TORCH,
    &SHIELD,
    &GROWTH,
    &SLOT_CENSUS,
    &TOKEN_CENSUS,
];
static FIXTURES: LazyLock<CardTable> =
    LazyLock::new(|| CardTable::overriding(&CARDS, FIXTURE_CARDS));

fn bite(size: u8) -> Scenario {
    Scenario::new("Each lifelink token deals its power to the wall")
        .battlefield(P0, &[names::FOREST; 7])
        .battlefield(P1, const { &[WALL.name] })
        .hand(P0, const { &[BITERS.name, BITE.name] })
        .actions(
            vec![
                ME.casts(BITERS.name),
                ME.x(size),
                Resolve,
                ME.controls(BITER.name, size),
                ME.casts(BITE.name),
                ME.targets(WALL.name),
                Resolve,
                ME.life(20 + 2 * i16::from(size)),
            ]
            .leak(),
        )
}

fn sacrifice(size: u8) -> Scenario {
    use names::{AWAKEN_THE_WOODS, FOREST, MOUNTAIN, NAHIRIS_LITHOFORMING, SWAMP};

    const DRYAD: &str = "Forest Dryad Token";
    let sacrificed = if size == 1 { 1 } else { size - 1 };
    let mut actions = vec![
        ME.casts(AWAKEN_THE_WOODS),
        ME.x(size),
        Resolve,
        ME.controls(DRYAD, size),
        ME.casts(NAHIRIS_LITHOFORMING),
        ME.x(sacrificed),
        Resolve,
    ];
    actions.extend([ME.picks(DRYAD)].repeat(usize::from(sacrificed)));
    actions.extend([
        ME.controls(DRYAD, size - sacrificed),
        ME.has(Zone::Hand, SWAMP, sacrificed),
        ME.has_cards(Zone::Hand, sacrificed),
    ]);
    let mut lands = vec![FOREST; 15];
    lands.extend([MOUNTAIN; 2]);
    Scenario::new("Sacrifice Forest Dryads to draw cards")
        .battlefield(P0, lands.leak())
        .hand(P0, &[AWAKEN_THE_WOODS, NAHIRIS_LITHOFORMING])
        .library(P0, &[SWAMP; 8])
        .actions(actions.leak())
}

#[derive(Clone, Copy)]
enum Combat {
    Toxic,
    AddedDamage,
    Growth,
}

fn combat(recipe: Combat, size: u8) -> Scenario {
    let (name, maker, token, extra, damage) = match recipe {
        Combat::Toxic => ("Toxic attackers", MITES.name, MITE.name, None, 1),
        Combat::AddedDamage => (
            "Extra damage with a shield on the attacking player",
            BEARS.name,
            BEAR.name,
            Some(TORCH.name),
            4,
        ),
        Combat::Growth => (
            "Each attacker grows by the damage it dealt",
            BEARS.name,
            BEAR.name,
            Some(GROWTH.name),
            2,
        ),
    };
    let mut lands = vec![names::FOREST; 7];
    lands.extend(extra);
    let mut hand = vec![maker];
    let mut actions = vec![ME.casts(maker), ME.x(size), Resolve];
    if matches!(recipe, Combat::AddedDamage) {
        hand.push(SHIELD.name);
        actions.extend([
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(SHIELD.name),
            Resolve,
        ]);
    }
    actions.extend([advance_to(3, TurnStep::BeginningOfCombat), ME.passes()]);
    actions.extend([ME.attacks_with(token)].repeat(usize::from(size)));
    actions.extend([
        advance_to(3, TurnStep::EndOfCombat),
        ME.controls(token, size),
        THEM.life(30 - damage * i16::from(size)),
    ]);
    match recipe {
        Combat::Toxic => actions.push(THEM.player_counters(CounterKind::Poison, u32::from(size))),
        Combat::AddedDamage => {}
        Combat::Growth => actions.push(ME.counters(token, CounterKind::PlusOne, 2)),
    }
    Scenario::new(name)
        .life(P1, 30)
        .battlefield(P0, lands.leak())
        .hand(P0, hand.leak())
        .library(P0, &[names::FOREST; 3])
        .library(P1, &[names::FOREST; 3])
        .actions(actions.leak())
}

// Declaring one attacker at a time splits a stack. Also play the same combat with
// AttackAll, which keeps it together through damage and is only offered for a stack.
fn attack_together(scenario: &Scenario, size: u8, recipe: Combat) {
    let mut game =
        Live::<Large>::deal(&FIXTURES, scenario).unwrap_or_else(|e| panic!("size {size}: {e}"));
    let mut attacked = false;
    for &action in scenario.actions {
        let action = match action {
            Action::Answer {
                kind: DecisionKind::Attacker,
                pick: Pick::Card { card },
                ..
            } => {
                if attacked {
                    continue;
                }
                attacked = true;
                Action::answer(P0, DecisionKind::Attacker, Pick::AttackAll { card })
            }
            _ => action,
        };
        game.act(action)
            .unwrap_or_else(|e| panic!("{} size {size} {action:?}: {e}", scenario.name));
    }
    if matches!(recipe, Combat::Growth) {
        for &slot in game.state().battlefield() {
            if game.name(slot) == BEAR.name {
                assert_eq!(
                    game.state().counters_of(slot, CounterKind::PlusOne),
                    2,
                    "{} size {size}: counters on each dealer",
                    scenario.name
                );
            }
        }
    }
}

fn compare(cards: &'static CardTable, scenario: &Scenario, size: u8) {
    let batching = plays_alike_with_batches(cards, scenario).unwrap_or_else(|e| {
        if let Some(i) = e.action {
            panic!("size {size}: {e} during {:?}", scenario.actions[i]);
        }
        panic!("{} size {size}: {}", scenario.name, e.message);
    });
    assert_eq!(
        batching == Batching::Alike,
        size > 1,
        "{} size {size}: creating a stack",
        scenario.name
    );
}

#[test]
fn generated_tokens_play_alike_with_and_without_batches() {
    for size in [7, 3, 2, 1] {
        compare(&FIXTURES, &bite(size), size);
        for recipe in [Combat::Toxic, Combat::AddedDamage, Combat::Growth] {
            let scenario = combat(recipe, size);
            compare(&FIXTURES, &scenario, size);
            if size > 1 {
                attack_together(&scenario, size, recipe);
            }
        }
        compare(&CARDS, &sacrifice(size), size);
    }
}

/// The paired games of a board with `census` and one creature that can become a stack.
fn paired(census: &'static CardDef) -> Paired {
    let scenario = Scenario::new("A census of the creatures")
        .battlefield(P0, vec![census.name, BEAR.name].leak());
    paired_games(&FIXTURES, &scenario, 1)
}

#[test]
fn paired_games_report_a_card_that_counts_a_stack_once_and_no_other() {
    let right = paired(&TOKEN_CENSUS);
    let [pair] = right.pairs.as_slice() else {
        panic!("one permanent can be a stack: {right:?}");
    };
    assert_eq!((pair.permanent, &pair.difference), (BEAR.name, &None));

    let wrong = paired(&SLOT_CENSUS);
    let [pair] = wrong.pairs.as_slice() else {
        panic!("one permanent can be a stack: {wrong:?}");
    };
    let difference = pair
        .difference
        .as_ref()
        .expect("the census counts a stack once");
    assert!(
        difference.what.contains("life"),
        "the life totals differ: {difference:?}"
    );
    assert!(!difference.choices.is_empty(), "{difference:?}");
    assert_eq!(
        paired(&SLOT_CENSUS),
        wrong,
        "the same seed plays the same games"
    );
}

#[test]
fn a_board_that_was_not_tested_does_not_read_like_one_that_played_alike() {
    let alike = paired(&TOKEN_CENSUS).summary();
    assert_eq!(
        alike,
        "alike, in 1 pairs; boards: 0 with no permanent to stack, 0 failed"
    );

    let land = Scenario::new("Only a land").battlefield(P0, &[names::FOREST]);
    assert_eq!(
        paired_games(&FIXTURES, &land, 1).summary(),
        "no pair possible; boards: 1 with no permanent to stack, 0 failed"
    );

    let unknown =
        Scenario::new("A card the table does not hold").battlefield(P0, &["No Such Card"]);
    let failed = paired_games(&FIXTURES, &unknown, 1).summary();
    assert!(
        failed.starts_with("failed, with 0 pairs alike; boards: 0 with no permanent to stack, 1 failed, the first: ")
            && failed.contains("No Such Card"),
        "{failed}"
    );
}
