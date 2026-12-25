//! "Whenever one or more opponents each lose exactly 1 life" ([CR 603.2c]): "An ability triggers
//! only once each time its trigger event occurs." What several sources deal at the same time is
//! one loss, and what is lost at different times is several.
//!
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c

use vellum_card::effect::build::{
    damage_from, draw, each_opponent, gain_life, lose_life, permanents, sequence, you,
};
use vellum_card::{Amount, Cost, CostPart, Filter, Recipients, Trigger};

use super::LAND;
use super::cast::{Game, cast};
use super::events::resolve_all;
use crate::facade::card::{Ability, CardDef, Face, ManaCost, ObjectAbility, Types};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

/// "Whenever one or more opponents each lose exactly 1 life, you gain 1 life."
static WATCHER: CardDef = vellum_card::definition::card(
    "Test Watcher",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::opponents_lose_exact_life(1)).effect(&gain_life(you(), 1))
        ])],
);

/// "Each creature deals 1 damage to each opponent."
static VOLLEY: CardDef = vellum_card::definition::card(
    "Test Volley",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&damage_from(
            permanents(Filter::Types(Types::CREATURE)),
            &Recipients::Players(each_opponent()),
            Amount::Fixed(1),
        ))])],
);

/// "Each opponent loses 1 life. Each opponent loses 1 life."
static TWICE: CardDef = vellum_card::definition::card(
    "Test Twice",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&sequence(&[
            lose_life(each_opponent(), 1),
            lose_life(each_opponent(), 1),
        ]))])],
);

/// "Pay 1 life: Draw a card."
static LETTER: CardDef = vellum_card::definition::card(
    "Test Letter",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::part(&CostPart::Life(1))).effect(&draw(you(), 1))])],
);

static CREATURE: CardDef = vellum_card::definition::card(
    "Test Creature",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &WATCHER, &VOLLEY, &TWICE, &LETTER, &CREATURE]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Watcher"),
    (4, "Test Volley"),
    (4, "Test Twice"),
    (4, "Test Letter"),
    (4, "Test Creature"),
];

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, "Test Watcher", Zone::Battlefield);
    g
}

/// Casts the card named `name`, lets everything resolve, and returns both life totals.
fn cast_and_resolve(g: &mut Game, name: &str) -> (i16, i16) {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(cast(slot));
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.check_invariants(&g.t), Ok(()));
    (g.s.player(g.me).life(), g.s.player(g.them).life())
}

#[test]
fn one_source_of_1_damage_triggers_it() {
    let mut g = game();
    g.give(g.me, "Test Creature", Zone::Battlefield);
    assert_eq!(cast_and_resolve(&mut g, "Test Volley"), (21, 19));
}

#[test]
fn two_sources_that_each_deal_1_damage_at_once_make_a_loss_of_2() {
    let mut g = game();
    g.give(g.me, "Test Creature", Zone::Battlefield);
    g.give(g.me, "Test Creature", Zone::Battlefield);
    assert_eq!(cast_and_resolve(&mut g, "Test Volley"), (20, 18));
}

#[test]
fn two_instructions_are_two_events() {
    let mut g = game();
    assert_eq!(cast_and_resolve(&mut g, "Test Twice"), (22, 18));
}

#[test]
fn each_payment_of_1_life_is_an_event_and_your_own_is_none() {
    let mut g = game();
    let theirs = g.give(g.them, "Test Letter", Zone::Battlefield);
    let mine = g.give(g.me, "Test Letter", Zone::Battlefield);
    let them = g.them;
    let pay = |slot| Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    };
    g.pick(pay(mine));
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.player(g.me).life(), 19);
    g.main(them);
    g.pick(pay(theirs));
    g.pick(pay(theirs));
    resolve_all(&g.t, &mut g.s, &mut g.x);
    let life = (g.s.player(g.me).life(), g.s.player(them).life());
    assert_eq!(life, (21, 18));
}
