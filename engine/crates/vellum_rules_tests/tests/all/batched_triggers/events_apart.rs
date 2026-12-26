//! Batched triggers whose resolutions are told apart: by an ability that triggers on each life
//! gain, by an effect that adds to each, by one that counts the permanents already there, and by an
//! ability that triggers on all the damage its source deals at one time.

use super::*;

/// "If you would gain life, you gain that much life plus 1 instead."
static ADDER: CardDef = ench_card!(
    "Test Adder",
    &[Ability::replacing(
        &vellum_card::Replacement::plus_life_gained(Players::You, 1)
    )],
);

/// "Each other creature you control enters with an additional +1/+1 counter on it for each
/// creature you already control."
static MUSTER: CardDef = creature_card!(
    "Test Muster",
    &[Ability::replacing(
        &vellum_card::Replacement::others_enter_with_counters(
            &CREATURE_YOU_CONTROL,
            CounterKind::PlusOne,
            &Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: CREATURE_YOU_CONTROL,
            }),
        )
    )],
);

/// "Whenever you gain life, put a +1/+1 counter on this creature."
static GAIN_COUNTER: CardDef = creature_card!(
    "Test Gain Counter",
    &[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            Objects::This,
            CounterKind::PlusOne,
            1
        ))
    ],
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

/// "Whenever an artifact enters, create a Soldier creature token."
static RECRUITER: CardDef = CardDef {
    tokens: &[&SOLDIER_TOKEN, &RELIC_TOKEN],
    ..creature_card!(
        "Test Recruiter",
        &[Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::A(Filter::Types(Types::ARTIFACT)),
        ))
        .effect(&create_tokens(you(), &SOLDIER_TOKEN, 1))],
    )
};

/// "Whenever an artifact enters, this creature deals 1 damage to each creature. Whenever this
/// creature deals damage to one or more creatures, put a +1/+1 counter on it. Whenever this creature
/// deals 2 or more damage, put a -1/-1 counter on it."
static SCORCHER: CardDef =
    CardDef {
        name: "Test Scorcher",
        shape: Shape::Single,
        faces: &[Face {
            types: Types::CREATURE,
            power: Some(1),
            toughness: Some(9),
            abilities: &[
                Ability::triggered(&Trigger::of(
                    TriggerEvent::Enters,
                    Subject::A(Filter::Types(Types::ARTIFACT)),
                ))
                .effect(&Effect::DealDamage {
                    to: vellum_card::Recipients::Permanents(
                        vellum_card::effect::build::permanents(Filter::Types(Types::CREATURE)),
                    ),
                    amount: Amount::Fixed(1),
                }),
                Ability::triggered(&Trigger::deals_damage_to_one_or_more(
                    Subject::This,
                    vellum_card::Dealing::Any,
                    &Filter::Types(Types::CREATURE),
                ))
                .effect(&add_counters(Objects::This, CounterKind::PlusOne, 1)),
                Ability::triggered(&Trigger::deals_at_least(Subject::This, 2))
                    .effect(&add_counters(Objects::This, CounterKind::MinusOne, 1)),
            ],
            ..Face::EMPTY
        }],
        tokens: &[&RELIC_TOKEN],
    };

static PERMANENTS: CardTable = CardTable::new(&[
    &LAND,
    &SOUL_WARDEN,
    &ADDER,
    &GAIN_COUNTER,
    &MUSTER,
    &RECRUITER,
    &SCORCHER,
]);

/// Triggers that resolve together each gain life as an event of their own, so an ability that
/// triggers on gaining life triggers once for each.
#[test]
fn every_trigger_of_a_batch_is_a_life_gain_event() {
    let (t, mut s) = large_game_of(
        &PERMANENTS,
        &[
            (40, "Test Land"),
            (4, "Test Soul Warden"),
            (1, "Test Recruiter"),
            (4, "Test Gain Counter"),
        ],
    );
    let p0 = Seat::P0;
    put_card(&t, &mut s, p0, &SOUL_WARDEN, Zone::Battlefield);
    let listener = put_card(&t, &mut s, p0, &GAIN_COUNTER, Zone::Battlefield);
    create_tokens_via_rules(&t, &mut s, p0, &SOLDIER_TOKEN, 1_000);
    let _ = decide(&t, &mut s);
    resolve_stack(&t, &mut s);
    assert_eq!(s.player(p0).life(), 1_020);
    assert_eq!(s.counters_of(listener, CounterKind::PlusOne), 1_000);
}

/// Three Recruiters' triggers resolve as one after another beside a permanent that counts the
/// creatures already there: each Soldier counts the one before it.
#[test]
fn tokens_of_a_batch_count_the_tokens_made_before_them() {
    let (t, mut s) = large_game_of(
        &PERMANENTS,
        &[(40, "Test Land"), (4, "Test Recruiter"), (4, "Test Muster")],
    );
    let p0 = Seat::P0;
    create_tokens_via_rules(&t, &mut s, p0, &RECRUITER, 3);
    put_card(&t, &mut s, p0, &MUSTER, Zone::Battlefield);
    create_tokens_via_rules(&t, &mut s, p0, &RELIC_TOKEN, 1);
    let _ = decide(&t, &mut s);
    resolve_stack(&t, &mut s);
    assert_eq!(total_by_name(&t, &s, SOLDIER_TOKEN.name), 3);
    let mut counters: Vec<_> = (s.battlefield().iter())
        .filter(|&&slot| s.definition_name(&t, slot) == SOLDIER_TOKEN.name)
        .map(|&slot| s.counters_of(slot, CounterKind::PlusOne))
        .collect();
    counters.sort_unstable();
    // The Muster, the three Recruiters, and each Soldier before it.
    assert_eq!(counters, [4, 5, 6]);
}

/// Each of many like triggers gains life as an event of its own, so an effect that adds 1 adds it
/// to each.
#[test]
fn an_added_life_is_gained_for_every_trigger_of_a_batch() {
    let (t, mut s) = large_game_of(
        &PERMANENTS,
        &[
            (40, "Test Land"),
            (4, "Test Soul Warden"),
            (1, "Test Recruiter"),
            (4, "Test Adder"),
        ],
    );
    let p0 = Seat::P0;
    put_card(&t, &mut s, p0, &SOUL_WARDEN, Zone::Battlefield);
    put_card(&t, &mut s, p0, &ADDER, Zone::Battlefield);
    create_tokens_via_rules(&t, &mut s, p0, &SOLDIER_TOKEN, 1_000);
    let _ = decide(&t, &mut s);
    resolve_stack(&t, &mut s);
    assert_eq!(s.player(p0).life(), 2_020);
}

/// Three like triggers of one creature each deal 1 damage, at three times: "one or more creatures"
/// counts three, and "2 or more damage" none.
#[test]
fn every_trigger_of_a_batch_deals_its_damage_at_its_own_time() {
    let (t, mut s) = large_game_of(&PERMANENTS, &[(40, "Test Land"), (1, "Test Scorcher")]);
    let p0 = Seat::P0;
    let scorcher = put_card(&t, &mut s, p0, &SCORCHER, Zone::Battlefield);
    create_tokens_via_rules(&t, &mut s, p0, &RELIC_TOKEN, 3);
    let _ = decide(&t, &mut s);
    resolve_stack(&t, &mut s);
    assert_eq!(s.counters_of(scorcher, CounterKind::PlusOne), 3);
    assert_eq!(s.counters_of(scorcher, CounterKind::MinusOne), 0);
}
