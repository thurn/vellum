//! "If damage would be dealt to this creature while it has a +1/+1 counter on it, prevent that
//! damage, remove that many +1/+1 counters from it, then give each player a rad counter for each
//! +1/+1 counter removed this way" ([CR 615.5]): "Some prevention effects also include an
//! additional effect, which may refer to the amount of damage that was prevented." The number each
//! player gets is that of the counters removed, not that of the damage.
//!
//! [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155

use vellum_card::effect::build::lose_life;
use vellum_card::phrases::creature_you_control;
use vellum_card::prelude::{Governed, LayerSpec, Modification, Objects, RuleChange, When, card};
use vellum_card::{Replacement, Trigger};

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

static SWARM: CardDef = card(
    "Test Swarm",
    &[Face {
        abilities: &[Ability::replacing(
            &Replacement::prevents_damage_giving_each_player(
                CounterKind::PlusOne,
                CounterKind::Rad,
            ),
        )],
        ..creature(0, 0)
    }],
);
/// "If damage would be dealt to this creature while it has a +1/+1 counter on it, prevent that
/// damage and remove that many +1/+1 counters from it. When one or more counters are removed this
/// way, each opponent loses 1 life."
static PUMMELER: CardDef = card(
    "Test Pummeler",
    &[Face {
        abilities: &[
            Ability::replacing(&Replacement::prevents_damage_removing_counters(
                CounterKind::PlusOne,
                1,
            )),
            Ability::triggered(&Trigger::REFLEXIVE).effect(&lose_life(Players::EachOpponent, 1)),
        ],
        ..creature(0, 0)
    }],
);
static BEAR: CardDef = card("Test Bear", &[creature(2, 2)]);
static OGRE: CardDef = card("Test Ogre", &[creature(3, 3)]);
/// "Damage can't be prevented."
static UNPREVENTABLE: CardDef = card(
    "Test Unpreventable Damage",
    &[enchantment(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::PreventDamage { combat_only: false },
        when: When::Never,
    })])],
);
/// "+1/+1 counters can't be removed from creatures you control."
static KEEPER: CardDef = card(
    "Test Counter Keeper",
    &[enchantment(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::RemoveCounters {
            on: Objects::All {
                zone: Zone::Battlefield,
                filter: creature_you_control(),
            },
            kind: CounterKind::PlusOne,
        },
        when: When::Never,
    })])],
);
/// "Creatures you control get +0/+4."
static ANTHEM: CardDef = card(
    "Test Anthem",
    &[enchantment(&[Ability::static_ability(&LayerSpec {
        affected: Objects::All {
            zone: Zone::Battlefield,
            filter: creature_you_control(),
        },
        condition: None,
        modifications: &[Modification::ModifyPt(0, 4)],
    })])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &SWARM,
    &PUMMELER,
    &BEAR,
    &OGRE,
    &UNPREVENTABLE,
    &KEEPER,
    &ANTHEM,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, SWARM.name),
    (2, PUMMELER.name),
    (2, BEAR.name),
    (2, OGRE.name),
    (1, UNPREVENTABLE.name),
    (1, KEEPER.name),
    (1, ANTHEM.name),
];

/// A game with `creature` of the starting player on the battlefield with `counters` +1/+1
/// counters, beside `others`.
fn with_counters(creature: &str, others: &[&str], counters: u8) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for name in others {
        g.give(g.me, name, Zone::Battlefield);
    }
    let slot = g.give(g.me, creature, Zone::Battlefield);
    if counters > 0 {
        let object = g.s.current(g.s.object_ref(slot)).unwrap();
        (g.s.add_counters(object, CounterKind::PlusOne, counters, false)).unwrap();
    }
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    (g, slot)
}

/// Deals `amount` noncombat damage of an opponent's creature to `slot`, and returns how much was
/// dealt.
fn deal(g: &mut Game, slot: Slot, amount: u8) -> u8 {
    let ogre = g.give(g.them, OGRE.name, Zone::Battlefield);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let (source, to) = (g.s.object_ref(ogre), g.s.object_ref(slot));
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    let to = Recipient::Permanent(to);
    crate::facade::combat::damage::deal(&mut game, source, to, amount, false).unwrap()
}

/// The +1/+1 counters on `slot`, and the rad counters of its controller and of the opponent.
fn counters(g: &Game, slot: Slot) -> (u8, u8, u8) {
    let rad = |player| g.s.player_counters_of(player, CounterKind::Rad);
    (
        g.s.counters_of(slot, CounterKind::PlusOne),
        rad(g.me),
        rad(g.them),
    )
}

#[test]
fn each_player_gets_a_counter_for_each_one_removed() {
    let (mut g, swarm) = with_counters(SWARM.name, &[], 5);
    assert_eq!(deal(&mut g, swarm, 3), 0);
    assert_eq!(counters(&g, swarm), (2, 3, 3));
    assert_eq!(g.s.object(swarm).damage(), 0);
}

/// All the damage is prevented, and each player gets only as many as there were to remove.
#[test]
fn damage_beyond_the_counters_gives_no_more() {
    let (mut g, swarm) = with_counters(SWARM.name, &[ANTHEM.name], 2);
    assert_eq!(deal(&mut g, swarm, 5), 0);
    assert_eq!(counters(&g, swarm), (0, 2, 2));
}

/// "While it has a +1/+1 counter on it".
#[test]
fn damage_without_a_counter_is_dealt() {
    let (mut g, swarm) = with_counters(SWARM.name, &[ANTHEM.name], 0);
    assert_eq!(deal(&mut g, swarm, 3), 3);
    assert_eq!(counters(&g, swarm), (0, 0, 0));
    assert_eq!(g.s.object(swarm).damage(), 3);
}

/// See [CR 615.12]: "Those effects won’t prevent any damage, but any additional effects they have
/// will take place."
///
/// [CR 615.12]: https://yawgatog.com/resources/magic-rules/#R61512
#[test]
fn damage_that_cant_be_prevented_is_dealt_and_gives_counters() {
    let (mut g, swarm) = with_counters(SWARM.name, &[UNPREVENTABLE.name], 5);
    assert_eq!(deal(&mut g, swarm, 2), 2);
    assert_eq!(counters(&g, swarm), (3, 2, 2));
    assert_eq!(g.s.object(swarm).damage(), 2);
}

/// The damage is prevented, and nobody gets a counter for one that stayed.
#[test]
fn counters_that_cant_be_removed_give_none() {
    let (mut g, swarm) = with_counters(SWARM.name, &[KEEPER.name], 5);
    assert_eq!(deal(&mut g, swarm, 3), 0);
    assert_eq!(counters(&g, swarm), (5, 0, 0));
}

/// "When one or more counters are removed this way" counts the same removals.
#[test]
fn counters_that_cant_be_removed_trigger_nothing() {
    for (others, life) in [(&[][..], 19), (&[KEEPER.name], 20)] {
        let (mut g, pummeler) = with_counters(PUMMELER.name, others, 5);
        assert_eq!(deal(&mut g, pummeler, 3), 0);
        g.main(g.me);
        g.decide();
        if !g.s.stack().is_empty() {
            g.pass_both();
        }
        assert_eq!(g.s.player(g.them).life(), life);
    }
}

/// Combat damage of two blockers is dealt at one time (see CR 510.2), so the second finds the
/// counters that the first will remove, and each player gets the sum of what could be removed.
#[test]
fn two_blockers_remove_no_more_than_there_are() {
    let (mut g, swarm) = with_counters(SWARM.name, &[ANTHEM.name], 4);
    let blockers = [BEAR.name, OGRE.name].map(|name| g.give(g.them, name, Zone::Battlefield));
    // Rad counters mill in a later main phase, and the game may reach one before it asks anything.
    // Lands take none of them away.
    for player in [g.me, g.them] {
        for _ in 0..8 {
            g.on_top(player, LAND.name);
        }
    }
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
                g.pick(Opt::attack(swarm));
            }
            DecisionKind::Attacker => g.pick(Opt::Done),
            DecisionKind::Blocker => match blocking.next() {
                Some(blocker) => g.pick(Opt::Block(blocker)),
                None => g.pick(Opt::Done),
            },
            DecisionKind::BlockTarget => g.pick_object(swarm),
            _ => g.choose(Choice(0)),
        }
    }
    assert_eq!(counters(&g, swarm), (0, 4, 4), "2 + 3 damage, 4 counters");
    assert_eq!(g.s.object(swarm).damage(), 0);
}
