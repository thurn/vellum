//! Counters put on or removed from permanents when one place holds a stack of identical tokens.

use vellum_card::definition::Shape;
use vellum_card::effect::build::{
    add_counters, create_tokens, exists, if_then, may_pay_cost, modify, permanents, sequence,
    that_card, you,
};
use vellum_card::{
    Ability, CardDef, Cost, CostPart, CounterKind, Duration, Face, Filter, Keywords, ManaCost,
    Modification, Players, Subject, Trigger, TriggerEvent, Types,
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
    &MUSTER,
]);

const MUSTER_DECK: &Decklist = &[
    (40, "Test Land"),
    (4, "Test Greeter"),
    (4, "Test Drummer"),
    (4, "Test Warden"),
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
