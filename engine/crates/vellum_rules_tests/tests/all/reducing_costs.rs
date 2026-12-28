//! What a caster gives up to reduce a spell's cost, an emerge cost's creature or any number of
//! permanents, with the other changes to that cost and with mana abilities that would use the
//! same permanent up (see CR 601.2f and CR 601.2h).

use vellum_card::prelude::*;

use super::cast::{Game, index_of};
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Decklist, Opt, Payment, Profile};
use vellum_card::{Castings, FaceIx};

mod offering;

static ISLAND: CardDef = card(
    "Test Island",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))])],
);

static MOUNTAIN: CardDef = card(
    "Test Mountain",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))])],
);

/// A {3} creature with no abilities.
static OGRE: CardDef = card(
    "Test Ogre",
    &[Face::EMPTY
        .cost(mana("{3}"))
        .types(Types::CREATURE)
        .power_toughness(3, 3)],
);

static SACRIFICE_CREATURE: [CostPart; 1] = [CostPart::sacrifice(creature())];

/// {4}{U} 3/3 creature. Emerge {1}{U}.
static EMERGER: CardDef = card(
    "Test Emerger",
    &[Face::EMPTY
        .cost(mana("{4}{U}"))
        .types(Types::CREATURE)
        .power_toughness(3, 3)
        .casting(&[CastingOption::emerge(mana("{1}{U}"), &SACRIFICE_CREATURE)])],
);

/// {3}{U} sorcery. "As an additional cost to cast this spell, you may sacrifice any number of
/// nonland permanents. This spell costs {1} less to cast for each permanent sacrificed this
/// way." You gain 1 life.
static DEVOURER: CardDef = card(
    "Test Devourer",
    &[Face::EMPTY
        .cost(mana("{3}{U}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])
        .casting(&[CastingOption::ReducingSacrifice {
            filter: nonland(),
            less: 1,
        }])],
);

/// "Sacrifice a creature: Add {U}."
static ALTAR: CardDef = card(
    "Test Altar",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::mana(
            Cost::of_parts(&SACRIFICE_CREATURE),
            ManaSet::one(ManaColor::Blue),
        )])],
);

/// "{1}, {T}, Sacrifice this artifact: Add one mana of any color."
static STAR: CardDef = card(
    "Test Star",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]),
            ManaSet::any_color(1),
        )])],
);

/// "Creature spells cost {2} more to cast."
static TAX_RULE: RuleChange =
    RuleChange::spell_costs(Players::EachPlayer, Filter::Any, SpellCost::More(2));
static TAX: CardDef = card(
    "Test Tax",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&TAX_RULE)])],
);

/// "Each spell that would cost less than three mana to cast costs three mana to cast."
static FLOOR_RULE: RuleChange =
    RuleChange::spell_costs(Players::EachPlayer, Filter::Any, SpellCost::AtLeast(3));
static FLOOR: CardDef = card(
    "Test Floor",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&FLOOR_RULE)])],
);

static CARDS: CardTable = CardTable::new(&[
    &ISLAND, &MOUNTAIN, &OGRE, &EMERGER, &DEVOURER, &ALTAR, &STAR, &TAX, &FLOOR,
]);

const DECK: &Decklist = &[
    (12, "Test Island"),
    (6, "Test Mountain"),
    (6, "Test Ogre"),
    (2, "Test Emerger"),
    (2, "Test Devourer"),
    (2, "Test Altar"),
    (2, "Test Star"),
    (1, "Test Tax"),
    (1, "Test Floor"),
];

/// A game with `permanents` on the battlefield and `spell` in hand, whose slot it returns.
fn with(permanents: &[(usize, &CardDef)], spell: &CardDef) -> (Game, Slot) {
    let profile = Profile {
        payment: Payment::KeepMostPayable,
        ..Profile::EXACT
    };
    let mut g = Game::with(&CARDS, DECK, profile);
    for &(n, def) in permanents {
        for _ in 0..n {
            g.give(g.me, def.name, Zone::Battlefield);
        }
    }
    let spell = g.give(g.me, spell.name, Zone::Hand);
    (g, spell)
}

fn cast(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

const EMERGE: Castings = Castings::only(0);

fn emerges(permanents: &[(usize, &CardDef)]) -> bool {
    let (mut g, spell) = with(permanents, &EMERGER);
    index_of(&g.current(), cast(spell, EMERGE)).is_some()
}

fn devours(permanents: &[(usize, &CardDef)]) -> bool {
    let (mut g, spell) = with(permanents, &DEVOURER);
    index_of(&g.current(), cast(spell, Castings::NONE)).is_some()
}

#[test]
fn the_reduction_of_an_emerge_cost_also_pays_a_cost_increase() {
    // {1}{U}, {2} more, less the Ogre's mana value of 3, is {U}.
    assert!(emerges(&[(1, &ISLAND), (1, &OGRE), (1, &TAX)]));
}

#[test]
fn a_minimum_comes_after_every_reduction() {
    // {1}{U} less 3 is {U}, which the minimum makes {2}{U}.
    assert!(!emerges(&[(2, &ISLAND), (1, &OGRE), (1, &FLOOR)]));
    assert!(emerges(&[(3, &ISLAND), (1, &OGRE), (1, &FLOOR)]));
    // Four permanents take {3}{U} to {U}, and the one left over takes nothing off the minimum.
    assert!(!devours(&[(2, &ISLAND), (3, &OGRE), (1, &FLOOR)]));
    assert!(devours(&[(3, &ISLAND), (3, &OGRE), (1, &FLOOR)]));
}

#[test]
fn sacrifices_beyond_the_printed_generic_mana_pay_a_cost_increase() {
    // {3}{U} and {2} more is {5}{U}: four Ogres and the enchantment leave {U}.
    assert!(devours(&[(1, &ISLAND), (4, &OGRE), (1, &TAX)]));
    assert!(!devours(&[(1, &ISLAND), (3, &OGRE), (1, &TAX)]));
}

#[test]
fn a_permanent_given_up_for_a_spell_is_not_also_sacrificed_for_mana() {
    // The Ogre reduces {1}{U} to {U} or makes the {U}, not both.
    assert!(!emerges(&[(1, &OGRE), (1, &ALTAR)]));
    assert!(emerges(&[(2, &OGRE), (1, &ALTAR)]));
    // {3}{U} with no land: the Altar and two Ogres reduce it to {U}, for which a third is needed.
    assert!(!devours(&[(2, &OGRE), (1, &ALTAR)]));
    assert!(devours(&[(3, &OGRE), (1, &ALTAR)]));
}

#[test]
fn a_cast_that_gives_up_only_some_mana_makers_is_offered() {
    // {3}{U} with three Mountains and two Stars: one Star makes the {U} with a Mountain, and
    // the other must be sacrificed for the spell, because it makes no mana it doesn't cost.
    assert!(devours(&[(3, &MOUNTAIN), (2, &STAR)]));
    assert!(!devours(&[(3, &MOUNTAIN), (1, &STAR)]));
}

#[test]
fn a_cast_that_gives_up_only_some_mana_makers_can_be_finished() {
    let (mut g, spell) = with(&[(3, &MOUNTAIN), (2, &STAR)], &DEVOURER);
    g.pick(cast(spell, Castings::NONE));
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert!(g.s.spell(g.s.object_ref(spell)).is_some());
    let left = |name: &str| {
        let of_name = |slot: &&Slot| g.s.definition_name(&g.t, **slot) == name;
        let mine = g.s.battlefield().iter().filter(of_name);
        mine.filter(|&&slot| !g.s.object(slot).is_tapped()).count()
    };
    // One Star is sacrificed for the spell and the other for its {U}.
    assert_eq!((left("Test Star"), left("Test Mountain")), (0, 0));
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);
}
