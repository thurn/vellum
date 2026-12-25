//! Abilities that trigger on what happens to each token of a stack of alike ones: each token is a
//! permanent of its own, so it triggers them for itself.

use vellum_card::effect::build::transform;

use super::*;

const ARTIFACT_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::Types(Types::ARTIFACT)),
);

static RELIC_TOKEN: CardDef = CardDef {
    name: "Test Relic Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A token that is an artifact on its front face and a 1/1 creature on its back face.
static COCOON_TOKEN: CardDef = CardDef {
    name: "Test Cocoon Token",
    shape: Shape::Transforming,
    faces: &[
        Face {
            types: Types::ARTIFACT,
            ..Face::EMPTY
        },
        Face {
            types: Types::CREATURE,
            power: Some(1),
            toughness: Some(1),
            ..Face::EMPTY
        },
    ],
    tokens: &[],
};

/// "Whenever an artifact enters, transform each artifact."
static HATCHER: CardDef = CardDef {
    tokens: &[&COCOON_TOKEN, &RELIC_TOKEN, &SOLDIER_TOKEN],
    ..ench_card!(
        "Test Hatcher",
        &[Ability::triggered(&ARTIFACT_ENTERS)
            .effect(&transform(permanents(Filter::Types(Types::ARTIFACT))))],
    )
};

/// "Whenever a creature you control transforms, put a +1/+1 counter on it."
static TRANSFORM_WATCHER: CardDef = ench_card!(
    "Test Transform Watcher",
    &[
        Ability::triggered(&Trigger::transforms(Subject::A(CREATURE_YOU_CONTROL)))
            .effect(&add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 1))
    ],
);

/// "Whenever an artifact enters, put a +1/+1 counter on each creature you control."
static GIVER: CardDef = CardDef {
    tokens: &[&RELIC_TOKEN, &SOLDIER_TOKEN],
    ..ench_card!(
        "Test Giver",
        &[Ability::triggered(&ARTIFACT_ENTERS).effect(&add_counters(
            permanents(CREATURE_YOU_CONTROL),
            CounterKind::PlusOne,
            1
        ))],
    )
};

/// "Whenever one or more +1/+1 counters are put on another creature you control, you gain 1 life."
static COUNTER_WATCHER: CardDef = creature_card!(
    "Test Counter Watcher",
    &[Ability::triggered(
        &const {
            Trigger::counters_put(
                Some(CounterKind::PlusOne),
                Subject::Another(CREATURE_YOU_CONTROL),
            )
            .batched()
        }
    )
    .effect(&gain_life(you(), 1))],
);

static PERMANENTS: CardTable = CardTable::new(&[
    &LAND,
    &HATCHER,
    &TRANSFORM_WATCHER,
    &GIVER,
    &COUNTER_WATCHER,
]);

const DECK: &Decklist = &[
    (40, "Test Land"),
    (2, "Test Hatcher"),
    (2, "Test Transform Watcher"),
    (2, "Test Giver"),
    (2, "Test Counter Watcher"),
];

/// Three tokens in one slot that transform are three creatures that transformed, and each gets the
/// one counter its own trigger puts on it, not those of the others.
#[test]
fn each_token_that_transforms_gets_its_own_counter() {
    let (t, mut s) = large_game_of(&PERMANENTS, DECK);
    let p0 = Seat::P0;
    create_tokens_via_rules(&t, &mut s, p0, &COCOON_TOKEN, 3);
    put_card(&t, &mut s, p0, &TRANSFORM_WATCHER, Zone::Battlefield);
    put_card(&t, &mut s, p0, &HATCHER, Zone::Battlefield);
    create_tokens_via_rules(&t, &mut s, p0, &RELIC_TOKEN, 1);
    let _ = decide(&t, &mut s);
    resolve_stack(&t, &mut s);
    let given: Vec<_> = (s.battlefield().iter())
        .map(|&slot| {
            (
                s.multiplicity(slot),
                s.counters_of(slot, CounterKind::PlusOne),
            )
        })
        .filter(|&(_, counters)| counters != 0)
        .collect();
    assert_eq!(given, [(3, 1)]);
}

/// Five tokens in one slot given counters by one instruction are five permanents given counters.
#[test]
fn each_token_given_counters_triggers_a_one_or_more_ability() {
    let (t, mut s) = large_game_of(&PERMANENTS, DECK);
    let p0 = Seat::P0;
    create_tokens_via_rules(&t, &mut s, p0, &SOLDIER_TOKEN, 5);
    put_card(&t, &mut s, p0, &COUNTER_WATCHER, Zone::Battlefield);
    put_card(&t, &mut s, p0, &GIVER, Zone::Battlefield);
    create_tokens_via_rules(&t, &mut s, p0, &RELIC_TOKEN, 1);
    let _ = decide(&t, &mut s);
    resolve_stack(&t, &mut s);
    assert_eq!(s.player(p0).life(), 25);
}
