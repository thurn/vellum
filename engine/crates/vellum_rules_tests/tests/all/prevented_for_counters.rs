//! "If damage would be dealt to [this permanent], prevent that damage and put that many +1/+1
//! counters on it" ([CR 615.5]): "Some prevention effects also include an additional effect,
//! which may refer to the amount of damage that was prevented." Damage of several sources at
//! once is one event with one total, and the counters are put for damage that can't be
//! prevented too (see CR 615.12).
//!
//! [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155

use vellum_card::effect::build::sequence;
use vellum_card::phrases::creature_you_control;
use vellum_card::prelude::{Governed, RuleChange, When, card};
use vellum_card::{Amount, Effect, Replacement, Rewrite, Trigger};

use super::LAND;
use super::cast::Game;
use crate::facade::card::{Ability, CardDef, Face, Players, Types};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Recipient;
use crate::facade::state::{CounterKind, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, TurnStep};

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

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &ABSORBER,
    &REFLECTOR,
    &BEAR,
    &OGRE,
    &SCALES,
    &UNPREVENTABLE,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, ABSORBER.name),
    (2, REFLECTOR.name),
    (2, BEAR.name),
    (2, OGRE.name),
    (1, SCALES.name),
    (1, UNPREVENTABLE.name),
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
