//! The rollout policy's score for an activated ability whose cost sacrifices a land: 0, so a
//! rollout never sacrifices its lands for a little life, unless the activating player controls
//! a permanent that triggers when they sacrifice a land.

use std::sync::LazyLock;

use vellum_cards::{CARDS, names};
use vellum_engine::card::{
    Ability, Amount, CardDef, CardShape, Cost, CostPart, Effect, Face, ManaCost, Players, Subject,
    Subtype, Subtypes, Trigger, Types,
};
use vellum_engine::filter::Filter;
use vellum_engine::{
    CardTable, Choice, Format, GameTable, Opt, Profile, Replay, Scratch, Seat, State, Step,
    TurnStep, Zone, next, observe,
};
use vellum_search::RolloutPolicy;

const LANDS: Filter = Filter::Types(Types::LAND);
const FOREST: Filter = Filter::Subtype(Subtype::Forest);
const SWAMP: Filter = Filter::Subtype(Subtype::Swamp);
const ELF: Filter = Filter::Subtype(Subtype::Elf);

/// "Sacrifice a land: You gain 2 life."
static ORB: CardDef = CardDef {
    name: "Test Land Orb",
    shape: CardShape::Single,
    tokens: &[],
    faces: &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::activated(Cost::part(&CostPart::sacrifice(LANDS))).effect(&Effect::GainLife {
                player: Players::You,
                amount: Amount::Fixed(2),
            }),
        ])],
};

/// "Sacrifice a Forest: You gain 2 life."
static FOREST_ORB: CardDef = CardDef {
    name: "Test Forest Orb",
    shape: CardShape::Single,
    tokens: &[],
    faces: &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::activated(Cost::part(&CostPart::sacrifice(FOREST))).effect(
                &Effect::GainLife {
                    player: Players::You,
                    amount: Amount::Fixed(2),
                },
            ),
        ])],
};

/// "Sacrifice a Swamp and a Forest: You gain 2 life."
static SWAMP_FOREST_ORB: CardDef = CardDef {
    name: "Test Swamp Forest Orb",
    shape: CardShape::Single,
    tokens: &[],
    faces: &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::activated(Cost::of_parts(&[CostPart::sacrifice_one_of_each(&[
                SWAMP, FOREST,
            ])]))
            .effect(&Effect::GainLife {
                player: Players::You,
                amount: Amount::Fixed(2),
            }),
        ])],
};

/// "Sacrifice an Elf: You gain 2 life."
static ELF_ORB: CardDef = CardDef {
    name: "Test Elf Orb",
    shape: CardShape::Single,
    tokens: &[],
    faces: &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::activated(Cost::part(&CostPart::sacrifice(ELF))).effect(&Effect::GainLife {
                player: Players::You,
                amount: Amount::Fixed(2),
            }),
        ])],
};

/// "Elf" 1/1 creature used to test that a creature subtype is not treated as a land.
static TEST_ELF: CardDef = CardDef {
    name: "Test Elf",
    shape: CardShape::Single,
    tokens: &[],
    faces: &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[Subtype::Elf]))
        .power_toughness(1, 1)],
};

/// "Whenever you sacrifice a land, you gain 1 life."
static REWARD: CardDef = CardDef {
    name: "Test Land Reward",
    shape: CardShape::Single,
    tokens: &[],
    faces: &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(
            &const { Trigger::sacrifices(Players::You, Subject::A(LANDS)) },
        )
        .effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Fixed(1),
        })])],
};

/// The policy's score for activating `orb` in the starting player's main phase, with `on_field`
/// placed on the battlefield (and the Reward too when `rewarded`).
fn sacrifice_score(orb: &'static CardDef, on_field: &[&'static str], rewarded: bool) -> i32 {
    static TEST_CARDS: &[&CardDef] = &[
        &ORB,
        &FOREST_ORB,
        &SWAMP_FOREST_ORB,
        &ELF_ORB,
        &TEST_ELF,
        &REWARD,
    ];
    static WITH_ORBS: LazyLock<CardTable> =
        LazyLock::new(|| CardTable::overriding(&CARDS, TEST_CARDS));
    let mut deck = vec![(1, orb.name), (1, REWARD.name), (20, names::PLAINS)];
    for &name in on_field {
        deck.push((1, name));
    }
    let t = GameTable::new(Format::CONSTRUCTED, &WITH_ORBS, [&deck, &deck]).unwrap();
    let mut s: State = State::new(&t, 0, Profile::SMART).unwrap();
    s.board().begin_at(3, Seat::P0, TurnStep::PrecombatMain);
    let mut remaining = on_field.to_vec();
    for slot in s.library(Seat::P0).to_vec() {
        let name = s.definition_name(&t, slot);
        let placed = if name == orb.name || (rewarded && name == REWARD.name) {
            true
        } else if let Some(pos) = remaining.iter().position(|&wanted| wanted == name) {
            remaining.swap_remove(pos);
            true
        } else {
            false
        };
        if placed {
            s.board().place(slot, Zone::Battlefield).unwrap();
        }
    }
    assert!(
        remaining.is_empty(),
        "missing battlefield cards: {remaining:?}"
    );
    let mut x = Scratch::new();
    let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("the game ended");
    };
    let policy = RolloutPolicy::new(&t);
    let obs = observe(&s, &t, &mut x, d.decider);
    let scores = policy.scores(&t, obs, &d);
    let activate = (0..d.len())
        .find(|&i| {
            matches!(
                d.candidates.option(Choice(i as u16)),
                Some(Opt::Activate { .. })
            )
        })
        .expect("the Orb's ability is offered");
    scores[activate].expect("the activation is scored")
}

#[test]
fn a_land_sacrifice_scores_zero_without_a_listener_and_as_any_activation_with_one() {
    let plains = &[names::PLAINS, names::PLAINS, names::PLAINS];
    assert_eq!(sacrifice_score(&ORB, plains, false), 0);
    assert!(sacrifice_score(&ORB, plains, true) > 0);
}

#[test]
fn a_land_subtype_sacrifice_scores_zero_without_a_listener_and_nonzero_with_one() {
    let forests = &[names::FOREST, names::FOREST];
    assert_eq!(sacrifice_score(&FOREST_ORB, forests, false), 0);
    assert!(sacrifice_score(&FOREST_ORB, forests, true) > 0);
}

#[test]
fn a_sacrifice_one_of_each_land_subtype_scores_zero_without_a_listener_and_nonzero_with_one() {
    let lands = &[names::SWAMP, names::FOREST];
    assert_eq!(sacrifice_score(&SWAMP_FOREST_ORB, lands, false), 0);
    assert!(sacrifice_score(&SWAMP_FOREST_ORB, lands, true) > 0);
}

#[test]
fn a_creature_subtype_sacrifice_is_not_treated_as_a_land_sacrifice() {
    assert!(sacrifice_score(&ELF_ORB, &[TEST_ELF.name], false) > 0);
}
