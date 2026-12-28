//! "If damage would be dealt to [this permanent], prevent that damage and put that many +1/+1
//! counters on it" ([CR 615.5]): "Some prevention effects also include an additional effect,
//! which may refer to the amount of damage that was prevented." Damage of several sources at
//! once is one event with one total, and the counters are put for damage that can't be
//! prevented too (see CR 615.12).
//!
//! [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155

use vellum_card::effect::build::sequence;
use vellum_card::phrases::creature_you_control;
use vellum_card::prelude::{
    Governed, Keywords, LayerSpec, Modification, Objects, RuleChange, When, card,
};
use vellum_card::{Amount, Effect, Replaced, Replacement, Rewrite, Trigger};
use vellum_kernel::UnsignedNumber as _;

use super::LAND;
use super::cast::Game;
use super::stacks::{large_game_of, put_token_stack_on_battlefield};
use crate::facade::card::{Ability, CardDef, Face, Players, Types};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Recipient;
use crate::facade::state::{CounterKind, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, Scratch, TurnStep};

const fn creature(power: i8, toughness: i8) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(power),
        toughness: Some(toughness),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

const fn enchantment(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        abilities,
        ..Face::EMPTY
    }
}

static ABSORBER: CardDef = card(
    "Test Absorber",
    &[Face {
        abilities: &[Ability::replacing(
            &Replacement::prevents_damage_for_counters(CounterKind::PlusOne),
        )],
        ..creature(1, 4)
    }],
);
/// "If damage would be dealt to this creature, prevent that damage. When damage is prevented this
/// way, each opponent loses that much life and you gain 1 life."
static REFLECTOR: CardDef = card(
    "Test Reflector",
    &[Face {
        abilities: &[
            Ability::replacing(&Replacement::prevents_damage_then(1)),
            Ability::triggered(&Trigger::REFLEXIVE).effect(&sequence(&[
                Effect::LoseLife {
                    player: Players::EachOpponent,
                    amount: Amount::Carried,
                },
                Effect::GainLife {
                    player: Players::You,
                    amount: Amount::Fixed(1),
                },
            ])),
        ],
        ..creature(1, 4)
    }],
);
static BEAR: CardDef = card("Test Bear", &[creature(2, 2)]);
static OGRE: CardDef = card("Test Ogre", &[creature(3, 3)]);
/// "If one or more +1/+1 counters would be put on a creature you control, that many plus one
/// +1/+1 counters are put on it instead."
static SCALES: CardDef = card(
    "Test Scales",
    &[enchantment(&[Ability::replacing(
        &Replacement::counters_put(
            &creature_you_control(),
            Some(CounterKind::PlusOne),
            false,
            Rewrite::Plus(1),
        ),
    )])],
);
/// "Damage can't be prevented."
static UNPREVENTABLE: CardDef = card(
    "Test Unpreventable Damage",
    &[enchantment(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::PreventDamage { combat_only: false },
        when: When::Never,
    })])],
);
/// "If damage would be dealt to this creature, prevent that damage and remove that many +1/+1
/// counters from it."
static HYDRA: CardDef = card(
    "Test Hydra",
    &[Face {
        abilities: &[Ability::replacing(
            &Replacement::prevents_damage_removing_up_to_that_many(CounterKind::PlusOne),
        )],
        ..creature(0, 0)
    }],
);
static SPIRIT: CardDef = card("Test Spirit", &[creature(1, 1)]);
/// "If damage would be dealt to this creature, prevent that damage, remove that many +1/+1 counters
/// from it, and create that many 1/1 Test Spirit creature tokens."
static SHEDDER: CardDef = card(
    "Test Shedder",
    &[Face {
        abilities: &[Ability::replacing(
            &Replacement::prevents_damage_for_removal_and_tokens(CounterKind::PlusOne, &SPIRIT),
        )],
        ..creature(0, 0)
    }],
)
.creating(&[&SPIRIT]);
/// "Creatures you control get +0/+2."
static ANTHEM: CardDef = card(
    "Test Anthem",
    &[enchantment(&[Ability::static_ability(&LayerSpec {
        affected: Objects::All {
            zone: Zone::Battlefield,
            filter: creature_you_control(),
        },
        condition: None,
        modifications: &[Modification::ModifyPt(0, 2)],
    })])],
);
static TRAMPLER: CardDef = card(
    "Test Trampler",
    &[Face {
        keywords: Keywords::TRAMPLE,
        ..creature(5, 5)
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &ABSORBER,
    &REFLECTOR,
    &BEAR,
    &OGRE,
    &SCALES,
    &UNPREVENTABLE,
    &HYDRA,
    &ANTHEM,
    &TRAMPLER,
    &SHEDDER,
]);
const DECK: &Decklist = &[
    (16, LAND.name),
    (2, ABSORBER.name),
    (2, REFLECTOR.name),
    (2, BEAR.name),
    (2, OGRE.name),
    (1, SCALES.name),
    (1, UNPREVENTABLE.name),
    (2, HYDRA.name),
    (1, ANTHEM.name),
    (1, TRAMPLER.name),
    (2, SHEDDER.name),
];

/// A Test Absorber of the starting player's attacks and a Test Bear and a Test Ogre block it,
/// with `others` on the starting player's battlefield. Returns the game after combat.
fn blocked_by_two(others: &[&'static str]) -> (Game, Slot) {
    attacks_into_two(ABSORBER.name, others)
}

/// [`blocked_by_two`] with the creature `attacker` in place of the Test Absorber.
fn attacks_into_two(attacker: &str, others: &[&'static str]) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for name in others {
        g.give(g.me, name, Zone::Battlefield);
    }
    let absorber = g.give(g.me, attacker, Zone::Battlefield);
    let blockers = [BEAR.name, OGRE.name].map(|name| g.give(g.them, name, Zone::Battlefield));
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    g.at(g.me, TurnStep::BeginningOfCombat);
    let mut declared = false;
    let mut blocking = blockers.into_iter();
    loop {
        let d = g.decide();
        if g.s.turn().step() == TurnStep::PostcombatMain && g.s.stack().is_empty() {
            return (g, absorber);
        }
        match d.kind {
            DecisionKind::Attacker if !declared => {
                declared = true;
                g.pick(Opt::attack(absorber));
            }
            DecisionKind::Attacker => g.pick(Opt::Done),
            DecisionKind::Blocker => match blocking.next() {
                Some(blocker) => g.pick(Opt::Block(blocker)),
                None => g.pick(Opt::Done),
            },
            DecisionKind::BlockTarget => g.pick_object(absorber),
            _ => g.choose(Choice(0)),
        }
    }
}

fn plus_ones(g: &Game, slot: Slot) -> u8 {
    g.s.counters_of(slot, CounterKind::PlusOne)
}

#[test]
fn the_damage_of_two_blockers_is_one_total() {
    let (g, absorber) = blocked_by_two(&[]);
    assert_eq!(g.s.object(absorber).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(absorber).damage(), 0);
    assert_eq!(plus_ones(&g, absorber), 5);
}

#[test]
fn a_replacement_of_counters_applies_once_to_the_total() {
    let (g, absorber) = blocked_by_two(&[SCALES.name]);
    assert_eq!(plus_ones(&g, absorber), 6, "2 + 3, plus one");
}

/// Outside combat, so that the damage is read before the turn ends and it wears off.
#[test]
fn damage_that_cant_be_prevented_is_dealt_and_counted() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, UNPREVENTABLE.name, Zone::Battlefield);
    let absorber = g.give(g.me, ABSORBER.name, Zone::Battlefield);
    let ogre = g.give(g.them, OGRE.name, Zone::Battlefield);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let (source, to) = (g.s.object_ref(ogre), g.s.object_ref(absorber));
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    let to = Recipient::Permanent(to);
    let dealt = crate::facade::combat::damage::deal(&mut game, source, to, 3, false);
    assert_eq!(dealt.unwrap(), 3);
    assert_eq!(g.s.object(absorber).damage(), 3);
    assert_eq!(plus_ones(&g, absorber), 3);
}

/// Two blockers' damage is prevented as one event, so "when damage is prevented this way"
/// triggers once and carries the sum.
#[test]
fn the_damage_of_two_blockers_triggers_once() {
    let (g, reflector) = attacks_into_two(REFLECTOR.name, &[]);
    assert_eq!(g.s.object(reflector).damage(), 0);
    assert_eq!(g.s.player(g.them).life(), 15, "2 + 3");
    assert_eq!(g.s.player(g.me).life(), 21, "one trigger");
}

/// Nothing is prevented, so nothing triggers "when damage is prevented this way".
#[test]
fn damage_that_cant_be_prevented_triggers_nothing() {
    let (g, reflector) = attacks_into_two(REFLECTOR.name, &[UNPREVENTABLE.name]);
    assert_ne!(g.s.object(reflector).zone(), Zone::Battlefield, "5 damage");
    assert_eq!(g.s.player(g.them).life(), 20);
    assert_eq!(g.s.player(g.me).life(), 20);
}

#[test]
fn up_to_prevents_damage_with_no_counters_when_toughness_boosted() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, ANTHEM.name, Zone::Battlefield);
    let hydra = g.give(g.me, HYDRA.name, Zone::Battlefield);
    let ogre = g.give(g.them, OGRE.name, Zone::Battlefield);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let (source, to) = (g.s.object_ref(ogre), g.s.object_ref(hydra));
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    let dealt =
        crate::facade::combat::damage::deal(&mut game, source, Recipient::Permanent(to), 3, false);
    assert_eq!(dealt.unwrap(), 0);
    assert_eq!(g.s.object(hydra).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(hydra).damage(), 0);
    assert_eq!(plus_ones(&g, hydra), 0);
}

#[test]
fn up_to_removes_all_counters_and_prevents_all_damage_when_damage_exceeds_counters() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, ANTHEM.name, Zone::Battlefield);
    let hydra = g.give(g.me, HYDRA.name, Zone::Battlefield);
    let object = g.s.current(g.s.object_ref(hydra)).unwrap();
    g.s.add_counters(object, CounterKind::PlusOne, 2, false)
        .unwrap();
    let ogre = g.give(g.them, OGRE.name, Zone::Battlefield);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let (source, to) = (g.s.object_ref(ogre), g.s.object_ref(hydra));
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    let dealt =
        crate::facade::combat::damage::deal(&mut game, source, Recipient::Permanent(to), 5, false);
    assert_eq!(dealt.unwrap(), 0);
    assert_eq!(plus_ones(&g, hydra), 0);
    assert_eq!(g.s.object(hydra).damage(), 0);
}

#[test]
fn up_to_prevents_damage_from_several_creatures_at_once() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let hydra = g.give(g.me, HYDRA.name, Zone::Battlefield);
    let object = g.s.current(g.s.object_ref(hydra)).unwrap();
    g.s.add_counters(object, CounterKind::PlusOne, 6, false)
        .unwrap();
    let blockers = [BEAR.name, OGRE.name].map(|name| g.give(g.them, name, Zone::Battlefield));
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    g.at(g.me, TurnStep::BeginningOfCombat);
    let mut declared = false;
    let mut blocking = blockers.into_iter();
    loop {
        let d = g.decide();
        if g.s.turn().step() == TurnStep::PostcombatMain && g.s.stack().is_empty() {
            break;
        }
        match d.kind {
            DecisionKind::Attacker if !declared => {
                declared = true;
                g.pick(Opt::attack(hydra));
            }
            DecisionKind::Attacker => g.pick(Opt::Done),
            DecisionKind::Blocker => match blocking.next() {
                Some(blocker) => g.pick(Opt::Block(blocker)),
                None => g.pick(Opt::Done),
            },
            DecisionKind::BlockTarget => g.pick_object(hydra),
            _ => g.choose(Choice(0)),
        }
    }
    assert_eq!(g.s.object(hydra).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(hydra).damage(), 0);
    assert_eq!(plus_ones(&g, hydra), 1, "6 - (2 + 3)");
}

#[test]
fn up_to_unpreventable_damage_is_dealt_and_removes_counters() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, UNPREVENTABLE.name, Zone::Battlefield);
    let hydra = g.give(g.me, HYDRA.name, Zone::Battlefield);
    let object = g.s.current(g.s.object_ref(hydra)).unwrap();
    g.s.add_counters(object, CounterKind::PlusOne, 5, false)
        .unwrap();
    let ogre = g.give(g.them, OGRE.name, Zone::Battlefield);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let (source, to) = (g.s.object_ref(ogre), g.s.object_ref(hydra));
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    let dealt =
        crate::facade::combat::damage::deal(&mut game, source, Recipient::Permanent(to), 2, false);
    assert_eq!(
        dealt.unwrap(),
        2,
        "CR 615.12: unpreventable damage is dealt"
    );
    assert_eq!(g.s.object(hydra).damage(), 2);
    assert_eq!(plus_ones(&g, hydra), 3, "2 counters still removed");
}

#[test]
fn up_to_trample_assigns_as_usual() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let trampler = g.give(g.me, TRAMPLER.name, Zone::Battlefield);
    let hydra = g.give(g.them, HYDRA.name, Zone::Battlefield);
    let object = g.s.current(g.s.object_ref(hydra)).unwrap();
    g.s.add_counters(object, CounterKind::PlusOne, 2, false)
        .unwrap();
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    g.at(g.me, TurnStep::BeginningOfCombat);
    let mut declared = false;
    let mut blocked = false;
    loop {
        let d = g.decide();
        if g.s.turn().step() == TurnStep::PostcombatMain && g.s.stack().is_empty() {
            break;
        }
        match d.kind {
            DecisionKind::Attacker if !declared => {
                declared = true;
                g.pick(Opt::attack(trampler));
            }
            DecisionKind::Blocker if !blocked => {
                blocked = true;
                g.pick(Opt::Block(hydra));
            }
            DecisionKind::Attacker | DecisionKind::Blocker => g.pick(Opt::Done),
            DecisionKind::BlockTarget => g.pick_object(trampler),
            _ => g.choose(Choice(0)),
        }
    }
    assert_eq!(
        g.s.player(g.them).life(),
        17,
        "2 lethal assigned to Hydra, 3 tramples to defending player"
    );
}

/// Deals `amount` noncombat damage to a Test Shedder with `counters` +1/+1 counters, beside
/// `others`. Returns the game, the Test Shedder, how much was dealt and how many Test Spirits its
/// controller then has.
fn shed(others: &[&'static str], counters: u8, amount: u8) -> (Game, Slot, u8, u64) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for name in others {
        g.give(g.me, name, Zone::Battlefield);
    }
    let shedder = g.give(g.me, SHEDDER.name, Zone::Battlefield);
    let object = g.s.current(g.s.object_ref(shedder)).unwrap();
    g.s.add_counters(object, CounterKind::PlusOne, counters, false)
        .unwrap();
    let ogre = g.give(g.them, OGRE.name, Zone::Battlefield);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let (source, to) = (g.s.object_ref(ogre), g.s.object_ref(shedder));
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    let to = Recipient::Permanent(to);
    let dealt = crate::facade::combat::damage::deal(&mut game, source, to, amount, false).unwrap();
    let spirits = spirits(&g);
    (g, shedder, dealt, spirits)
}

/// How many Test Spirits the starting player controls, each token of a stack being one.
fn spirits(g: &Game) -> u64 {
    let spirits = (g.s.in_zone(Zone::Battlefield))
        .filter(|slot| g.s.controller(slot) == g.me && g.s.name(&g.t, slot) == SPIRIT.name);
    g.s.count_objects(spirits)
}

#[test]
fn removal_and_tokens_count_the_damage() {
    let (g, shedder, dealt, spirits) = shed(&[], 5, 3);
    assert_eq!((dealt, spirits), (0, 3));
    assert_eq!(plus_ones(&g, shedder), 2);
}

/// There are fewer counters than damage, and the tokens still count the damage.
#[test]
fn tokens_are_created_for_damage_beyond_the_counters() {
    let (g, shedder, dealt, spirits) = shed(&[], 1, 4);
    assert_eq!((dealt, spirits), (0, 4));
    assert_eq!(plus_ones(&g, shedder), 0);
    let (_, _, dealt, spirits) = shed(&[ANTHEM.name], 0, 2);
    assert_eq!((dealt, spirits), (0, 2));
}

/// See CR 615.12.
#[test]
fn unpreventable_damage_still_removes_counters_and_creates_tokens() {
    let (g, shedder, dealt, spirits) = shed(&[UNPREVENTABLE.name], 5, 2);
    assert_eq!((dealt, spirits), (2, 2));
    assert_eq!(g.s.object(shedder).damage(), 2);
    assert_eq!(plus_ones(&g, shedder), 3);
}

/// With no counters, the Test Anthem alone keeps the Test Shedder alive through combat.
#[test]
fn the_damage_of_two_blockers_creates_one_total_of_tokens() {
    let (g, shedder) = attacks_into_two(SHEDDER.name, &[ANTHEM.name]);
    assert_eq!(g.s.object(shedder).zone(), Zone::Battlefield);
    assert_eq!(spirits(&g), 5, "2 + 3");
}

/// "If damage would be dealt to this creature, prevent that damage and remove a +1/+1 counter from
/// it."
static PHANTOM: CardDef = card(
    "Test Phantom",
    &[Face {
        abilities: &[Ability::replacing(&Replacement {
            replaces: Replaced::DamageToThis,
            rewrite: Rewrite::PreventAlwaysAndRemoveOneCounter(CounterKind::PlusOne),
        })],
        ..creature(0, 0)
    }],
);
static STACK_LAND: CardDef = CardDef {
    tokens: &[&HYDRA, &PHANTOM, &ABSORBER],
    ..card(
        "Test Stack Land",
        &[Face {
            types: Types::LAND,
            ..Face::EMPTY
        }],
    )
};
static STACK_CARDS: CardTable = CardTable::new(&[&STACK_LAND, &HYDRA, &PHANTOM, &ABSORBER, &OGRE]);

/// Deals `amount` damage from a Test Ogre to a stack of three tokens of `token`, each with five
/// +1/+1 counters. Returns the pairs of a number of counters and how many tokens then have it,
/// fewest counters first.
fn dealt_to_a_stack(token: &CardDef, amount: u8, combat: bool) -> Vec<(u64, u64)> {
    const DECK: &Decklist = &[(56, STACK_LAND.name), (4, OGRE.name)];
    let (t, mut s) = large_game_of(&STACK_CARDS, DECK);
    let me = s.turn().active();
    let stack = put_token_stack_on_battlefield(&t, &mut s, me, token, 3);
    let object = s.current(s.object_ref(stack)).unwrap();
    s.add_counters(object, CounterKind::PlusOne, 5_u8.into(), false)
        .unwrap();
    let ogre = put_token_stack_on_battlefield(&t, &mut s, me, &OGRE, 1);
    let mut x = Scratch::new();
    crate::facade::continuous::layers::refresh(&mut s, &t, &mut x.events).unwrap();
    let (source, to) = (
        s.object_ref(ogre),
        Recipient::Permanent(s.object_ref(stack)),
    );
    let mut game = crate::facade::game::Game::new(&mut s, &t, &mut x.events);
    let dealt = crate::facade::combat::damage::deal(&mut game, source, to, amount.into(), combat);
    assert_eq!(dealt.unwrap(), 0_u8.into());
    let tokens = (s.in_zone(Zone::Battlefield)).filter(|slot| s.name(&t, slot) == token.name);
    tokens.sorted(|slot| {
        let counters = s.counters_of(slot, CounterKind::PlusOne).to_u64();
        (counters, s.multiplicity(slot))
    })
}

/// Combat damage to a stack of tokens is dealt to as many of them as it could kill and to one
/// more, so the others keep their counters. Each token has 5 toughness.
#[test]
fn combat_damage_to_one_token_of_a_stack_removes_only_its_counters() {
    assert_eq!(dealt_to_a_stack(&HYDRA, 3, true), [(2, 1), (5, 2)]);
    assert_eq!(dealt_to_a_stack(&HYDRA, 7, true), [(0, 1), (3, 1), (5, 1)]);
    assert_eq!(dealt_to_a_stack(&PHANTOM, 3, true), [(4, 1), (5, 2)]);
    assert_eq!(
        dealt_to_a_stack(&PHANTOM, 7, true),
        [(4, 1), (4, 1), (5, 1)]
    );
}

/// The Test Absorber has 9 toughness with its five counters.
#[test]
fn combat_damage_to_one_token_of_a_stack_puts_counters_on_it_alone() {
    assert_eq!(dealt_to_a_stack(&ABSORBER, 3, true), [(5, 2), (8, 1)]);
}

/// Damage other than combat damage is dealt to each token.
#[test]
fn noncombat_damage_to_a_stack_changes_the_counters_of_each_token() {
    assert_eq!(dealt_to_a_stack(&HYDRA, 3, false), [(2, 3)]);
    assert_eq!(dealt_to_a_stack(&PHANTOM, 3, false), [(4, 3)]);
    assert_eq!(dealt_to_a_stack(&ABSORBER, 3, false), [(8, 3)]);
}
