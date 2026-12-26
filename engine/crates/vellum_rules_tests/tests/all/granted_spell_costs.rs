//! "Creatures you control have 'Spells your opponents cast that target this creature cost {1} more
//! to cast.'": a change to spell costs that another object grants to a permanent. Each instance
//! that a permanent has raises the cost on its own ([CR 113.2c]): "If an object has multiple
//! instances of the same ability, each instance functions independently."
//!
//! [CR 113.2c]: https://yawgatog.com/resources/magic-rules/#R1132c

use vellum_card::effect::build::{destroy, target};
use vellum_card::phrases::targets_this;
use vellum_card::{
    Ability, CardDef, Face, Filter, LayerSpec, ManaCost, Modification, Objects, Players,
    RuleChange, SpellCost, TargetSpec, Types, card,
};

use super::LAND;
use super::cast::{Game, cast, object_index};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Profile};

const CREATURES: Filter = Filter::Types(Types::CREATURE);

const YOUR_CREATURES: Objects = Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[CREATURES, Filter::Whose(&Players::You)]),
};

static WARDEN: CardDef = card(
    "Test Warden",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: YOUR_CREATURES,
            condition: None,
            modifications: &[Modification::grant(0)],
        })])
        .grants(&[Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            targets_this(),
            SpellCost::More(1),
        ))])],
);

/// "Creatures lose all abilities."
static HUSH: CardDef = card(
    "Test Hush",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: Zone::Battlefield,
                filter: CREATURES,
            },
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })])],
);

static BEAR: CardDef = card(
    "Test Bear",
    &[Face {
        power: Some(2),
        toughness: Some(2),
        ..Face::EMPTY
    }
    .types(Types::CREATURE)],
);

/// {1}: "Destroy target creature."
static BOLT: CardDef = card(
    "Test Bolt",
    &[Face {
        cost: ManaCost::generic(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }
    .types(Types::INSTANT)
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature()])
        .effect(&destroy(target()))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &WARDEN, &HUSH, &BEAR, &BOLT]);

const DECK: &Decklist = &[
    (30, "Test Land"),
    (4, "Test Warden"),
    (2, "Test Hush"),
    (4, "Test Bear"),
    (4, "Test Bolt"),
];

/// A game in which `me` has the spell and `lands` lands, and `theirs` has a creature and `wardens`
/// Wardens.
fn game(lands: usize, wardens: usize) -> (Game, Slot, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let bolt = g.give(me, BOLT.name, Zone::Hand);
    for _ in 0..lands {
        g.give(me, LAND.name, Zone::Battlefield);
    }
    for _ in 0..wardens {
        g.give(them, WARDEN.name, Zone::Battlefield);
    }
    let bear = g.give(them, BEAR.name, Zone::Battlefield);
    (g, bolt, bear)
}

fn untapped(g: &Game, player: Seat) -> usize {
    (g.s.battlefield().iter())
        .filter(|&&slot| {
            g.s.controller(slot) == player
                && g.s.definition_name(&g.t, slot) == LAND.name
                && !g.s.object(slot).is_tapped()
        })
        .count()
}

/// Two objects that grant the ability tax the spell twice.
#[test]
fn each_granted_instance_raises_the_cost() {
    for wardens in 0..3 {
        let (mut g, bolt, _) = game(wardens, wardens);
        assert!(!g.offers_cast(bolt), "{wardens} lands");
        let (mut g, bolt, bear) = game(4, wardens);
        g.pick(cast(bolt));
        assert_eq!(untapped(&g, g.me), 3 - wardens);
        g.pass_both();
        assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
    }
}

/// The ability is of the creature that has it: a spell on another creature costs no more, so with
/// one land that creature is the only target.
#[test]
fn a_spell_that_targets_another_creature_costs_no_more() {
    let (mut g, bolt, theirs) = game(1, 1);
    let mine = g.give(g.me, BEAR.name, Zone::Battlefield);
    g.pick(cast(bolt));
    g.pass_both();
    assert_eq!(g.s.object(mine).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(theirs).zone(), Zone::Battlefield);

    let (mut g, bolt, theirs) = game(2, 1);
    let mine = g.give(g.me, BEAR.name, Zone::Battlefield);
    g.pick(cast(bolt));
    let d = g.current();
    assert!(object_index(&d, mine).is_some() && object_index(&d, theirs).is_some());
}

/// A creature that then loses all abilities doesn't have the granted one either (see CR 613.7).
#[test]
fn a_creature_without_the_ability_is_not_taxed() {
    let (mut g, bolt, _) = game(1, 1);
    assert!(!g.offers_cast(bolt));
    g.give(g.me, HUSH.name, Zone::Battlefield);
    assert!(g.offers_cast(bolt));
}
