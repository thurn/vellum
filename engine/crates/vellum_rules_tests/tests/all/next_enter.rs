//! "The next time one or more enchantment creatures you control enter this turn, each enters with
//! two additional +1/+1 counters on it", for a creature with devour. What it devours is sacrificed
//! as it enters, in a batch of moves of its own: a case that no card in the rules library's
//! scenarios shows.

use vellum_card::effect::build::replace_until;
use vellum_card::prelude::card;
use vellum_card::{
    Ability, Amount, CardDef, Duration, Face, Filter, ManaCost, Players, Replacement, Types,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::state::{CounterKind, Zone};
use crate::facade::{CardTable, DecisionKind, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

const fn creature(types: Types, abilities: &'static [Ability]) -> Face {
    Face {
        types,
        power: Some(1),
        toughness: Some(1),
        abilities,
        ..FREE
    }
}

const ENCHANTMENT_CREATURE: Types = Types::ENCHANTMENT.union(Types::CREATURE);
static NEXT: Replacement = Replacement::next_enter_with_counters(
    &Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ]),
    CounterKind::PlusOne,
    &Amount::Fixed(2),
);

static WEAVE: CardDef = card(
    "Test Weave",
    &[FREE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&replace_until(&NEXT, Duration::EndOfTurn))])],
);
static DEVOURER: CardDef = card(
    "Test Devourer",
    &[creature(ENCHANTMENT_CREATURE, &[Ability::devour(1)])],
);
static PLAIN: CardDef = card("Test Plain", &[creature(ENCHANTMENT_CREATURE, &[])]);
static FODDER: CardDef = card("Test Fodder", &[creature(Types::CREATURE, &[])]);

static CARDS: CardTable = CardTable::new(&[&LAND, &WEAVE, &DEVOURER, &PLAIN, &FODDER]);
const DECK: &[(u8, &str)] = &[
    (30, LAND.name),
    (4, WEAVE.name),
    (4, DEVOURER.name),
    (4, PLAIN.name),
    (4, FODDER.name),
];

#[test]
fn a_creature_that_devours_as_it_enters_uses_the_effect_up() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let fodder = g.give(me, FODDER.name, Zone::Battlefield);
    let [weave, devourer, plain] =
        [WEAVE.name, DEVOURER.name, PLAIN.name].map(|name| g.give(me, name, Zone::Hand));
    g.pick(cast(weave));
    g.pass_both();
    g.pick(cast(devourer));
    g.pass_both();
    g.pick(Opt::Object(fodder));
    if g.current().kind != DecisionKind::Priority {
        g.pick(Opt::Done);
    }
    assert_eq!(g.s.object(fodder).zone(), Zone::Graveyard);
    // One for what it devoured, and two from the effect.
    assert_eq!(g.s.counters_of(devourer, CounterKind::PlusOne), 3);
    g.pick(cast(plain));
    g.pass_both();
    assert_eq!(g.s.object(plain).zone(), Zone::Battlefield);
    assert_eq!(g.s.counters_of(plain, CounterKind::PlusOne), 0);
}
