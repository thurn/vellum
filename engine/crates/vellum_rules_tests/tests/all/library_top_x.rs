//! A spell with {X} cast from the top of a library, where one permission asks for a mana value
//! and another for life: X counts in the mana value of the spell (see CR 202.3e) and is 0 when
//! life pays for it (see CR 107.3b).

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

/// "You may cast spells with mana value 4 or greater from the top of your library."
static GREAT: CardDef = card(
    "Test Great Spells",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: mana_value_at_least(4),
                pay_life: false,
            },
            when: When::AsUsual,
        })])],
);

/// "You may cast spells from the top of your library by paying life equal to their mana value
/// rather than paying their mana costs."
static LIFE: CardDef = card(
    "Test Life For Spells",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::Any,
                pay_life: true,
            },
            when: When::AsUsual,
        })])],
);

/// A {X}{W} sorcery: "You gain X life."
static GROW: CardDef = card(
    "Test Grow",
    &[Face::EMPTY
        .cost(mana("{X}{W}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::X,
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &GREAT, &LIFE, &GROW]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (2, "Test Great Spells"),
    (2, "Test Life For Spells"),
    (2, "Test Grow"),
];

fn with(permissions: &[&CardDef], lands: usize) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for def in permissions {
        g.give(g.me, def.name, Zone::Battlefield);
    }
    for _ in 0..lands {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    let spell = g.on_top(g.me, GROW.name);
    (g, spell)
}

#[test]
fn x_is_at_least_what_the_permission_asks_for() {
    let (mut g, spell) = with(&[&GREAT], 3);
    assert!(!g.offers_cast(spell), "X can be 2 at most");
    let (mut g, spell) = with(&[&GREAT], 5);
    g.pick(cast(spell));
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::X);
    let values: Vec<_> = (0..d.len())
        .filter_map(|i| match d.candidates.option(Choice(i as u16)) {
            Some(Opt::Number(n)) => Some(n),
            _ => None,
        })
        .collect();
    assert_eq!(values, [3, 4]);
}

#[test]
fn a_cast_for_life_does_not_need_another_permissions_x() {
    let (mut g, spell) = with(&[&LIFE], 0);
    assert!(g.offers_cast(spell));
    let (mut g, spell) = with(&[&GREAT, &LIFE], 0);
    assert!(g.offers_cast(spell));
}
