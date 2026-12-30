//! Counters that stay on a creature as it changes zones ([`Ability::retain_counters_except`], an
//! exception to [CR 122.2]): more kinds than a card's scenario sets up, counters it enters with as
//! well, and a creature that dies together with what took its abilities away.
//!
//! [CR 122.2]: https://yawgatog.com/resources/magic-rules/#R1222

use vellum_card::Replacement;
use vellum_card::prelude::*;

use super::LAND;
use super::cast::Game;
use super::countdowns::settle;
use crate::facade::card::ObjectAbility;
use crate::facade::{CardTable, Decklist, Opt, Profile, Slot};

/// "This enters with a +1/+1 counter on it. Counters remain on this as it moves to any zone other
/// than a player's hand or library."
static KEEPER: CardDef = card(
    "Test Keeper",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        has_mana_cost: true,
        abilities: &[
            Ability::replacing(&Replacement::enters_with_counters(
                CounterKind::PlusOne,
                &Amount::Fixed(1),
            )),
            Ability::retain_counters_except(ZoneSet::HAND.union(ZoneSet::LIBRARY)),
        ],
        ..Face::EMPTY
    }],
);
/// "All creatures lose all abilities."
static SILENCER: CardDef = card(
    "Test Silencer",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::CREATURE)),
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })],
        ..Face::EMPTY
    }],
);
/// "{0}: Destroy all creatures." and "{0}: Return each creature card from your graveyard to the
/// battlefield."
static ALTAR: CardDef = card(
    "Test Altar",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[
            Ability::activated(Cost::NONE)
                .effect(&destroy(permanents(Filter::Types(Types::CREATURE)))),
            Ability::activated(Cost::NONE).effect(&return_to_battlefield(cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            ))),
            // The layers read keyword counters only in a game with a card that puts them.
            Ability::activated(Cost::NONE).effect(&add_counters(this(), CounterKind::Flying, 1)),
        ],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &KEEPER, &SILENCER, &ALTAR]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (4, KEEPER.name),
    (4, SILENCER.name),
    (4, ALTAR.name),
];
const DESTROY: ObjectAbility = ObjectAbility::own(0);
const RETURN: ObjectAbility = ObjectAbility::own(1);

const KINDS: &[(CounterKind, u8)] = &[
    (CounterKind::PlusOne, 2),
    (CounterKind::Stun, 3),
    (CounterKind::Charge, 1),
    (CounterKind::Oil, 4),
    (CounterKind::Loyalty, 2),
    (CounterKind::Flying, 1),
];

fn put(g: &mut Game, slot: Slot, counters: &[(CounterKind, u8)]) {
    for &(kind, n) in counters {
        let object = g.s.current(g.s.object_ref(slot)).unwrap();
        let _ = g.s.add_counters(object, kind, n, true).unwrap();
    }
}

fn activate(g: &mut Game, altar: Slot, ability: ObjectAbility) {
    g.pick(Opt::Activate {
        slot: altar,
        ability,
    });
    settle(g);
}

#[test]
fn every_kind_of_counter_goes_with_a_creature_and_joins_those_it_enters_with() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let altar = g.give(g.me, ALTAR.name, Zone::Battlefield);
    let keeper = g.give(g.me, KEEPER.name, Zone::Battlefield);
    put(&mut g, keeper, KINDS);
    activate(&mut g, altar, DESTROY);
    assert_eq!(g.s.object(keeper).zone(), Zone::Graveyard);
    assert_eq!(g.s.power(&g.t, keeper), 5);
    assert!(g.s.keywords(&g.t, keeper).contains(Keywords::FLYING));
    activate(&mut g, altar, RETURN);
    assert_eq!(g.s.object(keeper).zone(), Zone::Battlefield);
    for &(kind, n) in KINDS {
        let entered = u8::from(kind == CounterKind::PlusOne);
        assert_eq!(g.s.counters_of(keeper, kind), n + entered, "{kind:?}");
    }
    assert_eq!(g.s.derived(keeper).power, 6);
    assert!(g.s.derived(keeper).keywords.contains(Keywords::FLYING));
}

/// The creature is read as it was before anything moved, so it had no abilities, whichever of the
/// two leaves first.
#[test]
fn a_creature_that_dies_with_what_took_its_abilities_keeps_no_counters() {
    for silencer_first in [false, true] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let altar = g.give(g.me, ALTAR.name, Zone::Battlefield);
        if silencer_first {
            g.give(g.me, SILENCER.name, Zone::Battlefield);
        }
        let keeper = g.give(g.me, KEEPER.name, Zone::Battlefield);
        if !silencer_first {
            g.give(g.me, SILENCER.name, Zone::Battlefield);
        }
        put(&mut g, keeper, &[(CounterKind::PlusOne, 2)]);
        activate(&mut g, altar, DESTROY);
        assert_eq!(g.s.object(keeper).zone(), Zone::Graveyard);
        assert!(!g.s.counters(keeper).any());
        assert_eq!(g.s.power(&g.t, keeper), 3);
    }
}
