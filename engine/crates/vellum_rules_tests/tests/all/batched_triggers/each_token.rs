//! Abilities that trigger on what happens to each token of a stack of alike ones: each token is a
//! permanent of its own, so it triggers them for itself.

use vellum_card::effect::build::{fight, modify, this, transform};
use vellum_card::{
    Amount, DesignationEffect, KeywordEffect, Modification, Objects, Purpose, Recipients,
};

use super::*;
use vellum_kernel::event::Sink;
use vellum_rules::replacement::event::{self, Reason};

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

/// "Whenever an artifact enters, each creature you control becomes renowned."
static KNIGHTING: CardDef = CardDef {
    tokens: &[&RELIC_TOKEN, &SOLDIER_TOKEN, &ADMIRER_TOKEN],
    ..ench_card!(
        "Test Knighting",
        &[
            Ability::triggered(&ARTIFACT_ENTERS).effect(&Effect::Keyword(
                &KeywordEffect::Designation(DesignationEffect::BecomeRenowned(permanents(
                    CREATURE_YOU_CONTROL
                )))
            ))
        ],
    )
};

/// "Whenever a creature you control becomes renowned, put a +1/+1 counter on it. Whenever a
/// creature you control becomes renowned, you gain 1 life."
static RENOWN_WATCHER: CardDef = ench_card!(
    "Test Renown Watcher",
    &[
        Ability::triggered(&CREATURE_BECOMES_RENOWNED).effect(&add_counters(
            Objects::TriggeredOn,
            CounterKind::PlusOne,
            1
        )),
        Ability::triggered(&CREATURE_BECOMES_RENOWNED).effect(&gain_life(you(), 1)),
    ],
);

/// "Whenever a creature you control becomes renowned, put a +1/+1 counter on this creature."
static ADMIRER_TOKEN: CardDef = creature_card!(
    "Test Admirer Token",
    &[
        Ability::triggered(&CREATURE_BECOMES_RENOWNED).effect(&add_counters(
            Objects::This,
            CounterKind::PlusOne,
            1
        ))
    ],
);

const CREATURE_BECOMES_RENOWNED: Trigger = Trigger::of(
    TriggerEvent::BecomesRenowned,
    Subject::A(CREATURE_YOU_CONTROL),
);

/// "Whenever an artifact enters, this creature fights target creature you don't control."
static BRAWLER_TOKEN: CardDef = creature_card!(
    "Test Brawler Token",
    &[Ability::triggered(&ARTIFACT_ENTERS)
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Whose(&Players::You)),
        ])))
        .effect(&fight(this(), target()))],
);

/// "Whenever a creature you control fights, you gain 1 life."
static FIGHT_WATCHER: CardDef = CardDef {
    tokens: &[&BRAWLER_TOKEN],
    ..ench_card!(
        "Test Fight Watcher",
        &[Ability::triggered(&Trigger::of(
            TriggerEvent::Fights,
            Subject::A(CREATURE_YOU_CONTROL),
        ))
        .effect(&gain_life(you(), 1))],
    )
};

/// A 1/1 with evolve, "Whenever this creature evolves, you gain 1 life" and "Whenever this creature
/// evolves, put a +1/+1 counter on each other creature you control with a +1/+1 counter on it."
static EVOLVING_TOKEN: CardDef = creature_card!(
    "Test Evolving Token",
    &[
        Ability::evolve(),
        Ability::triggered(&Trigger::EVOLVES).effect(&gain_life(you(), 1)),
        Ability::triggered(&Trigger::EVOLVES).effect(&add_counters(
            Objects::Other(&permanents(Filter::All(&[
                CREATURE_YOU_CONTROL,
                Filter::WithCounter(Some(CounterKind::PlusOne)),
            ]))),
            CounterKind::PlusOne,
            1
        )),
    ],
);

static GIANT_TOKEN: CardDef = CardDef {
    name: "Test Giant Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(9),
        toughness: Some(9),
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Whenever an artifact enters, this creature gets +1/+1 until end of turn."
static SWELLING_TOKEN: CardDef = creature_card!(
    "Test Swelling Token",
    &[Ability::triggered(&ARTIFACT_ENTERS).effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))],
);

/// Gives the game the tokens that evolve and the creature that evolves them.
static HATCHERY: CardDef = CardDef {
    tokens: &[&EVOLVING_TOKEN, &GIANT_TOKEN, &SWELLING_TOKEN],
    ..ench_card!("Test Hatchery", &[])
};

/// "Whenever this creature or a creature it's paired with is dealt damage, you gain 1 life."
static FEELER_TOKEN: CardDef = creature_card!(
    "Test Feeler Token",
    &[
        Ability::triggered(&Trigger::is_dealt_damage(Subject::THIS_OR_PARTNER, false))
            .effect(&gain_life(you(), 1))
    ],
);

/// "Whenever an artifact enters, this deals 1 damage to each creature you control."
static QUAKER: CardDef = CardDef {
    tokens: &[&FEELER_TOKEN, &RELIC_TOKEN],
    ..ench_card!(
        "Test Quaker",
        &[
            Ability::triggered(&ARTIFACT_ENTERS).effect(&Effect::DealDamage {
                to: Recipients::Permanents(permanents(CREATURE_YOU_CONTROL)),
                amount: Amount::Fixed(1),
            })
        ],
    )
};

/// "Whenever an artifact enters, each creature connives."
static CALLER: CardDef = CardDef {
    tokens: &[&RELIC_TOKEN, &SOLDIER_TOKEN, &GIANT_TOKEN],
    ..ench_card!(
        "Test Caller",
        &[
            Ability::triggered(&ARTIFACT_ENTERS).effect(&Effect::Keyword(
                &const {
                    KeywordEffect::Connive {
                        objects: Objects::All {
                            zone: Zone::Battlefield,
                            filter: Filter::Types(Types::CREATURE),
                        },
                        count: Amount::Fixed(1),
                    }
                }
            ))
        ],
    )
};

static PERMANENTS: CardTable = CardTable::new(&[
    &QUAKER,
    &LAND,
    &HATCHER,
    &TRANSFORM_WATCHER,
    &GIVER,
    &COUNTER_WATCHER,
    &KNIGHTING,
    &RENOWN_WATCHER,
    &FIGHT_WATCHER,
    &HATCHERY,
    &CALLER,
]);

const DECK: &Decklist = &[
    (2, "Test Quaker"),
    (40, "Test Land"),
    (2, "Test Hatcher"),
    (2, "Test Transform Watcher"),
    (2, "Test Giver"),
    (2, "Test Counter Watcher"),
    (2, "Test Knighting"),
    (2, "Test Renown Watcher"),
    (2, "Test Fight Watcher"),
    (2, "Test Hatchery"),
    (2, "Test Caller"),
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

/// Three tokens in one slot that become renowned are three creatures that did: each makes both
/// abilities trigger once, and each gets the one counter its own trigger puts on it.
#[test]
fn each_token_that_becomes_renowned_triggers_for_itself() {
    let (t, mut s) = large_game_of(&PERMANENTS, DECK);
    let p0 = Seat::P0;
    create_tokens_via_rules(&t, &mut s, p0, &SOLDIER_TOKEN, 3);
    put_card(&t, &mut s, p0, &RENOWN_WATCHER, Zone::Battlefield);
    put_card(&t, &mut s, p0, &KNIGHTING, Zone::Battlefield);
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
    assert_eq!(s.player(p0).life(), 23);
}

/// Two alike tokens in one slot hear themselves and three others become renowned: five events for
/// each of the two, so each gets five counters.
#[test]
fn each_watching_token_hears_each_creature_that_becomes_renowned() {
    let (t, mut s) = large_game_of(&PERMANENTS, DECK);
    let p0 = Seat::P0;
    create_tokens_via_rules(&t, &mut s, p0, &ADMIRER_TOKEN, 2);
    create_tokens_via_rules(&t, &mut s, p0, &SOLDIER_TOKEN, 3);
    put_card(&t, &mut s, p0, &KNIGHTING, Zone::Battlefield);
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
    assert_eq!(given, [(2, 5)]);
}

/// Three alike 1/1 tokens in one slot each fight one of five 1/1 tokens: each fight is between two
/// creatures, so three die on each side, and three of the first player's creatures fought.
#[test]
fn each_token_that_fights_fights_alone() {
    let (t, mut s) = large_game_of(&PERMANENTS, DECK);
    let (p0, p1) = (Seat::P0, Seat::P1);
    create_tokens_via_rules(&t, &mut s, p0, &BRAWLER_TOKEN, 3);
    create_tokens_via_rules(&t, &mut s, p1, &SOLDIER_TOKEN, 5);
    put_card(&t, &mut s, p0, &FIGHT_WATCHER, Zone::Battlefield);
    create_tokens_via_rules(&t, &mut s, p0, &RELIC_TOKEN, 1);
    let _ = decide(&t, &mut s);
    resolve_stack(&t, &mut s);
    let _ = decide(&t, &mut s);
    let creatures = |s: &State<Large>, player| -> u64 {
        (s.battlefield().iter())
            .filter(|&&slot| {
                s.controller(slot) == player && s.derived(slot).types.contains(Types::CREATURE)
            })
            .map(|&slot| s.multiplicity(slot))
            .sum()
    };
    assert_eq!((creatures(&s, p0), creatures(&s, p1)), (0, 2));
    assert_eq!(s.player(p0).life(), 23);
}

/// Three alike tokens in one slot that evolve are three creatures that did (see CR 702.100b), one
/// after another. What the first to evolve makes trigger finds no other creature with a counter, the
/// second gives the first one, and the third gives one to each of the two.
#[test]
fn each_token_that_evolves_triggers_for_itself() {
    let (t, mut s) = large_game_of(&PERMANENTS, DECK);
    let p0 = Seat::P0;
    create_tokens_via_rules(&t, &mut s, p0, &EVOLVING_TOKEN, 3);
    create_tokens_via_rules(&t, &mut s, p0, &GIANT_TOKEN, 1);
    let _ = decide(&t, &mut s);
    resolve_stack(&t, &mut s);
    let mut given: Vec<_> = (s.battlefield().iter())
        .map(|&slot| {
            (
                s.counters_of(slot, CounterKind::PlusOne),
                s.multiplicity(slot),
            )
        })
        .filter(|&(counters, _)| counters != 0)
        .collect();
    given.sort_unstable();
    assert_eq!(given, [(1, 1), (2, 1), (3, 1)]);
    assert_eq!(s.player(p0).life(), 23);
}

/// Three alike tokens in one slot are dealt damage at once. None is paired, so each triggers for
/// itself alone, not for the others of its stack.
#[test]
fn each_unpaired_token_dealt_damage_triggers_for_itself_alone() {
    let (t, mut s) = large_game_of(&PERMANENTS, DECK);
    let p0 = Seat::P0;
    create_tokens_via_rules(&t, &mut s, p0, &FEELER_TOKEN, 3);
    put_card(&t, &mut s, p0, &QUAKER, Zone::Battlefield);
    create_tokens_via_rules(&t, &mut s, p0, &RELIC_TOKEN, 1);
    let _ = decide(&t, &mut s);
    resolve_stack(&t, &mut s);
    assert_eq!(s.player(p0).life(), 23);
}

/// Three alike tokens in one slot and one other creature connive four times, whichever their
/// controller picks first.
#[test]
fn each_token_that_connives_connives_alone() {
    for stack_first in [true, false] {
        let (t, mut s) = large_game_of(&PERMANENTS, DECK);
        let p0 = Seat::P0;
        create_tokens_via_rules(&t, &mut s, p0, &SOLDIER_TOKEN, 3);
        create_tokens_via_rules(&t, &mut s, p0, &GIANT_TOKEN, 1);
        put_card(&t, &mut s, p0, &CALLER, Zone::Battlefield);
        create_tokens_via_rules(&t, &mut s, p0, &RELIC_TOKEN, 1);
        let _ = decide(&t, &mut s);
        let library = s.library(p0).len();
        let mut x = Scratch::new();
        while !s.stack().is_empty() || !s.triggers().is_empty() {
            let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
                panic!("the game ended while resolving the stack");
            };
            let choice = (d.prompt.purpose == Purpose::Choose).then(|| {
                (0..d.len()).map(Choice::at).find(|&c| {
                    let slot = d.candidates.object(c).expect("a creature");
                    (s.multiplicity(slot) > 1) == stack_first
                })
            });
            apply(
                &mut s,
                &t,
                &mut x,
                &mut Replay,
                choice.flatten().unwrap_or(Choice(0)),
            );
        }
        assert_eq!(library - s.library(p0).len(), 4, "{stack_first}");
    }
}

/// Tokens that leave their stack while its triggers wait take their own triggers with them: of
/// three, one dies and one is taken off alone, as by tapping it, and each of the two left gets
/// its own pumps and no other's.
#[test]
fn tokens_that_leave_a_stack_take_their_triggers() {
    for (artifacts, placed) in [(1, false), (1, true), (2, true)] {
        let (t, mut s) = large_game_of(&PERMANENTS, DECK);
        let p0 = Seat::P0;
        create_tokens_via_rules(&t, &mut s, p0, &SWELLING_TOKEN, 3);
        let stack = (s.battlefield().iter().copied())
            .find(|&slot| s.multiplicity(slot) == 3)
            .unwrap();
        for _ in 0..artifacts {
            create_tokens_via_rules(&t, &mut s, p0, &RELIC_TOKEN, 1);
        }
        if placed {
            let _ = decide(&t, &mut s);
        }
        let sink = &mut Sink::off();
        let dies = s.split_token_stack(sink, stack, 1).unwrap();
        event::move_one(&mut s, &t, sink, dies, Zone::Graveyard, Reason::Destroy).unwrap();
        let apart = s.split_token_stack(sink, stack, 1).unwrap();
        resolve_stack(&t, &mut s);
        let powers = [s.power(&t, stack), s.power(&t, apart)];
        assert_eq!(powers, [1 + artifacts; 2], "{artifacts} {placed}");
        s.check_invariants(&t).unwrap();
    }
}
