//! Counters put on or removed from permanents when one place holds a stack of identical tokens.

use vellum_card::definition::Shape;
use vellum_card::effect::build::{
    add_counters, create_tokens, exists, fight, if_then, may_pay_cost, modify, nth_target,
    permanents, phase_out, sequence, target, that_card, you,
};
use vellum_card::{
    Ability, Amount, CardDef, Cost, CostPart, CounterKind, Duration, Effect, Face, Filter,
    Keywords, ManaCost, Modification, Objects, Players, Recipients, Subject, TargetSpec, Trigger,
    TriggerEvent, Types,
};

use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Opt, Replay, Scratch, TurnStep, apply,
};

use super::LAND;
use super::stacks::{
    WHITE_TOKEN_SOURCE, cast_the_spell, large_game_of, put_token_stack_on_battlefield,
    refresh_and_decide,
};

/// "You may remove three quest counters from among permanents you control."
static REMOVER: CardDef = CardDef {
    name: "Test Quest Remover",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[
            Ability::activated(Cost::NONE).effect(&sequence(&[may_pay_cost(
                Players::You,
                Cost::of_parts(&[CostPart::remove_counters_among(
                    CounterKind::Quest,
                    3,
                    Filter::Any,
                )]),
            )])),
        ],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &WHITE_TOKEN_SOURCE, &REMOVER]);

const DECK: &Decklist = &[
    (48, "Test Land"),
    (4, "Test White Token Source"),
    (4, "Test Quest Remover"),
];

/// Three tokens in one place hold two counters each. Paying three takes one counter from each of
/// three picks, never one from every token of the stack.
#[test]
fn counters_are_removed_from_one_token_of_a_stack_at_a_time() {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    put_token_stack_on_battlefield(&t, &mut s, me, &REMOVER, 1);
    let tokens = put_token_stack_on_battlefield(&t, &mut s, me, &WHITE_TOKEN_SOURCE, 3);
    s.board()
        .set_counters(tokens, CounterKind::Quest, 2)
        .unwrap();
    let d = refresh_and_decide(&t, &mut s);
    let activate = (0..d.len())
        .find(|&i| {
            matches!(
                d.candidates.option(Choice(i as u16)),
                Some(crate::facade::Opt::Activate { .. })
            )
        })
        .expect("the artifact's ability");
    let mut x = Scratch::new();
    apply(&mut s, &t, &mut x, &mut Replay, Choice(activate as u16));
    loop {
        let d = refresh_and_decide(&t, &mut s);
        if d.kind == DecisionKind::Priority && s.stack().is_empty() {
            break;
        }
        // Pass at priority, say yes to paying, and take the first token offered.
        let at = (0..d.len())
            .find(|&i| {
                matches!(
                    d.candidates.option(Choice(i as u16)),
                    Some(crate::facade::Opt::Pass | crate::facade::Opt::Yes)
                )
            })
            .unwrap_or(0);
        apply(&mut s, &t, &mut x, &mut Replay, Choice(at as u16));
    }
    let left: u64 = (s.battlefield().iter())
        .map(|&slot| s.counters_of(slot, CounterKind::Quest) * s.multiplicity(slot))
        .sum();
    assert_eq!(left, 3);
}

/// "Whenever another creature you control enters".
static ANOTHER_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

/// "Whenever another creature you control enters, put a +1/+1 counter on that creature."
static GREETER: CardDef = CardDef {
    name: "Test Greeter",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        abilities: &[Ability::triggered(&ANOTHER_ENTERS).effect(&add_counters(
            that_card(),
            CounterKind::PlusOne,
            1,
        ))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Create three 2/2 creature tokens."
static MUSTER: CardDef = CardDef {
    name: "Test Muster",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::SORCERY,
        cost: ManaCost::NONE,
        has_mana_cost: true,
        abilities: &[Ability::spell().effect(&create_tokens(you(), &WHITE_TOKEN_SOURCE, 3))],
        ..Face::EMPTY
    }],
    tokens: &[&WHITE_TOKEN_SOURCE],
};

/// The same trigger, going on: "... and it gains haste until end of turn."
static DRUMMER: CardDef = CardDef {
    name: "Test Drummer",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        abilities: &[Ability::triggered(&ANOTHER_ENTERS).effect(&sequence(&[
            add_counters(that_card(), CounterKind::PlusOne, 1),
            modify(
                that_card(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// The same trigger, asking first: "... put a +1/+1 counter on that creature if you control a
/// creature."
static WARDEN: CardDef = CardDef {
    name: "Test Warden",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        abilities: &[Ability::triggered(&ANOTHER_ENTERS).effect(&if_then(
            exists(&permanents(Filter::Types(Types::CREATURE))),
            &add_counters(that_card(), CounterKind::PlusOne, 1),
        ))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Whenever another creature you control enters, put a +1/+1 counter on each other creature you
/// control": other than the one that entered.
static HERALD: CardDef = CardDef {
    name: "Test Herald",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        abilities: &[Ability::triggered(&ANOTHER_ENTERS).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::OneOf(&Objects::TriggeredOn)),
            ])),
            CounterKind::PlusOne,
            1,
        ))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "A creature you control".
const YOUR_CREATURE: Subject = Subject::A(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]));

/// "Whenever a creature you control attacks".
static ATTACKS: Trigger = Trigger::of(TriggerEvent::Attacks, YOUR_CREATURE);

/// "Whenever a creature you control becomes tapped".
static BECOMES_TAPPED: Trigger = Trigger::of(TriggerEvent::BecomesTapped, YOUR_CREATURE);

/// "Whenever a creature you control attacks, put a +1/+1 counter on it."
static CHEERLEADER: CardDef = CardDef {
    name: "Test Cheerleader",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[Ability::triggered(&ATTACKS).effect(&add_counters(
            that_card(),
            CounterKind::PlusOne,
            1,
        ))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Whenever a creature you control becomes tapped, put a +1/+1 counter on it."
static TAPPER: CardDef = CardDef {
    name: "Test Tapper",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[Ability::triggered(&BECOMES_TAPPED).effect(&add_counters(
            that_card(),
            CounterKind::PlusOne,
            1,
        ))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// The same attack trigger, going on: "... and it gains haste until end of turn."
static BANNERET: CardDef = CardDef {
    name: "Test Banneret",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[Ability::triggered(&ATTACKS).effect(&sequence(&[
            add_counters(that_card(), CounterKind::PlusOne, 1),
            modify(
                that_card(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static ATTACK_CARDS: CardTable =
    CardTable::new(&[&LAND, &WHITE_TOKEN_SOURCE, &CHEERLEADER, &TAPPER, &BANNERET]);

const ATTACK_DECK: &Decklist = &[
    (40, "Test Land"),
    (4, "Test Banneret"),
    (4, "Test White Token Source"),
    (4, "Test Cheerleader"),
    (4, "Test Tapper"),
];

/// Attacks with all of a stack of three tokens while `watcher` is on the battlefield, and returns
/// each token's +1/+1 counters and how much life the defending player lost.
fn attack_beside(watcher: &CardDef) -> (Vec<u64>, i64) {
    let (t, mut s) = large_game_of(&ATTACK_CARDS, ATTACK_DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    let watcher = put_token_stack_on_battlefield(&t, &mut s, me, watcher, 1);
    put_token_stack_on_battlefield(&t, &mut s, me, &WHITE_TOKEN_SOURCE, 3);
    let mut x = Scratch::new();
    let mut attacked = false;
    let defender = s.opponents_of(me).sole().expect("one opponent");
    let life = s.player(defender).life();
    loop {
        let d = refresh_and_decide(&t, &mut s);
        if attacked && s.turn().step() == TurnStep::PostcombatMain {
            break;
        }
        let option = |i: usize| d.candidates.option(Choice::at(i));
        let at = (0..d.len())
            .find(|&i| matches!(option(i), Some(Opt::AttackAll(_))))
            .inspect(|_| attacked = true)
            .or_else(|| (0..d.len()).find(|&i| matches!(option(i), Some(Opt::Pass | Opt::Done))))
            .unwrap_or(0);
        apply(&mut s, &t, &mut x, &mut Replay, Choice::at(at));
    }
    let counters = (s.battlefield().iter())
        .filter(|&&slot| slot != watcher)
        .flat_map(|&slot| {
            let counters = s.counters_of(slot, CounterKind::PlusOne);
            (0..s.multiplicity(slot)).map(move |_| counters)
        })
        .collect();
    (counters, life - s.player(defender).life())
}

/// Each attacking token's own trigger puts one counter on it.
#[test]
fn each_attacking_token_gets_one_counter_from_its_attack() {
    assert_eq!(attack_beside(&CHEERLEADER).0, [1; 3]);
}

/// Each token that becomes tapped gets one counter from its own trigger.
#[test]
fn each_tapped_token_gets_one_counter() {
    assert_eq!(attack_beside(&TAPPER).0, [1; 3]);
}

/// Each token taken off the attacking stack to be "it" is still attacking.
#[test]
fn a_token_taken_off_an_attacking_stack_still_attacks() {
    let (counters, lost) = attack_beside(&BANNERET);
    assert_eq!(counters, [1; 3]);
    assert_eq!(lost, attack_beside(&CHEERLEADER).1);
    assert!(lost > 0);
}

static MUSTER_CARDS: CardTable = CardTable::new(&[
    &LAND,
    &WHITE_TOKEN_SOURCE,
    &GREETER,
    &DRUMMER,
    &WARDEN,
    &HERALD,
    &MUSTER,
]);

const MUSTER_DECK: &Decklist = &[
    (40, "Test Land"),
    (4, "Test Greeter"),
    (4, "Test Drummer"),
    (4, "Test Warden"),
    (4, "Test Herald"),
    (4, "Test Muster"),
];

/// Creates three tokens, which share one place, while `watcher` is on the battlefield, and
/// returns each token's +1/+1 counters and whether it has haste.
fn muster_beside(watcher: &CardDef) -> Vec<(u64, bool)> {
    let (t, mut s) = large_game_of(&MUSTER_CARDS, MUSTER_DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    let watcher = put_token_stack_on_battlefield(&t, &mut s, me, watcher, 1);
    cast_the_spell(&t, &mut s, "Test Muster", watcher);
    let mut tokens: Vec<_> = (s.battlefield().iter())
        .filter(|&&slot| slot != watcher)
        .flat_map(|&slot| {
            let counters = s.counters_of(slot, CounterKind::PlusOne);
            let haste = s.derived(slot).keywords.contains(Keywords::HASTE);
            (0..s.multiplicity(slot)).map(move |_| (counters, haste))
        })
        .collect();
    tokens.sort_unstable();
    tokens
}

/// Each of the three triggers puts its counter on its own "that creature", never on the whole
/// stack.
#[test]
fn each_token_entering_together_gets_one_counter_from_that_creature() {
    assert_eq!(muster_beside(&GREETER), [(1, false); 3]);
}

/// What the ability does next is done to the token that got the counter.
#[test]
fn the_token_that_got_the_counter_is_the_one_that_gains_haste() {
    assert_eq!(muster_beside(&DRUMMER), [(1, true); 3]);
}

/// A trigger behind an "if" gives each token its own counter too.
#[test]
fn a_conditional_counter_on_that_creature_reaches_one_token() {
    assert_eq!(muster_beside(&WARDEN), [(1, false); 3]);
}

/// Each of the three triggers spares its own token, so each token gets a counter from the two
/// others' triggers.
#[test]
fn a_counter_on_each_other_creature_spares_one_token_of_the_stack() {
    assert_eq!(muster_beside(&HERALD), [(2, false); 3]);
}

/// "A creature".
const CREATURE: Filter = Filter::Types(Types::CREATURE);

/// A sorcery that costs nothing and does `$effect`.
macro_rules! free_sorcery {
    ($name:literal, $effect:expr) => {
        CardDef {
            name: $name,
            shape: Shape::Single,
            faces: &[Face {
                types: Types::SORCERY,
                cost: ManaCost::NONE,
                has_mana_cost: true,
                abilities: &[Ability::spell().effect(&$effect)],
                ..Face::EMPTY
            }],
            tokens: &[],
        }
    };
}

/// An artifact with "whenever `$trigger`, put a +1/+1 counter on it."
macro_rules! counter_watcher {
    ($name:literal, $trigger:expr) => {
        CardDef {
            name: $name,
            shape: Shape::Single,
            faces: &[Face {
                types: Types::ARTIFACT,
                has_mana_cost: true,
                abilities: &[Ability::triggered(&$trigger).effect(&add_counters(
                    that_card(),
                    CounterKind::PlusOne,
                    1,
                ))],
                ..Face::EMPTY
            }],
            tokens: &[],
        }
    };
}

/// "Tap all creatures, then untap all creatures."
static TAP_AND_UNTAP: CardDef = free_sorcery!(
    "Test Tap And Untap",
    sequence(&[
        Effect::Tap(permanents(CREATURE)),
        Effect::Untap(permanents(CREATURE)),
    ])
);

/// "Gain control of all creatures."
static SEIZE: CardDef = free_sorcery!(
    "Test Seize",
    modify(
        permanents(CREATURE),
        &[Modification::Control],
        Duration::Indefinite,
    )
);

/// "All creatures phase out."
static VANISH: CardDef = free_sorcery!("Test Vanish", phase_out(permanents(CREATURE)));

/// "Put a charge counter on each creature."
static CHARGE: CardDef = free_sorcery!(
    "Test Charge",
    add_counters(permanents(CREATURE), CounterKind::Charge, 1)
);

static TAPS: Trigger = Trigger::taps(Players::You, Subject::A(CREATURE));
static TAP_WATCHER: CardDef = counter_watcher!("Test Tap Watcher", TAPS);

static UNTAPPED: Trigger = Trigger::of(TriggerEvent::BecomesUntapped, YOUR_CREATURE);
static UNTAP_WATCHER: CardDef = counter_watcher!("Test Untap Watcher", UNTAPPED);

static GAINED: Trigger =
    Trigger::control_changes(Subject::A(CREATURE), Players::You, Players::EachOpponent);
static CONTROL_WATCHER: CardDef = counter_watcher!("Test Control Watcher", GAINED);

static PHASED_IN: Trigger = Trigger::of(TriggerEvent::PhasesIn, YOUR_CREATURE);
static PHASE_WATCHER: CardDef = counter_watcher!("Test Phase Watcher", PHASED_IN);

static CHARGED: Trigger = Trigger::counters_put(Some(CounterKind::Charge), YOUR_CREATURE);
static CHARGE_WATCHER: CardDef = counter_watcher!("Test Charge Watcher", CHARGED);

static THRESHOLD: Trigger = Trigger::counter_threshold(CounterKind::Charge, 1, YOUR_CREATURE);
static THRESHOLD_WATCHER: CardDef = counter_watcher!("Test Threshold Watcher", THRESHOLD);

/// "Whenever you put one or more counters on a creature without a +1/+1 counter".
static ANYWHERE: Trigger = Trigger::of(
    TriggerEvent::CountersPutAnywhere,
    Subject::A(Filter::Not(&Filter::WithCounter(Some(
        CounterKind::PlusOne,
    )))),
)
.batched()
.whose(Players::You);
static ANYWHERE_WATCHER: CardDef = counter_watcher!("Test Anywhere Watcher", ANYWHERE);

/// "This deals 1 damage to each creature."
static PING: CardDef = free_sorcery!(
    "Test Ping",
    Effect::DealDamage {
        to: Recipients::Permanents(permanents(CREATURE)),
        amount: Amount::Fixed(1),
    }
);

static DAMAGED: Trigger = Trigger::is_dealt_damage(YOUR_CREATURE, false);
static DAMAGE_WATCHER: CardDef = counter_watcher!("Test Damage Watcher", DAMAGED);

static DAMAGED_AT_LEAST: Trigger = Trigger::is_dealt_at_least(YOUR_CREATURE, 1);
static AT_LEAST_WATCHER: CardDef = counter_watcher!("Test At Least Watcher", DAMAGED_AT_LEAST);

static EVENT_CARDS: CardTable = CardTable::new(&[
    &LAND,
    &WHITE_TOKEN_SOURCE,
    &TAP_AND_UNTAP,
    &SEIZE,
    &VANISH,
    &CHARGE,
    &TAP_WATCHER,
    &UNTAP_WATCHER,
    &CONTROL_WATCHER,
    &PHASE_WATCHER,
    &CHARGE_WATCHER,
    &THRESHOLD_WATCHER,
    &ANYWHERE_WATCHER,
    &PING,
    &DAMAGE_WATCHER,
    &AT_LEAST_WATCHER,
]);

const EVENT_DECK: &Decklist = &[
    (40, "Test Land"),
    (4, "Test Tap And Untap"),
    (4, "Test Seize"),
    (4, "Test Vanish"),
    (4, "Test Charge"),
    (4, "Test Tap Watcher"),
    (4, "Test Untap Watcher"),
    (4, "Test Control Watcher"),
    (4, "Test Phase Watcher"),
    (4, "Test Charge Watcher"),
    (4, "Test Threshold Watcher"),
    (4, "Test Anywhere Watcher"),
    (4, "Test White Token Source"),
    (4, "Test Ping"),
    (4, "Test Damage Watcher"),
    (4, "Test At Least Watcher"),
];

/// Casts `spell` while `watcher` is on the battlefield with a stack of three tokens, which the
/// caster's opponent controls if `theirs`, plays until the caster's next turn if `next_turn`, and
/// returns each token's +1/+1 counters.
fn counters_after(watcher: &CardDef, spell: &str, theirs: bool, next_turn: bool) -> Vec<u64> {
    let (t, mut s) = large_game_of(&EVENT_CARDS, EVENT_DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    let owner = if theirs {
        s.opponents_of(me).sole().expect("one opponent")
    } else {
        me
    };
    let watcher = put_token_stack_on_battlefield(&t, &mut s, me, watcher, 1);
    put_token_stack_on_battlefield(&t, &mut s, owner, &WHITE_TOKEN_SOURCE, 3);
    cast_the_spell(&t, &mut s, spell, watcher);
    if next_turn {
        let mut x = Scratch::new();
        let mut left = false;
        loop {
            let d = refresh_and_decide(&t, &mut s);
            left |= s.turn().active() != me;
            if left && s.turn().active() == me && s.turn().step() == TurnStep::PrecombatMain {
                break;
            }
            let at = (0..d.len())
                .find(|&i| {
                    matches!(
                        d.candidates.option(Choice::at(i)),
                        Some(Opt::Pass | Opt::Done)
                    )
                })
                .unwrap_or(0);
            apply(&mut s, &t, &mut x, &mut Replay, Choice::at(at));
        }
    }
    (s.battlefield().iter())
        .filter(|&&slot| slot != watcher)
        .flat_map(|&slot| {
            let counters = s.counters_of(slot, CounterKind::PlusOne);
            (0..s.multiplicity(slot)).map(move |_| counters)
        })
        .collect()
}

#[test]
fn each_token_you_tap_gets_one_counter() {
    let counters = counters_after(&TAP_WATCHER, "Test Tap And Untap", false, false);
    assert_eq!(counters, [1; 3]);
}

#[test]
fn each_untapped_token_gets_one_counter() {
    let counters = counters_after(&UNTAP_WATCHER, "Test Tap And Untap", false, false);
    assert_eq!(counters, [1; 3]);
}

#[test]
fn each_token_you_gain_control_of_gets_one_counter() {
    let counters = counters_after(&CONTROL_WATCHER, "Test Seize", true, false);
    assert_eq!(counters, [1; 3]);
}

#[test]
fn each_token_phasing_in_gets_one_counter() {
    let counters = counters_after(&PHASE_WATCHER, "Test Vanish", false, true);
    assert_eq!(counters, [1; 3]);
}

#[test]
fn each_token_given_a_counter_gets_one_counter() {
    let counters = counters_after(&CHARGE_WATCHER, "Test Charge", false, false);
    assert_eq!(counters, [1; 3]);
}

#[test]
fn each_token_reaching_a_counter_threshold_gets_one_counter() {
    let counters = counters_after(&THRESHOLD_WATCHER, "Test Charge", false, false);
    assert_eq!(counters, [1; 3]);
}

#[test]
fn each_token_you_put_counters_on_gets_one_counter() {
    let counters = counters_after(&ANYWHERE_WATCHER, "Test Charge", false, false);
    assert_eq!(counters, [1; 3]);
}

#[test]
fn each_token_dealt_damage_gets_one_counter() {
    let counters = counters_after(&DAMAGE_WATCHER, "Test Ping", false, false);
    assert_eq!(counters, [1; 3]);
}

#[test]
fn each_token_dealt_enough_damage_gets_one_counter() {
    let counters = counters_after(&AT_LEAST_WATCHER, "Test Ping", false, false);
    assert_eq!(counters, [1; 3]);
}

/// "Target creature you control fights target creature you don't control."
static BOUT: CardDef = CardDef {
    name: "Test Bout",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::SORCERY,
        cost: ManaCost::NONE,
        has_mana_cost: true,
        abilities: &[Ability::spell()
            .targeting(&[
                TargetSpec::permanent(Filter::All(&[CREATURE, Filter::Whose(&Players::You)])),
                TargetSpec::permanent(Filter::All(&[
                    CREATURE,
                    Filter::Not(&Filter::Whose(&Players::You)),
                ])),
            ])
            .effect(&fight(target(), nth_target(1)))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static FOUGHT: Trigger = Trigger::of(TriggerEvent::Fights, YOUR_CREATURE);
static FIGHT_WATCHER: CardDef = counter_watcher!("Test Fight Watcher", FOUGHT);

static WALL: CardDef = CardDef {
    name: "Test Wall",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(5),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static BOUT_CARDS: CardTable =
    CardTable::new(&[&LAND, &WHITE_TOKEN_SOURCE, &BOUT, &FIGHT_WATCHER, &WALL]);

const BOUT_DECK: &Decklist = &[
    (40, "Test Land"),
    (4, "Test Bout"),
    (4, "Test Fight Watcher"),
    (4, "Test White Token Source"),
    (4, "Test Wall"),
];

/// One creature fights, so one token of the stack gets the counter.
#[test]
fn the_token_that_fights_gets_the_only_counter() {
    let (t, mut s) = large_game_of(&BOUT_CARDS, BOUT_DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    let them = s.opponents_of(me).sole().expect("one opponent");
    let watcher = put_token_stack_on_battlefield(&t, &mut s, me, &FIGHT_WATCHER, 1);
    put_token_stack_on_battlefield(&t, &mut s, me, &WHITE_TOKEN_SOURCE, 3);
    let wall = put_token_stack_on_battlefield(&t, &mut s, them, &WALL, 1);
    cast_the_spell(&t, &mut s, "Test Bout", watcher);
    let mut counters: Vec<u64> = (s.battlefield().iter())
        .filter(|&&slot| slot != watcher && slot != wall)
        .flat_map(|&slot| {
            let counters = s.counters_of(slot, CounterKind::PlusOne);
            (0..s.multiplicity(slot)).map(move |_| counters)
        })
        .collect();
    counters.sort_unstable();
    assert_eq!(counters, [0, 0, 1]);
}

static BLOCKS: Trigger = Trigger::of(TriggerEvent::Blocks { what: None }, YOUR_CREATURE);
static BLOCK_WATCHER: CardDef = counter_watcher!("Test Block Watcher", BLOCKS);

static BLOCK_CARDS: CardTable =
    CardTable::new(&[&LAND, &WHITE_TOKEN_SOURCE, &BLOCK_WATCHER, &WALL]);

const BLOCK_DECK: &Decklist = &[
    (40, "Test Land"),
    (4, "Test Block Watcher"),
    (4, "Test White Token Source"),
    (4, "Test Wall"),
];

/// Three tokens block one creature, and each gets one counter from its own trigger. The Wall dies.
#[test]
fn each_blocking_token_gets_one_counter() {
    let (t, mut s) = large_game_of(&BLOCK_CARDS, BLOCK_DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    let them = s.opponents_of(me).sole().expect("one opponent");
    let watcher = put_token_stack_on_battlefield(&t, &mut s, them, &BLOCK_WATCHER, 1);
    put_token_stack_on_battlefield(&t, &mut s, me, &WALL, 1);
    put_token_stack_on_battlefield(&t, &mut s, them, &WHITE_TOKEN_SOURCE, 3);
    let mut x = Scratch::new();
    let mut blocks = 0;
    loop {
        let d = refresh_and_decide(&t, &mut s);
        if blocks > 0 && s.turn().step() == TurnStep::PostcombatMain {
            break;
        }
        let option = |i: usize| d.candidates.option(Choice::at(i));
        let at = (0..d.len())
            .find(|&i| {
                s.turn().active() == me
                    && matches!(option(i), Some(Opt::Attack { .. } | Opt::AttackAll(_)))
            })
            .or_else(|| {
                (0..d.len())
                    .find(|&i| matches!(option(i), Some(Opt::Block(_))))
                    .inspect(|_| blocks += 1)
            })
            .or_else(|| (0..d.len()).find(|&i| matches!(option(i), Some(Opt::Pass | Opt::Done))))
            .unwrap_or(0);
        apply(&mut s, &t, &mut x, &mut Replay, Choice::at(at));
    }
    let counters: Vec<u64> = (s.battlefield().iter())
        .filter(|&&slot| slot != watcher)
        .flat_map(|&slot| {
            let counters = s.counters_of(slot, CounterKind::PlusOne);
            (0..s.multiplicity(slot)).map(move |_| counters)
        })
        .collect();
    assert_eq!(counters, [1; 3]);
}
