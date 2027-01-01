//! Counters of any kind ([CR 122.1]): "Counters with the same name or description are
//! interchangeable." A filter "with a counter on it", an effect that removes counters of any
//! kind or "up to" a number of them, and a cost "Remove a counter from this creature", whose
//! player chooses the kind of each counter where there is more than one kind
//! ([`Purpose::RemoveCounterKind`]).
//!
//! [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221

use vellum_card::effect::build::{
    add_counters_of_choice, destroy, double_each_kind_of_counter, gain_life, permanents,
    remove_any_counters, remove_up_to_counters, repeat_placed_counters, sequence, target,
    with_saved_count, you,
};
use vellum_card::filter::with_any_counter;
use vellum_card::{
    Ability, Amount, CardDef, ChoiceEffect, Cost, CostPart, CounterChoice, CounterEffect, Effect,
    Face, Filter, LayerSpec, Modification, ObjectAbility, Objects, Players, Purpose, Subject,
    Subtype, TargetKind, TargetSpec, Trigger, Types,
};

use super::LAND;
use super::cast::{BEAR, Game, cast, index_of, object_index};
use crate::facade::ids::Slot;
use crate::facade::state::{CounterKind, Zone, ZoneKey};
use crate::facade::{CardTable, Decision, DecisionKind, Decklist, Opt, Profile};

const NO_COUNTERS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&with_any_counter()),
]);

/// Heartless Act's first mode: "Destroy target creature with no counters on it."
static ACT: CardDef = vellum_card::definition::card(
    "Test Heartless",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::permanent(NO_COUNTERS))
            .effect(&destroy(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// Heartless Act's second mode: "Remove up to three counters from target creature."
static UP_TO: CardDef = vellum_card::definition::card(
    "Test Up To",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&remove_up_to_counters(target(), None, 3))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Remove two counters from target creature."
static TWO: CardDef = vellum_card::definition::card(
    "Test Two",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&remove_any_counters(target(), 2))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static ONE: [CostPart; 1] = [CostPart::remove_any()];
static TWO_PARTS: [CostPart; 1] = [CostPart::remove_any_n(2)];

/// "Remove a counter from this creature: You gain 1 life." and "Remove two counters from this
/// creature: You gain 2 life." Also "When the last time counter is removed from this
/// creature, you gain 5 life."
static MARE: CardDef = vellum_card::definition::card(
    "Test Mare",
    &[Face {
        types: Types::CREATURE,
        power: Some(4),
        toughness: Some(5),
        abilities: &[
            Ability::activated(Cost::of_parts(&ONE)).effect(&gain_life(you(), 1)),
            Ability::activated(Cost::of_parts(&TWO_PARTS)).effect(&gain_life(you(), 2)),
            Ability::triggered(&const { Trigger::last_counter_removed(CounterKind::Time) })
                .effect(&gain_life(you(), 5)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static REMOVE_ANY_KINDS: CardDef = vellum_card::definition::card(
    "Test Remove Any Kinds",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&sequence(&[
            Effect::Choice(ChoiceEffect::Counters(CounterChoice::RemoveAnyKindsAmong {
                among: permanents(Filter::Any),
            })),
            with_saved_count(
                &Amount::ThatMany,
                &sequence(&[
                    Effect::Draw {
                        player: you(),
                        count: Amount::Carried,
                    },
                    Effect::LoseLife {
                        player: you(),
                        amount: Amount::Carried,
                    },
                ]),
            ),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static DOUBLE_EACH: CardDef = vellum_card::definition::card(
    "Test Double Each",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&double_each_kind_of_counter(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static REMOVE_UP_TO_AMONG: CardDef = vellum_card::definition::card(
    "Test Remove Up To Among",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&sequence(&[
            Effect::Choice(ChoiceEffect::Counters(CounterChoice::RemoveUpToAmong {
                among: permanents(Filter::Any),
                kind: CounterKind::Stun,
                max: 3,
            })),
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Put your choice of a +1/+1 counter or two charge counters on up to one target creature."
static CHOICE_SPELL: CardDef = vellum_card::definition::card(
    "Test Choice Counters",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&add_counters_of_choice(
                target(),
                &[(CounterKind::PlusOne, 1), (CounterKind::Charge, 2)],
            ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// Aura whose enters trigger draws a card for each tapped creature enchanted creature's controller
/// controls.
static TAPPED_CONTROLLER_AURA: CardDef = vellum_card::definition::card(
    "Test Controller Count Aura",
    &[Face {
        types: Types::ENCHANTMENT,
        subtypes: vellum_card::SubtypeWords::new(vellum_card::Subtypes::of(&[Subtype::Aura])),
        abilities: &[
            Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]))),
            Ability::triggered(&Trigger::ENTERS).effect(&Effect::Draw {
                player: you(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Tapped,
                    Filter::Whose(&Players::ControllerOf(Objects::AttachedTo)),
                ]))),
            }),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Whenever an opponent puts one or more counters on a creature they control, they put the same
/// number and kind of counters on this creature."
static COPYCAT: CardDef = vellum_card::definition::card(
    "Test Copycat",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::triggered(
            &const {
                Trigger::counters_put(
                    None,
                    Subject::A(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::ThatPlayer),
                    ])),
                )
                .whose(Players::EachOpponent)
                .batched()
            },
        )
        .effect(&repeat_placed_counters(Objects::This))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Put two +1/+1 counters and a stun counter on target creature."
static MIXED: CardDef = vellum_card::definition::card(
    "Test Mixed",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::Counters(CounterEffect::AddCounterKinds {
                objects: target(),
                kinds: &[(CounterKind::PlusOne, 2), (CounterKind::Stun, 1)],
            }))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &ACT,
    &UP_TO,
    &TWO,
    &MARE,
    &REMOVE_ANY_KINDS,
    &REMOVE_UP_TO_AMONG,
    &DOUBLE_EACH,
    &CHOICE_SPELL,
    &TAPPED_CONTROLLER_AURA,
    &COPYCAT,
    &MIXED,
]);

const DECK: &Decklist = &[
    (24, LAND.name),
    (4, BEAR.name),
    (2, ACT.name),
    (2, UP_TO.name),
    (2, TWO.name),
    (4, MARE.name),
    (2, REMOVE_ANY_KINDS.name),
    (2, REMOVE_UP_TO_AMONG.name),
    (2, DOUBLE_EACH.name),
    (4, CHOICE_SPELL.name),
    (2, TAPPED_CONTROLLER_AURA.name),
    (2, COPYCAT.name),
    (2, MIXED.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Gives the permanent in `slot` `n` counters of `kind`, matching no trigger.
fn hold(g: &mut Game, slot: Slot, kind: CounterKind, n: u8) {
    let object = g.s.current(g.s.object_ref(slot)).unwrap();
    let _added = g.s.add_counters(object, kind, n, false).unwrap();
}

fn counters(g: &Game, slot: Slot, kind: CounterKind) -> i64 {
    vellum_kernel::Number::to_i64(g.s.counters_of(slot, kind))
}

/// The kinds a [`Purpose::RemoveCounterKind`] question offers, and whether it offers Done.
fn offered(d: &Decision) -> (Vec<CounterKind>, bool) {
    assert_eq!(d.prompt.purpose, Purpose::RemoveCounterKind, "{d:?}");
    assert_eq!(d.kind, DecisionKind::Mode);
    let mut kinds = Vec::new();
    let mut done = false;
    for i in 0..d.len() {
        match d.candidates.option(crate::facade::Choice(i as u16)) {
            Some(Opt::Number(n)) => kinds.push(CounterKind::ALL[usize::from(n)]),
            Some(Opt::Done) => done = true,
            other => panic!("unexpected option {other:?}"),
        }
    }
    (kinds, done)
}

fn remove(kind: CounterKind) -> Opt {
    Opt::Number(kind as u8)
}

/// Casts the instant `name` of `me`'s at `target`, the only creature it can target or one
/// the player picks.
fn cast_at(g: &mut Game, name: &str, target: Slot) {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    let d = g.current();
    if d.kind != DecisionKind::Priority {
        g.choose(object_index(&d, target).expect("the target offered"));
    }
}

/// Passes priority until the stack is empty or a player is asked something other than
/// priority.
fn resolve(g: &mut Game) {
    while !g.s.stack().is_empty() {
        let d = g.current();
        if d.kind != DecisionKind::Priority {
            return;
        }
        g.choose(crate::facade::Choice(0));
    }
}

#[test]
fn a_creature_with_any_counter_is_not_a_creature_with_no_counters() {
    let mut g = game();
    let stunned = g.give(g.them, BEAR.name, Zone::Battlefield);
    hold(&mut g, stunned, CounterKind::Stun, 1);
    let spell = g.give(g.me, ACT.name, Zone::Hand);
    assert!(
        !g.offers_cast(spell),
        "no creature without counters to target"
    );
    let bare = g.give(g.them, BEAR.name, Zone::Battlefield);
    assert!(g.offers_cast(spell));
    g.pick(cast(spell));
    resolve(&mut g);
    assert_eq!(g.s.object(bare).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(stunned).zone(), Zone::Battlefield);
}

#[test]
fn a_counter_put_in_response_makes_the_target_illegal() {
    let mut g = game();
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    cast_at(&mut g, ACT.name, bear);
    hold(&mut g, bear, CounterKind::PlusOne, 1);
    resolve(&mut g);
    assert!(g.s.stack().is_empty());
    assert_eq!(g.s.object(bear).zone(), Zone::Battlefield);
}

#[test]
fn up_to_removes_the_kinds_chosen_then_stops() {
    let mut g = game();
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    hold(&mut g, bear, CounterKind::PlusOne, 2);
    hold(&mut g, bear, CounterKind::Stun, 1);
    cast_at(&mut g, UP_TO.name, bear);
    resolve(&mut g);
    let d = g.decide();
    assert_eq!(d.player, g.me, "the spell's controller chooses");
    assert_eq!(
        offered(&d),
        (vec![CounterKind::PlusOne, CounterKind::Stun], true)
    );
    g.pick(remove(CounterKind::Stun));
    let d = g.decide();
    assert_eq!(offered(&d), (vec![CounterKind::PlusOne], true));
    g.pick(remove(CounterKind::PlusOne));
    g.pick(Opt::Done);
    assert_eq!(counters(&g, bear, CounterKind::Stun), 0);
    assert_eq!(counters(&g, bear, CounterKind::PlusOne), 1);
}

#[test]
fn up_to_three_takes_three_of_five() {
    let mut g = game();
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    hold(&mut g, bear, CounterKind::PlusOne, 5);
    cast_at(&mut g, UP_TO.name, bear);
    resolve(&mut g);
    for _ in 0..3 {
        let d = g.decide();
        assert_eq!(offered(&d), (vec![CounterKind::PlusOne], true));
        g.pick(remove(CounterKind::PlusOne));
    }
    assert_eq!(counters(&g, bear, CounterKind::PlusOne), 2);
    assert_eq!(g.current().kind, DecisionKind::Priority);
}

#[test]
fn one_kind_is_removed_without_a_question() {
    let mut g = game();
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    hold(&mut g, bear, CounterKind::PlusOne, 1);
    cast_at(&mut g, TWO.name, bear);
    resolve(&mut g);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(counters(&g, bear, CounterKind::PlusOne), 0);
}

fn activate(slot: Slot, ability: u8) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(ability),
    }
}

#[test]
fn a_cost_with_one_kind_asks_nothing() {
    let mut g = game();
    let mare = g.give(g.me, MARE.name, Zone::Battlefield);
    hold(&mut g, mare, CounterKind::MinusOne, 3);
    g.pick(activate(mare, 1));
    assert_eq!(counters(&g, mare, CounterKind::MinusOne), 1);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    resolve(&mut g);
    assert_eq!(g.s.player(g.me).life(), 22);
}

#[test]
fn a_cost_with_two_kinds_asks_which() {
    let mut g = game();
    let mare = g.give(g.me, MARE.name, Zone::Battlefield);
    hold(&mut g, mare, CounterKind::MinusOne, 1);
    hold(&mut g, mare, CounterKind::PlusOne, 2);
    g.pick(activate(mare, 1));
    let d = g.decide();
    assert_eq!(
        offered(&d),
        (vec![CounterKind::PlusOne, CounterKind::MinusOne], false)
    );
    g.pick(remove(CounterKind::MinusOne));
    // One kind is left, so the second counter goes without a question.
    assert_eq!(counters(&g, mare, CounterKind::MinusOne), 0);
    assert_eq!(counters(&g, mare, CounterKind::PlusOne), 1);
    resolve(&mut g);
    assert_eq!(g.s.player(g.me).life(), 22);
}

#[test]
fn a_cost_needs_as_many_counters_in_all() {
    let mut g = game();
    let mare = g.give(g.me, MARE.name, Zone::Battlefield);
    hold(&mut g, mare, CounterKind::PlusOne, 1);
    let d = g.current();
    assert!(index_of(&d, activate(mare, 0)).is_some());
    assert!(index_of(&d, activate(mare, 1)).is_none());
}

#[test]
fn removing_the_last_time_counter_still_triggers() {
    let mut g = game();
    let mare = g.give(g.me, MARE.name, Zone::Battlefield);
    hold(&mut g, mare, CounterKind::Time, 1);
    hold(&mut g, mare, CounterKind::PlusOne, 1);
    g.pick(activate(mare, 0));
    g.pick(remove(CounterKind::Time));
    resolve(&mut g);
    assert_eq!(
        g.s.player(g.me).life(),
        26,
        "1 from the ability, 5 from the trigger"
    );
}

#[test]
fn remove_any_kinds_among_mixes_kinds_across_permanents_and_snapshots_count() {
    let mut g = game();
    let a = g.give(g.me, BEAR.name, Zone::Battlefield);
    let b = g.give(g.them, BEAR.name, Zone::Battlefield);
    hold(&mut g, a, CounterKind::Stun, 1);
    hold(&mut g, a, CounterKind::Charge, 1);
    hold(&mut g, b, CounterKind::Charge, 2);
    let hand_before = g.s.zone(ZoneKey::Of(g.me, Zone::Hand)).count();
    let spell = g.give(g.me, REMOVE_ANY_KINDS.name, Zone::Hand);
    g.pick(cast(spell));
    resolve(&mut g);

    // Pick permanent A (2 kinds), remove its Stun counter.
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::RemoveCounterEach);
    g.pick(Opt::Object(a));
    let d = g.decide();
    assert_eq!(
        offered(&d),
        (vec![CounterKind::Charge, CounterKind::Stun], false)
    );
    g.pick(remove(CounterKind::Stun));

    // Pick permanent B (only Charge), removes one without a kind prompt.
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::RemoveCounterEach);
    g.pick(Opt::Object(b));

    // Done after removing 2 counters total across both permanents.
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::RemoveCounterEach);
    g.pick(Opt::Done);

    assert_eq!(counters(&g, a, CounterKind::Stun), 0);
    assert_eq!(counters(&g, a, CounterKind::Charge), 1);
    assert_eq!(counters(&g, b, CounterKind::Charge), 1);
    assert_eq!(
        g.s.zone(ZoneKey::Of(g.me, Zone::Hand)).count(),
        hand_before + 2
    );
    assert_eq!(g.s.player(g.me).life(), 18);
}

#[test]
fn remove_any_kinds_among_permits_zero() {
    let mut g = game();
    let a = g.give(g.me, BEAR.name, Zone::Battlefield);
    hold(&mut g, a, CounterKind::Stun, 1);
    let hand_before = g.s.zone(ZoneKey::Of(g.me, Zone::Hand)).count();
    let spell = g.give(g.me, REMOVE_ANY_KINDS.name, Zone::Hand);
    g.pick(cast(spell));
    resolve(&mut g);

    // Only one permanent with counters: kind prompt offers Done so zero is allowed.
    let d = g.decide();
    assert_eq!(offered(&d), (vec![CounterKind::Stun], true));
    g.pick(Opt::Done);

    assert_eq!(counters(&g, a, CounterKind::Stun), 1);
    assert_eq!(g.s.zone(ZoneKey::Of(g.me, Zone::Hand)).count(), hand_before);
    assert_eq!(g.s.player(g.me).life(), 20);
}

#[test]
fn double_each_kind_doubles_all_kinds_from_one_snapshot() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    hold(&mut g, bear, CounterKind::Stun, 2);
    hold(&mut g, bear, CounterKind::Charge, 3);
    cast_at(&mut g, DOUBLE_EACH.name, bear);
    resolve(&mut g);
    assert_eq!(counters(&g, bear, CounterKind::Stun), 4);
    assert_eq!(counters(&g, bear, CounterKind::Charge), 6);
}

#[test]
fn remove_up_to_among_stops_at_max_and_allows_several_from_one() {
    let mut g = game();
    let mine = g.give(g.me, BEAR.name, Zone::Battlefield);
    let theirs = g.give(g.them, BEAR.name, Zone::Battlefield);
    hold(&mut g, mine, CounterKind::Stun, 3);
    hold(&mut g, mine, CounterKind::Charge, 2);
    hold(&mut g, theirs, CounterKind::Stun, 1);
    let hand_before = g.s.zone(ZoneKey::Of(g.me, Zone::Hand)).count();
    let spell = g.give(g.me, REMOVE_UP_TO_AMONG.name, Zone::Hand);
    g.pick(cast(spell));
    resolve(&mut g);

    for _ in 0..3 {
        let d = g.decide();
        assert_eq!(d.prompt.purpose, Purpose::RemoveCountersAmong);
        g.pick(Opt::Object(mine));
    }

    // Stopped at max (3) without a fourth prompt even though theirs still has a stun counter.
    assert_eq!(counters(&g, mine, CounterKind::Stun), 0);
    assert_eq!(counters(&g, mine, CounterKind::Charge), 2);
    assert_eq!(counters(&g, theirs, CounterKind::Stun), 1);
    assert_eq!(
        g.s.zone(ZoneKey::Of(g.me, Zone::Hand)).count(),
        hand_before + 3
    );
}

#[test]
fn remove_up_to_among_permits_zero_and_different_controllers() {
    let mut g = game();
    let mine = g.give(g.me, BEAR.name, Zone::Battlefield);
    let theirs = g.give(g.them, BEAR.name, Zone::Battlefield);
    hold(&mut g, mine, CounterKind::Stun, 1);
    hold(&mut g, theirs, CounterKind::Stun, 1);
    let hand_before = g.s.zone(ZoneKey::Of(g.me, Zone::Hand)).count();

    // First cast: choose Done immediately at zero.
    let spell = g.give(g.me, REMOVE_UP_TO_AMONG.name, Zone::Hand);
    g.pick(cast(spell));
    resolve(&mut g);
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::RemoveCountersAmong);
    g.pick(Opt::Done);
    assert_eq!(counters(&g, mine, CounterKind::Stun), 1);
    assert_eq!(counters(&g, theirs, CounterKind::Stun), 1);
    assert_eq!(g.s.zone(ZoneKey::Of(g.me, Zone::Hand)).count(), hand_before);

    // Second cast: remove one from mine and one from theirs, then finish.
    let spell2 = g.give(g.me, REMOVE_UP_TO_AMONG.name, Zone::Hand);
    g.pick(cast(spell2));
    resolve(&mut g);
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::RemoveCountersAmong);
    g.pick(Opt::Object(mine));
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::RemoveCountersAmong);
    g.pick(Opt::Object(theirs));

    assert_eq!(counters(&g, mine, CounterKind::Stun), 0);
    assert_eq!(counters(&g, theirs, CounterKind::Stun), 0);
    assert_eq!(
        g.s.zone(ZoneKey::Of(g.me, Zone::Hand)).count(),
        hand_before + 2
    );
}

#[test]
fn add_counters_of_choice_puts_chosen_count_and_skips_empty_target() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);

    // Choose two charge counters.
    let spell = g.give(g.me, CHOICE_SPELL.name, Zone::Hand);
    g.pick(cast(spell));
    g.pick(Opt::Number(1));
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::AddCounterKind);
    g.pick(Opt::Number(CounterKind::Charge as u8));
    assert_eq!(counters(&g, bear, CounterKind::Charge), 2);
    assert_eq!(counters(&g, bear, CounterKind::PlusOne), 0);

    // Choose one +1/+1 counter.
    let spell2 = g.give(g.me, CHOICE_SPELL.name, Zone::Hand);
    g.pick(cast(spell2));
    g.pick(Opt::Number(1));
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::AddCounterKind);
    g.pick(Opt::Number(CounterKind::PlusOne as u8));
    assert_eq!(counters(&g, bear, CounterKind::PlusOne), 1);
    assert_eq!(counters(&g, bear, CounterKind::Charge), 2);

    // Choose 0 targets: resolves without prompting for a counter choice.
    let spell3 = g.give(g.me, CHOICE_SPELL.name, Zone::Hand);
    g.pick(cast(spell3));
    g.pick(Opt::Number(0));
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(counters(&g, bear, CounterKind::PlusOne), 1);
    assert_eq!(counters(&g, bear, CounterKind::Charge), 2);
}

#[test]
fn controller_of_attached_counts_only_enchanted_controllers_tapped_creatures() {
    let mut g = game();
    // Own tapped creature must not be counted.
    let my_tapped = g.give(g.me, BEAR.name, Zone::Battlefield);
    g.s.board().set_tapped(my_tapped, true);
    // Opponent has two tapped creatures and one untapped creature.
    let opp_tapped_1 = g.give(g.them, BEAR.name, Zone::Battlefield);
    let opp_tapped_2 = g.give(g.them, BEAR.name, Zone::Battlefield);
    let _opp_untapped = g.give(g.them, BEAR.name, Zone::Battlefield);
    g.s.board().set_tapped(opp_tapped_1, true);
    g.s.board().set_tapped(opp_tapped_2, true);

    let hand_before = g.s.zone(ZoneKey::Of(g.me, Zone::Hand)).count();
    cast_at(&mut g, TAPPED_CONTROLLER_AURA.name, opp_tapped_1);
    // Resolve the Aura spell, then resolve its enters trigger.
    resolve(&mut g);
    resolve(&mut g);
    assert_eq!(
        g.s.zone(ZoneKey::Of(g.me, Zone::Hand)).count(),
        hand_before + 2,
        "draws 2 for the opponent's 2 tapped creatures, ignoring own tapped and opponent's untapped"
    );
}

#[test]
fn add_counters_of_choice_and_controller_of_checks() {
    // Rejects fewer than two options, zero count, and duplicate counter kinds.
    const TOO_FEW: CardDef = CardDef {
        name: "Too Few",
        faces: &[Face {
            types: Types::SORCERY,
            abilities: &[Ability::spell().target(&TargetSpec::creature()).effect(
                &add_counters_of_choice(target(), &[(CounterKind::PlusOne, 1)]),
            )],
            ..Face::EMPTY
        }],
        shape: vellum_card::definition::Shape::Single,
        tokens: &[],
    };
    const ZERO_COUNT: CardDef = CardDef {
        name: "Zero Count",
        faces: &[Face {
            types: Types::SORCERY,
            abilities: &[Ability::spell().target(&TargetSpec::creature()).effect(
                &add_counters_of_choice(
                    target(),
                    &[(CounterKind::PlusOne, 1), (CounterKind::Charge, 0)],
                ),
            )],
            ..Face::EMPTY
        }],
        shape: vellum_card::definition::Shape::Single,
        tokens: &[],
    };
    const DUP_KIND: CardDef = CardDef {
        name: "Dup Kind",
        faces: &[Face {
            types: Types::SORCERY,
            abilities: &[Ability::spell().target(&TargetSpec::creature()).effect(
                &add_counters_of_choice(
                    target(),
                    &[(CounterKind::Charge, 1), (CounterKind::Charge, 2)],
                ),
            )],
            ..Face::EMPTY
        }],
        shape: vellum_card::definition::Shape::Single,
        tokens: &[],
    };
    // Rejects Filter::Whose(Players::ControllerOf(_)) in static abilities and target specs.
    const STATIC_CONTROLLER_OF: CardDef = CardDef {
        name: "Static Controller Of",
        faces: &[Face {
            types: Types::ENCHANTMENT,
            subtypes: vellum_card::SubtypeWords::new(vellum_card::Subtypes::of(&[Subtype::Aura])),
            abilities: &[
                Ability::spell().target(&TargetSpec::creature()),
                Ability::static_ability(&LayerSpec {
                    affected: permanents(Filter::Whose(&Players::ControllerOf(
                        Objects::AttachedTo,
                    ))),
                    condition: None,
                    modifications: &[Modification::ModifyPt(1, 1)],
                }),
            ],
            ..Face::EMPTY
        }],
        shape: vellum_card::definition::Shape::Single,
        tokens: &[],
    };
    const TARGET_CONTROLLER_OF: CardDef = CardDef {
        name: "Target Controller Of",
        faces: &[Face {
            types: Types::INSTANT,
            abilities: &[Ability::spell()
                .target(&TargetSpec::permanent(Filter::Whose(
                    &Players::ControllerOf(Objects::This),
                )))
                .effect(&destroy(target()))],
            ..Face::EMPTY
        }],
        shape: vellum_card::definition::Shape::Single,
        tokens: &[],
    };

    assert!(TOO_FEW.check().is_err());
    assert!(ZERO_COUNT.check().is_err());
    assert!(DUP_KIND.check().is_err());
    assert!(STATIC_CONTROLLER_OF.check().is_err());
    assert!(TARGET_CONTROLLER_OF.check().is_err());
    assert!(CHOICE_SPELL.check().is_ok());
    assert!(TAPPED_CONTROLLER_AURA.check().is_ok());
}

/// Every kind of counter that one instruction put is in the same event, and the ability carries how
/// many of each there were.
#[test]
fn placed_counters_are_repeated_by_kind_on_each_copy() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let one = g.give(g.them, COPYCAT.name, Zone::Battlefield);
    let two = g.give(g.them, COPYCAT.name, Zone::Battlefield);
    cast_at(&mut g, MIXED.name, bear);
    resolve(&mut g);
    // Two abilities of one player triggered at once, so that player orders them (see CR 603.3b).
    assert_eq!(g.current().kind, DecisionKind::TriggerOrder);
    g.choose(crate::facade::Choice(0));
    resolve(&mut g);
    for copycat in [one, two] {
        assert_eq!(counters(&g, copycat, CounterKind::PlusOne), 2);
        assert_eq!(counters(&g, copycat, CounterKind::Stun), 1);
    }
    assert_eq!(counters(&g, bear, CounterKind::PlusOne), 2);
}

/// "A creature they control": one of the ability's controller is no such creature, and neither is
/// the creature with the ability.
#[test]
fn counters_put_on_another_players_creature_are_not_repeated() {
    let mut g = game();
    let theirs = g.give(g.them, BEAR.name, Zone::Battlefield);
    let copycat = g.give(g.them, COPYCAT.name, Zone::Battlefield);
    cast_at(&mut g, MIXED.name, theirs);
    resolve(&mut g);
    assert_eq!(counters(&g, theirs, CounterKind::PlusOne), 2);
    assert_eq!(counters(&g, copycat, CounterKind::PlusOne), 0);
}

/// The one creature the repeated counters go on may be gone: nothing gets them.
#[test]
fn repeated_counters_need_the_creature_that_gets_them() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let copycat = g.give(g.them, COPYCAT.name, Zone::Battlefield);
    cast_at(&mut g, MIXED.name, bear);
    // The spell resolves, which leaves the ability on the stack.
    g.choose(crate::facade::Choice(0));
    g.choose(crate::facade::Choice(0));
    assert_eq!(g.s.stack().len(), 1);
    let answer = g.give(g.me, ACT.name, Zone::Hand);
    g.pick(cast(answer));
    resolve(&mut g);
    assert_eq!(g.s.object(copycat).zone(), Zone::Graveyard);
    assert_eq!(counters(&g, copycat, CounterKind::PlusOne), 0);
    assert_eq!(counters(&g, bear, CounterKind::PlusOne), 2);
}
