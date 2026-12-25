//! Compleated ([CR 702.150a]) on test cards, for what the oracles can't confirm: the order in
//! which its controller applies it and another replacement of the loyalty counters, a copy of the
//! spell, and a planeswalker left with no loyalty.
//!
//! [CR 702.150a]: https://yawgatog.com/resources/magic-rules/#R702150a

use vellum_card::effect::build::{copy_spell, target};
use vellum_card::{Players, TargetSpec, mana};

use super::cast::{Game, cast, index_of};
use crate::facade::card::{
    Ability, CardDef, Face, ManaColor, ManaSet, Purpose, Replacement, Rewrite, Subtype, Subtypes,
    Supertypes, Types,
};
use crate::facade::filter::Filter;
use crate::facade::state::{CounterKind, Zone};
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

static SWAMP: CardDef = CardDef {
    name: "Test Swamp",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        supertypes: Supertypes::BASIC,
        types: Types::LAND,
        subtypes: crate::facade::card::SubtypeWords::new(Subtypes::of(&[Subtype::Swamp])),
        abilities: &[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))],
        ..Face::EMPTY
    }],
};

const fn walker(name: &'static str, faces: &'static [Face]) -> CardDef {
    CardDef {
        name,
        shape: vellum_card::definition::Shape::Single,
        tokens: &[],
        faces,
    }
}

/// {1}{B/P}: a planeswalker with loyalty 6 and compleated.
static WALKER: CardDef = walker(
    "Test Compleated Walker",
    &[Face {
        cost: mana("{1}{B/P}"),
        types: Types::PLANESWALKER,
        loyalty: Some(6),
        abilities: &[Ability::compleated()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// The same with loyalty 2.
static FRAIL: CardDef = walker(
    "Test Frail Walker",
    &[Face {
        cost: mana("{1}{B/P}"),
        types: Types::PLANESWALKER,
        loyalty: Some(2),
        abilities: &[Ability::compleated()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "If an effect would put one or more counters on a permanent you control, it puts twice that
/// many of those counters on that permanent instead."
static DOUBLER: CardDef = CardDef {
    name: "Test Loyalty Doubler",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::replacing(&Replacement::counters_put(
            &Filter::Whose(&Players::You),
            None,
            true,
            Rewrite::Multiply(2),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// {0}: "Copy target spell."
static ECHO: CardDef = CardDef {
    name: "Test Spell Echo",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&copy_spell(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

static CARDS: CardTable = CardTable::new(&[&SWAMP, &WALKER, &FRAIL, &DOUBLER, &ECHO]);
const DECK: &Decklist = &[
    (10, "Test Swamp"),
    (2, "Test Compleated Walker"),
    (2, "Test Frail Walker"),
    (1, "Test Loyalty Doubler"),
    (1, "Test Spell Echo"),
];

/// A game whose starting player has one Swamp, so that they can pay for {1}{B/P} only with 2
/// life, and `card` in hand.
fn game(card: &CardDef) -> (Game, crate::facade::ids::Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, "Test Swamp", Zone::Battlefield);
    let walker = g.give(g.me, card.name, Zone::Hand);
    (g, walker)
}

#[test]
fn life_paid_for_a_symbol_takes_two_loyalty_counters() {
    let (mut g, walker) = game(&WALKER);
    g.pick(cast(walker));
    assert_eq!(g.s.player(g.me).life(), 18);
    g.pass_both();
    assert_eq!(g.s.counters_of(walker, CounterKind::Loyalty), 4);
}

/// The affected object's controller chooses which replacement applies first (see CR 616.1): 6
/// doubled and then two fewer is 10, and two fewer and then doubled is 8.
#[test]
fn the_controller_orders_compleated_and_a_doubling() {
    for doubled_first in [true, false] {
        let (mut g, walker) = game(&WALKER);
        let doubler = g.give(g.me, DOUBLER.name, Zone::Battlefield);
        g.pick(cast(walker));
        g.pass_both();
        let d = g.current();
        assert_eq!(
            (d.kind, d.prompt.purpose, d.len()),
            (DecisionKind::ChooseObject, Purpose::Replace, 2),
            "{d:?}"
        );
        assert!(index_of(&d, Opt::Object(walker)).is_some());
        let first = if doubled_first { doubler } else { walker };
        g.pick(Opt::Object(first));
        let loyalty = g.s.counters_of(walker, CounterKind::Loyalty);
        assert_eq!(loyalty, if doubled_first { 10 } else { 8 });
    }
}

/// A copy of the spell was not cast (see CR 707.10), so nobody chose to pay life for it, and the
/// token it becomes enters with all of its loyalty.
#[test]
fn a_copy_of_the_spell_keeps_all_its_loyalty() {
    let (mut g, walker) = game(&WALKER);
    let echo = g.give(g.me, ECHO.name, Zone::Hand);
    g.pick(cast(walker));
    // Its one target, the planeswalker spell, is chosen without asking.
    g.pick(cast(echo));
    for _ in 0..3 {
        g.pass_both();
    }
    let loyalty: Vec<_> = (g.s.battlefield().iter())
        .filter(|&&slot| g.s.definition_name(&g.t, slot) == WALKER.name)
        .map(|&slot| (slot == walker, g.s.counters_of(slot, CounterKind::Loyalty)))
        .collect();
    assert_eq!(loyalty.len(), 2, "{loyalty:?}");
    assert!(loyalty.contains(&(true, 4)), "{loyalty:?}");
    assert!(loyalty.contains(&(false, 6)), "{loyalty:?}");
}

/// Loyalty stops at zero, and a planeswalker with none is put into its owner's graveyard (see
/// CR 704.5i).
#[test]
fn a_planeswalker_left_with_no_loyalty_dies() {
    let (mut g, walker) = game(&FRAIL);
    g.pick(cast(walker));
    g.pass_both();
    assert_eq!(g.s.counters_of(walker, CounterKind::Loyalty), 0);
    // State-based actions are performed as a player would next get priority (see CR 704.3).
    g.decide();
    assert_eq!(g.s.object(walker).zone(), Zone::Graveyard);
}
