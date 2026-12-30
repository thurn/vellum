//! When a cost that takes cards from a single graveyard, or cards with different names from a
//! hand, can be paid.

use vellum_card::definition::card;
use vellum_card::effect::build::{draw, you};
use vellum_card::{Ability, CardDef, Cost, CostPart, Face, Filter, ObjectAbility, Types, mana};

use super::cast::{Game, ISLAND, index_of};
use crate::facade::card::Purpose;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Decklist, Opt, Profile};

static SOIL: CardDef = card(
    "Test Soil",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::of(
            mana("{0}"),
            &[CostPart::exile_from_one_graveyard(
                Filter::Types(Types::CREATURE),
                2,
            )],
        ))
        .effect(&draw(you(), 1))],
        ..Face::EMPTY
    }],
);

static SPHINX: CardDef = card(
    "Test Sphinx",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::of(
            mana("{0}"),
            &[CostPart::discard_different_names(Filter::Any, 3)],
        ))
        .effect(&draw(you(), 1))],
        ..Face::EMPTY
    }],
);

static BODY: [Face; 1] = [Face {
    types: Types::CREATURE,
    power: Some(1),
    toughness: Some(1),
    ..Face::EMPTY
}];
static BEAR: CardDef = card("Test Bear", &BODY);
static ELK: CardDef = card("Test Elk", &BODY);
static OX: CardDef = card("Test Ox", &BODY);

static CARDS: CardTable = CardTable::new(&[&ISLAND, &SOIL, &SPHINX, &BEAR, &ELK, &OX]);

const DECK: &Decklist = &[
    (20, "Test Island"),
    (4, "Test Soil"),
    (4, "Test Sphinx"),
    (8, "Test Bear"),
    (4, "Test Elk"),
    (4, "Test Ox"),
];

/// Whether player 1 can activate `source` with `mine` and `theirs` in `zone`.
fn can_activate(source: &CardDef, zone: Zone, mine: &[&CardDef], theirs: &[&CardDef]) -> bool {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let slot = g.give(g.me, source.name, Zone::Battlefield);
    let (me, them) = (g.me, g.them);
    for def in mine {
        g.give(me, def.name, zone);
    }
    for def in theirs {
        g.give(them, def.name, zone);
    }
    let activate = Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    };
    index_of(&g.current(), activate).is_some()
}

/// See CR 118.3: two creature cards must be in one graveyard, whoever's it is.
#[test]
fn a_single_graveyard_must_hold_every_card_of_the_cost() {
    let zone = Zone::Graveyard;
    assert!(can_activate(&SOIL, zone, &[], &[&BEAR, &ELK]));
    assert!(can_activate(&SOIL, zone, &[&BEAR, &ELK], &[]));
    assert!(!can_activate(&SOIL, zone, &[&BEAR], &[&ELK]));
}

/// See CR 118.3: the names are counted, not the cards.
#[test]
fn a_discard_of_different_names_needs_that_many_names() {
    let zone = Zone::Hand;
    assert!(can_activate(&SPHINX, zone, &[&BEAR, &ELK, &OX], &[]));
    assert!(!can_activate(
        &SPHINX,
        zone,
        &[&BEAR, &BEAR, &BEAR, &ELK],
        &[]
    ));
}

/// A graveyard with just enough cards is taken whole, though the other has a creature card too.
#[test]
fn the_cost_takes_both_cards_of_the_only_graveyard_that_holds_enough() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let slot = g.give(g.me, SOIL.name, Zone::Battlefield);
    let (me, them) = (g.me, g.them);
    let kept = g.give(me, BEAR.name, Zone::Graveyard);
    let taken = [
        g.give(them, BEAR.name, Zone::Graveyard),
        g.give(them, ELK.name, Zone::Graveyard),
    ];
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    });
    while g.current().prompt.purpose == Purpose::ExileCost {
        g.choose(Choice(0));
    }
    for slot in taken {
        assert_eq!(g.s.object(slot).zone(), Zone::Exile);
    }
    assert_eq!(g.s.object(kept).zone(), Zone::Graveyard);
    assert_eq!(g.s.stack().len(), 1, "the ability is on the stack");
}
