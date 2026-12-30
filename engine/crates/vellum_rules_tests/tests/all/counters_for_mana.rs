//! Casting a spell for its player's energy rather than its mana cost: for the {E} a rule change
//! names, and for as many as its mana value where a resolving effect offers the cast. Such an offer
//! may ask for generic mana instead ("by paying {1} rather than paying its mana cost"). It is an
//! alternative cost ([CR 118.9]): "An alternative cost is a cost listed in a spell's text, or
//! applied to it from another effect, that its controller may pay rather than paying the spell's
//! mana cost." So X is 0, cost increases are still paid, and it is never paid with another.
//!
//! [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189

use vellum_card::definition::Shape;
use vellum_card::effect::build::{exile, may_cast_on, sequence, those, top_of_library, you};
use vellum_card::{CastTerms, CostPart, CounterKind, RuleChange, SpellCost};

mod chosen_color_instead;
mod land_changes;
mod shared;

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{
    Ability, CardDef, CastingOption, Castings, Face, FaceIx, ManaCost, Players, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::table::Capability;
use crate::facade::{CardTable, Decklist, Opt, Profile};

const ENERGY: CounterKind = CounterKind::Energy;
/// Paying the cost that a rule change gives and no keyword names.
const FOR_COUNTERS: Castings = Castings::NONE.with_keyed(2);

const fn def(name: &'static str, faces: &'static [Face]) -> CardDef {
    CardDef {
        name,
        shape: Shape::Single,
        tokens: &[],
        faces,
    }
}

const fn creature(cost: ManaCost) -> Face {
    Face {
        cost,
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

/// "You may cast creature spells by paying {E} rather than paying their mana costs. If you cast a
/// spell this way, you may cast it as though it had flash."
static FOR_ENERGY: RuleChange = RuleChange::cast_by_paying_counters_as_instant(
    Players::You,
    Filter::Types(Types::CREATURE),
    &[CostPart::PayCounters(ENERGY, 1)],
);
static PRAYERS: CardDef = def(
    "Test Prayers",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&FOR_ENERGY)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "You may cast creature spells without paying their mana costs", with no word of flash.
static FREE: RuleChange =
    RuleChange::cast_without_paying(Players::You, Filter::Types(Types::CREATURE), None);
static OMNI: CardDef = def(
    "Test Omni",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&FREE)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static TAX_RULE: RuleChange =
    RuleChange::spell_costs(Players::EachPlayer, Filter::Any, SpellCost::More(1));
static TAX: CardDef = def(
    "Test Tax",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::rule_change(&TAX_RULE)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static BEAR: CardDef = def("Test Bear", &[creature(ManaCost::generic(2))]);
static X_BEAR: CardDef = def(
    "Test X Bear",
    &[creature(ManaCost {
        x: 1,
        ..ManaCost::generic(1)
    })],
);
/// A creature with an alternative cost of its own.
static AMBUSHER: CardDef = def(
    "Test Ambusher",
    &[Face {
        casting: &[CastingOption::Alternative {
            condition: None,
            cost: ManaCost::NONE,
            parts: &[],
        }],
        ..creature(ManaCost::generic(3))
    }],
);

/// "Exile the top card of your library. You may cast that card by paying an amount of {E} equal to
/// its mana value rather than paying its mana cost."
static OFFER: CardDef = def(
    "Test Offer",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&sequence(&[
            exile(top_of_library(&Players::You, 1)),
            may_cast_on(
                you(),
                those(),
                &CastTerms::PLAIN.paying_counters_for_mana_value(ENERGY),
            ),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Exile the top card of your library. You may cast that card by paying {1} rather than paying its
/// mana cost."
static FOR_ONE: CardDef = def(
    "Test Offer For One",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&sequence(&[
            exile(top_of_library(&Players::You, 1)),
            may_cast_on(
                you(),
                those(),
                &CastTerms {
                    instead: Some(ManaCost::generic(1)),
                    ..CastTerms::PLAIN
                },
            ),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &PRAYERS, &OMNI, &TAX, &BEAR, &X_BEAR, &AMBUSHER, &OFFER, &FOR_ONE,
]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Prayers"),
    (4, "Test Omni"),
    (4, "Test Tax"),
    (4, "Test Bear"),
    (4, "Test X Bear"),
    (4, "Test Ambusher"),
    (4, "Test Offer"),
    (4, "Test Offer For One"),
];

fn cast_with(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

fn offered(g: &mut Game, opt: Opt) -> bool {
    index_of(&g.current(), opt).is_some()
}

/// A game in which the first player controls `permanents` and has `energy` energy.
fn game(permanents: &[&'static str], energy: u8) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for name in permanents {
        g.give(g.me, name, Zone::Battlefield);
    }
    g.s.add_player_counters(g.me, ENERGY, energy)
        .expect("room for the counters");
    g
}

fn energy(g: &Game) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player_counters_of(g.me, ENERGY))
}

#[test]
fn a_creature_is_cast_for_the_energy_the_rule_names() {
    let mut g = game(&["Test Prayers"], 2);
    assert!(g.t.can(Capability::KeyedCostRule) && g.t.can(Capability::PlayerCounters));
    let bear = g.give(g.me, "Test Bear", Zone::Hand);
    assert!(!offered(&mut g, cast(bear)));
    assert!(!offered(&mut g, cast_with(bear, Castings::FREE)));
    g.pick(cast_with(bear, FOR_COUNTERS));
    assert!(g.s.stack()[0].costs().granted_keyed().is_some());
    assert_eq!(energy(&g), 1);
    g.pass_both();
    assert_eq!(g.s.object(bear).zone(), Zone::Battlefield);
}

#[test]
fn a_player_without_energy_is_offered_no_such_cast() {
    let mut g = game(&["Test Prayers"], 0);
    let bear = g.give(g.me, "Test Bear", Zone::Hand);
    assert!(!offered(&mut g, cast_with(bear, FOR_COUNTERS)));
}

#[test]
fn a_cost_increase_is_paid_beside_the_energy() {
    let mut g = game(&["Test Prayers", "Test Tax"], 1);
    let bear = g.give(g.me, "Test Bear", Zone::Hand);
    assert!(!offered(&mut g, cast_with(bear, FOR_COUNTERS)));
    let land = g.give(g.me, "Test Land", Zone::Battlefield);
    g.pick(cast_with(bear, FOR_COUNTERS));
    assert_eq!(energy(&g), 0);
    assert!(g.s.object(land).is_tapped());
}

#[test]
fn x_is_zero_and_no_other_alternative_cost_joins_the_energy() {
    let mut g = game(&["Test Prayers"], 1);
    let ambusher = g.give(g.me, "Test Ambusher", Zone::Hand);
    let both = Castings::only(0).with_keyed(2);
    assert!(!offered(&mut g, cast_with(ambusher, both)));
    assert!(offered(&mut g, cast_with(ambusher, FOR_COUNTERS)));
    let bear = g.give(g.me, "Test X Bear", Zone::Hand);
    g.pick(cast_with(bear, FOR_COUNTERS));
    assert_eq!(energy(&g), 0);
    g.pass_both();
    assert_eq!(g.s.object(bear).zone(), Zone::Battlefield);
}

/// The flash of one rule's cost is not lent to another rule's free cost (see CR 601.3b).
#[test]
fn only_the_cast_for_energy_has_flash() {
    let mut g = game(&["Test Prayers", "Test Omni"], 2);
    let first = g.give(g.me, "Test Bear", Zone::Hand);
    let second = g.give(g.me, "Test X Bear", Zone::Hand);
    assert!(offered(&mut g, cast_with(first, Castings::FREE)));
    g.pick(cast_with(first, FOR_COUNTERS));
    // The first spell is still on the stack, so only a spell with flash may be cast.
    assert!(offered(&mut g, cast_with(second, FOR_COUNTERS)));
    assert!(!offered(&mut g, cast_with(second, Castings::FREE)));
}

/// Casts the sorcery that offers the top card of the library, `card`, and resolves it.
fn offer(g: &mut Game, card: &'static str) -> Slot {
    offer_by(g, "Test Offer", card)
}

fn offer_by(g: &mut Game, sorcery: &'static str, card: &'static str) -> Slot {
    let sorcery = g.give(g.me, sorcery, Zone::Hand);
    let top = g.give(g.me, card, Zone::Library);
    g.pick(cast(sorcery));
    g.pass_both();
    top
}

#[test]
fn an_offer_takes_energy_equal_to_the_mana_value() {
    let mut g = game(&[], 3);
    let bear = offer(&mut g, "Test Bear");
    g.pick(cast(bear));
    assert_eq!(energy(&g), 1);
    assert_eq!(g.s.object(bear).zone(), Zone::Stack);
}

#[test]
fn an_offer_counts_x_as_zero() {
    let mut g = game(&[], 1);
    let bear = offer(&mut g, "Test X Bear");
    g.pick(cast(bear));
    assert_eq!(energy(&g), 0);
}

#[test]
fn an_offer_that_costs_too_much_leaves_the_card_in_exile() {
    let mut g = game(&[], 1);
    let bear = offer(&mut g, "Test Bear");
    assert_eq!(g.s.object(bear).zone(), Zone::Exile);
    assert_eq!(energy(&g), 1);
}

fn untapped(g: &Game, lands: &[Slot]) -> usize {
    (lands.iter())
        .filter(|&&land| !g.s.object(land).is_tapped())
        .count()
}

#[test]
fn an_offer_for_one_mana_takes_that_and_x_is_zero() {
    for card in ["Test Bear", "Test X Bear", "Test Ambusher"] {
        let mut g = game(&[], 0);
        let lands = [(); 2].map(|()| g.give(g.me, "Test Land", Zone::Battlefield));
        let bear = offer_by(&mut g, "Test Offer For One", card);
        g.pick(cast(bear));
        assert_eq!(untapped(&g, &lands), 1, "{card}");
        assert_eq!(g.s.object(bear).zone(), Zone::Stack);
    }
}

#[test]
fn an_offer_for_one_mana_needs_it_and_any_increase() {
    for (tax, lands, castable) in [(false, 0, false), (true, 1, false), (true, 2, true)] {
        let mut g = game(&[], 0);
        let sorcery = g.give(g.me, "Test Offer For One", Zone::Hand);
        let bear = g.give(g.me, "Test Bear", Zone::Library);
        g.pick(cast(sorcery));
        for _ in 0..lands {
            g.give(g.me, "Test Land", Zone::Battlefield);
        }
        if tax {
            g.give(g.them, "Test Tax", Zone::Battlefield);
        }
        g.pass_both();
        assert_eq!(offered(&mut g, cast(bear)), castable, "{lands} lands");
    }
}
