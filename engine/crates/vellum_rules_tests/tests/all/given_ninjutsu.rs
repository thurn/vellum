//! Ninjutsu that a static ability gives the creature cards in a hand, a trigger on activating a
//! ninjutsu ability, and a static ability that makes those abilities cost less, with test-only
//! cards (CR 702.49a).

use vellum_card::definition::card;
use vellum_card::effect::build::{draw, gain_life, you};
use vellum_card::{
    Ability, AbilityCost, AbilitySources, CardDef, CostedAbilities, Face, Filter, LayerSpec,
    Modification, ObjectAbility, Objects, Players, RuleChange, Trigger, Types, mana,
};

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::ids::Slot;
use crate::facade::state::{AttackTarget, TurnStep, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const CREATURE: Face = Face {
    cost: mana("{9}"),
    types: Types::CREATURE,
    power: Some(2),
    toughness: Some(2),
    has_mana_cost: true,
    ..Face::EMPTY
};

/// "Whenever you activate a ninjutsu ability, you gain 1 life. This ability triggers only once
/// each turn. Each creature card in your hand has ninjutsu {2}."
static TEACHER: CardDef = card(
    "Given Teacher",
    &[Face {
        abilities: &[
            Ability::triggered(&Trigger::activates_ninjutsu(Players::You))
                .triggers_once_each_turn()
                .effect(&gain_life(you(), 1)),
            Ability::static_ability(&LayerSpec {
                affected: Objects::Everywhere(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Hand),
                ])),
                condition: None,
                modifications: &[Modification::grant_to_cards(0)],
            }),
        ],
        grants: &[Ability::ninjutsu(mana("{2}"))],
        ..CREATURE
    }],
);
/// "Ninjutsu abilities you activate cost {1} less to activate."
static MASTER: CardDef = card(
    "Given Master",
    &[Face {
        abilities: &[Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost {
                sources: AbilitySources::Any,
                mana_abilities: false,
                less: 1,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Ninjutsu,
                targeting: None,
            },
        ))],
        ..CREATURE
    }],
);
/// "Whenever you activate an ability that isn't a mana ability, you gain 3 life. {2}: Draw a card."
static WATCHER: CardDef = card(
    "Given Watcher",
    &[Face {
        abilities: &[
            Ability::triggered(&Trigger::activates(Players::You)).effect(&gain_life(you(), 3)),
            Ability::activated(vellum_card::Cost::mana(mana("{2}"))).effect(&draw(you(), 1)),
        ],
        ..CREATURE
    }],
);
static BEAR: CardDef = card("Given Bear", &[CREATURE]);
static RELIC: CardDef = card(
    "Given Relic",
    &[Face {
        types: Types::ARTIFACT,
        ..CREATURE
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &TEACHER, &MASTER, &WATCHER, &BEAR, &RELIC]);
const DECK: &Decklist = &[
    (24, LAND.name),
    (4, TEACHER.name),
    (4, MASTER.name),
    (2, WATCHER.name),
    (6, BEAR.name),
    (2, RELIC.name),
];

/// A game at the attacker's beginning of combat, with `lands` lands.
fn game(lands: usize) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..lands {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g.at(g.me, TurnStep::BeginningOfCombat);
    g
}

/// Attacks with `attacker` alone and plays on until blockers were declared.
fn unblocked(g: &mut Game, attacker: Slot) {
    while g.s.turn().step() != TurnStep::DeclareBlockers {
        let d = g.current();
        match d.kind {
            DecisionKind::Priority => g.choose(index_of(&d, Opt::Pass).expect("a pass")),
            DecisionKind::Attacker => {
                let attack = index_of(&d, Opt::attack(attacker));
                g.choose(attack.unwrap_or_else(|| index_of(&d, Opt::Done).expect("done")));
            }
            DecisionKind::Blocker => g.pick(Opt::Done),
            _ => panic!("unexpected {d:?}"),
        }
    }
    assert!(g.s.object(attacker).is_attacking());
}

fn given(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::CardGrant(0),
    }
}

/// Activates `option` and pays for it, returning `returned` if it is asked for.
fn activate(g: &mut Game, option: Opt, returned: Option<Slot>) {
    g.pick(option);
    while g.current().kind != DecisionKind::Priority {
        if g.current().kind == DecisionKind::ChooseObject
            && let Some(returned) = returned
        {
            g.pick_object(returned);
        } else {
            g.choose(Choice(0));
        }
    }
}

fn life(g: &Game) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(g.me).life())
}

#[test]
fn a_creature_card_in_hand_is_given_ninjutsu_and_enters_attacking() {
    let mut g = game(2);
    let (me, them) = (g.me, g.them);
    g.give(me, TEACHER.name, Zone::Battlefield);
    let attacker = g.give(me, BEAR.name, Zone::Battlefield);
    let ninja = g.give(me, BEAR.name, Zone::Hand);
    let relic = g.give(me, RELIC.name, Zone::Hand);
    assert!(
        index_of(&g.current(), given(ninja)).is_none(),
        "no attacker"
    );
    unblocked(&mut g, attacker);
    assert!(
        index_of(&g.current(), given(relic)).is_none(),
        "no creature"
    );
    activate(&mut g, given(ninja), None);
    // The trigger is above the ninjutsu ability and resolves while the card is still in hand.
    assert_eq!(g.s.stack().len(), 2);
    g.pass_both();
    assert_eq!(life(&g), 21);
    assert_eq!(g.s.object(ninja).zone(), Zone::Hand);
    g.pass_both();
    let o = g.s.object(ninja);
    assert_eq!(o.zone(), Zone::Battlefield);
    assert!(o.is_tapped());
    assert_eq!(o.attack_target(), Some(AttackTarget::Player(them)));
}

/// The card that gives ninjutsu may be the attacker returned: the ability is on the stack apart
/// from it (see CR 113.7a). It has left before the activation is complete, so its own trigger
/// does not see it.
#[test]
fn returning_the_card_that_gives_ninjutsu_leaves_the_ability_on_the_stack() {
    let mut g = game(2);
    let me = g.me;
    let teacher = g.give(me, TEACHER.name, Zone::Battlefield);
    let ninja = g.give(me, BEAR.name, Zone::Hand);
    unblocked(&mut g, teacher);
    activate(&mut g, given(ninja), Some(teacher));
    assert_eq!(g.s.object(teacher).zone(), Zone::Hand);
    assert_eq!(g.s.stack().len(), 1);
    g.pass_both();
    assert_eq!(life(&g), 20);
    assert_eq!(g.s.object(ninja).zone(), Zone::Battlefield);
    assert!(g.s.object(ninja).is_attacking());
}

#[test]
fn an_opponents_hand_is_given_nothing() {
    let mut g = game(2);
    let (me, them) = (g.me, g.them);
    g.give(them, TEACHER.name, Zone::Battlefield);
    let attacker = g.give(me, BEAR.name, Zone::Battlefield);
    let ninja = g.give(me, BEAR.name, Zone::Hand);
    unblocked(&mut g, attacker);
    assert!(index_of(&g.current(), given(ninja)).is_none());
}

/// Two permanents that each say it take off {1} each, and another ability costs what it says.
#[test]
fn ninjutsu_alone_costs_less_and_each_reduction_counts() {
    for (lands, masters, offered) in [(1, 0, false), (1, 1, true), (0, 1, false), (0, 2, true)] {
        let mut g = game(lands);
        let me = g.me;
        g.give(me, TEACHER.name, Zone::Battlefield);
        for _ in 0..masters {
            g.give(me, MASTER.name, Zone::Battlefield);
        }
        let watcher = g.give(me, WATCHER.name, Zone::Battlefield);
        let attacker = g.give(me, BEAR.name, Zone::Battlefield);
        let ninja = g.give(me, BEAR.name, Zone::Hand);
        unblocked(&mut g, attacker);
        let d = g.current();
        let case = (lands, masters);
        assert_eq!(index_of(&d, given(ninja)).is_some(), offered, "{case:?}");
        let draws = Opt::Activate {
            slot: watcher,
            ability: ObjectAbility::own(1),
        };
        assert!(index_of(&d, draws).is_none(), "{case:?}");
    }
}

/// An ability that watches every activation hears a ninjutsu ability's too, and one that watches
/// ninjutsu hears no other.
#[test]
fn a_ninjutsu_ability_is_also_an_ability_that_is_no_mana_ability() {
    let mut g = game(4);
    let me = g.me;
    g.give(me, TEACHER.name, Zone::Battlefield);
    let watcher = g.give(me, WATCHER.name, Zone::Battlefield);
    let attacker = g.give(me, BEAR.name, Zone::Battlefield);
    let ninja = g.give(me, BEAR.name, Zone::Hand);
    unblocked(&mut g, attacker);
    let draws = Opt::Activate {
        slot: watcher,
        ability: ObjectAbility::own(1),
    };
    activate(&mut g, draws, None);
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    assert_eq!(life(&g), 23);
    activate(&mut g, given(ninja), None);
    while !g.s.stack().is_empty() {
        if g.current().kind == DecisionKind::Priority {
            g.pass_both();
        } else {
            g.choose(Choice(0));
        }
    }
    assert_eq!(life(&g), 27);
}
