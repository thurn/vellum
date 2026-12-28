//! "Whenever you activate a loyalty ability of [a planeswalker]" ([`vellum_card::Act::ActivatesLoyalty`]).
//! See [CR 606.2]: "An activated ability with a loyalty symbol in its cost is a loyalty ability."
//!
//! [CR 606.2]: https://yawgatog.com/resources/magic-rules/#R6062

use vellum_card::definition::card;
use vellum_card::effect::build::{gain_life, you};
use vellum_card::{
    Ability, CardDef, Condition, Cost, Face, Filter, ObjectAbility, Players, Subtype, SubtypeWords,
    Subtypes, Trigger, Types,
};

use super::LAND;
use super::cast::Game;
use super::events::resolve_all;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

const WALKER: Face = Face {
    types: Types::PLANESWALKER,
    loyalty: Some(3),
    has_mana_cost: true,
    abilities: &[
        Ability::loyalty(1).effect(&gain_life(you(), 1)),
        Ability::loyalty(-3).effect(&gain_life(you(), 1)),
    ],
    ..Face::EMPTY
};
static CHANDRA: CardDef = card(
    "Test Chandra",
    &[Face {
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Chandra])),
        ..WALKER
    }],
);
static JACE: CardDef = card(
    "Test Jace",
    &[Face {
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Jace])),
        ..WALKER
    }],
);
const LISTENER: Face = Face {
    types: Types::ENCHANTMENT,
    has_mana_cost: true,
    ..Face::EMPTY
};
/// "Whenever you activate a loyalty ability of a Chandra planeswalker, you gain 10 life. {0}: You
/// gain 1 life."
static DISCIPLE: CardDef = card(
    "Test Disciple",
    &[Face {
        abilities: &[
            Ability::triggered(&Trigger::activates_loyalty(
                Players::You,
                Filter::All(&[
                    Filter::Subtype(Subtype::Chandra),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&gain_life(you(), 10)),
            Ability::activated(Cost::NONE).effect(&gain_life(you(), 1)),
        ],
        ..LISTENER
    }],
);
/// "Whenever you activate an ability that isn't a mana ability, you gain 100 life."
static WATCHER: CardDef = card(
    "Test Watcher",
    &[Face {
        abilities: &[
            Ability::triggered(&Trigger::activates(Players::You)).effect(&gain_life(you(), 100))
        ],
        ..LISTENER
    }],
);
/// "Whenever you activate a loyalty ability, you gain 50 life."
static ANY: CardDef = card(
    "Test Any",
    &[Face {
        abilities: &[
            Ability::triggered(&Trigger::activates_loyalty(Players::You, Filter::Any))
                .effect(&gain_life(you(), 50)),
        ],
        ..LISTENER
    }],
);
/// "Whenever you activate a loyalty ability, if you removed two or more loyalty counters to
/// activate it, you gain 50 life."
static SPENDER: CardDef = card(
    "Test Spender",
    &[Face {
        abilities: &[
            Ability::triggered(&Trigger::activates_loyalty(Players::You, Filter::Any))
                .only_if(&Condition::RemovedLoyaltyAtLeast(2))
                .effect(&gain_life(you(), 50)),
        ],
        ..LISTENER
    }],
);
static CARDS: CardTable =
    CardTable::new(&[&LAND, &CHANDRA, &JACE, &DISCIPLE, &WATCHER, &ANY, &SPENDER]);
const DECK: &Decklist = &[
    (9, LAND.name),
    (1, CHANDRA.name),
    (1, JACE.name),
    (1, DISCIPLE.name),
    (1, WATCHER.name),
    (1, ANY.name),
    (1, SPENDER.name),
];

fn activate(g: &mut Game, slot: Slot, ability: u8) {
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::own(ability),
    });
}

fn life(g: &Game, player: Seat) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(player).life())
}

/// The life that `listener`'s controller has once I activated `ability` of `source`.
fn life_after(source: &str, ability: u8, listener: &str, mine: bool) -> i64 {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let who = if mine { g.me } else { g.them };
    g.give(who, listener, Zone::Battlefield);
    let source = g.give(g.me, source, Zone::Battlefield);
    activate(&mut g, source, ability);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    life(&g, who)
}

#[test]
fn a_loyalty_ability_of_the_named_planeswalker_triggers_it() {
    assert_eq!(life_after(CHANDRA.name, 0, DISCIPLE.name, true), 31);
}

/// The planeswalker is still there as the ability triggers, though it dies before that resolves.
#[test]
fn paying_the_last_loyalty_counter_triggers_it() {
    assert_eq!(life_after(CHANDRA.name, 1, DISCIPLE.name, true), 31);
}

#[test]
fn another_planeswalker_and_another_player_do_not() {
    assert_eq!(life_after(JACE.name, 0, DISCIPLE.name, true), 21);
    assert_eq!(life_after(CHANDRA.name, 0, DISCIPLE.name, false), 20);
}

#[test]
fn an_ability_with_no_loyalty_symbol_does_not() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let disciple = g.give(g.me, DISCIPLE.name, Zone::Battlefield);
    activate(&mut g, disciple, 1);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(life(&g, g.me), 21);
}

/// A loyalty ability is an activated ability that isn't a mana ability.
#[test]
fn a_trigger_on_any_activated_ability_hears_it_once() {
    assert_eq!(life_after(JACE.name, 0, WATCHER.name, true), 121);
}

#[test]
fn any_loyalty_ability_triggers_an_ability_that_names_no_planeswalker() {
    assert_eq!(life_after(JACE.name, 0, ANY.name, true), 71);
    assert_eq!(life_after(JACE.name, 1, ANY.name, true), 71);
}

#[test]
fn an_ability_that_asks_for_removed_counters_triggers_only_on_enough_of_them() {
    assert_eq!(life_after(JACE.name, 0, SPENDER.name, true), 21);
    assert_eq!(life_after(JACE.name, 1, SPENDER.name, true), 71);
}
