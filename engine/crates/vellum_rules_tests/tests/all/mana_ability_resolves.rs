//! "Whenever a mana ability of this creature resolves" ([CR 605.3b], [CR 605.4a]) with the amount
//! of mana the creature produced, on each way that a mana ability is activated: by hand, as a
//! payment, with {T} or not, and by triggering on another creature's.
//!
//! [CR 605.3b]: https://yawgatog.com/resources/magic-rules/#R6053b
//! [CR 605.4a]: https://yawgatog.com/resources/magic-rules/#R6054a

use vellum_card::effect::build::{lose_life, permanents, you};
use vellum_card::{
    Added, Amount, Cost, CostPart, CounterKind, Effect, Filter, LayerSpec, ManaChange,
    Modification, Subject, Tapped, Term, Trigger,
};

use super::cast::Game;
use super::events::resolve_all;
use crate::facade::card::{Ability, CardDef, Face, ManaColor, ManaCost, ManaSet, Types};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

const GREEN: ManaSet = ManaSet::one(ManaColor::Green);

const fn creature(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities,
        ..Face::EMPTY
    }
}

/// "Each creature has 'Whenever a mana ability of this creature resolves, put a number of +1/+1
/// counters on it equal to the amount of mana this creature produced.'"
static LORD: CardDef = vellum_card::definition::card(
    "Test Lord",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::CREATURE)),
            condition: None,
            modifications: &[Modification::grant(0)],
        })])
        .grants(&[
            Ability::triggered(&Trigger::mana_ability_resolves(Subject::This)).effect(
                &Effect::AddCounters {
                    objects: vellum_card::Objects::This,
                    kind: CounterKind::PlusOne,
                    count: Amount::Carried,
                },
            ),
        ])],
);

static ELF: CardDef =
    vellum_card::definition::card("Test Elf", &[creature(&[Ability::tap_for_mana(GREEN)])]);

/// "{T}: Add {G} for each creature on the battlefield."
static PRIEST: CardDef = vellum_card::definition::card(
    "Test Priest",
    &[creature(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted(
            ManaColor::Green,
            Amount::Count(&permanents(Filter::Types(Types::CREATURE))),
        )],
    )])],
);

/// "{T}, Sacrifice this creature: Add {G}."
static SERVANT: CardDef = vellum_card::definition::card(
    "Test Servant",
    &[creature(&[Ability::mana(
        Cost::of(ManaCost::NONE, &[CostPart::TAP, CostPart::SACRIFICE]),
        GREEN,
    )])],
);

/// "Pay 1 life: Add {G}."
static OGRE: CardDef = vellum_card::definition::card(
    "Test Ogre",
    &[creature(&[Ability::mana(
        Cost::part(&CostPart::Life(1)),
        GREEN,
    )])],
);

/// "Whenever you tap a creature for mana, add an additional {G}."
static CUB: CardDef = vellum_card::definition::card(
    "Test Cub",
    &[creature(&[Ability::mana_change(&ManaChange::adds(
        Tapped::Your(Filter::Types(Types::CREATURE)),
        Added::Of(GREEN),
    ))])],
);

/// "If you tap a permanent for mana, it produces three times as much of that mana instead."
static TRIPLER: CardDef = vellum_card::definition::card(
    "Test Tripler",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::mana_change(&ManaChange::Multiplies {
            tapped: Filter::Any,
            by: 3,
        })])],
);

/// "You lose 1 life", for {G}.
static SPELL: CardDef = vellum_card::definition::card(
    "Test Spell",
    &[Face::EMPTY
        .cost(ManaCost::new(0, [0, 0, 0, 0, 1, 0]))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&lose_life(you(), 1))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LORD, &ELF, &PRIEST, &SERVANT, &OGRE, &CUB, &TRIPLER, &SPELL,
]);
const DECK: &Decklist = &[
    (4, "Test Lord"),
    (4, "Test Elf"),
    (4, "Test Priest"),
    (4, "Test Servant"),
    (4, "Test Ogre"),
    (4, "Test Cub"),
    (4, "Test Tripler"),
    (32, "Test Spell"),
];

/// A game with the lord and these permanents, and a spell to pay for, `by_hand` or not.
fn game(names: &[&str], by_hand: bool) -> (Game, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    if by_hand {
        g.s.set_profile(Profile {
            taps_mana: crate::facade::PlayerSet::only(g.me),
            ..Profile::EXACT
        });
    }
    g.give(g.me, "Test Lord", Zone::Battlefield);
    let slots = (names.iter())
        .map(|name| g.give(g.me, name, Zone::Battlefield))
        .collect();
    (g, slots)
}

fn counters(g: &Game, slot: Slot) -> u8 {
    g.s.counters_of(slot, CounterKind::PlusOne)
}

/// Activates the mana ability of `source` by hand, or has the payment for a spell do it.
fn make_mana(g: &mut Game, source: Slot, by_hand: bool) {
    let d = g.decide();
    let choice = (0..d.len())
        .map(crate::facade::Choice::at)
        .find(|&c| match d.candidates.option(c) {
            Some(Opt::Mana { slot, .. } | Opt::Activate { slot, .. }) => by_hand && slot == source,
            Some(Opt::Cast { .. }) => !by_hand,
            _ => false,
        })
        .unwrap_or_else(|| panic!("no way to make mana, by hand: {by_hand}: {d:?}"));
    g.choose(choice);
}

/// Taps the first of the permanents by hand, and in another game pays for a spell with it, and
/// checks how many counters each of them gets both ways.
fn check(names: &[&str], expected: &[u8]) {
    for by_hand in [true, false] {
        let (mut g, slots) = game(names, by_hand);
        g.give(g.me, "Test Spell", Zone::Hand);
        crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
        make_mana(&mut g, slots[0], by_hand);
        resolve_all(&g.t, &mut g.s, &mut g.x);
        let got: Vec<u8> = slots.iter().map(|&slot| counters(&g, slot)).collect();
        assert_eq!(got, expected, "{names:?}, by hand: {by_hand}");
        assert_eq!(g.s.check_invariants(&g.t), Ok(()));
    }
}

#[test]
fn a_plain_mana_ability_counts_its_mana() {
    check(&["Test Elf"], &[1]);
}

#[test]
fn a_counted_product_counts_all_its_mana() {
    check(&["Test Priest", "Test Cub"], &[2, 1]);
}

#[test]
fn a_multiplier_changes_what_the_creature_produced() {
    check(&["Test Elf", "Test Tripler"], &[3, 0]);
    check(&["Test Priest", "Test Tripler"], &[3, 0]);
}

#[test]
fn an_added_mana_counts_for_the_creature_whose_ability_added_it() {
    check(&["Test Elf", "Test Cub"], &[1, 1]);
}

#[test]
fn a_mana_ability_without_a_tap_symbol_counts() {
    check(&["Test Ogre", "Test Cub"], &[1, 0]);
}

#[test]
fn a_creature_sacrificed_for_the_cost_has_no_ability_but_the_cub_added_mana() {
    // Only a payment sacrifices it: by hand it is not offered while nothing needs its mana.
    let (mut g, slots) = game(&["Test Servant", "Test Cub"], false);
    g.give(g.me, "Test Spell", Zone::Hand);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    make_mana(&mut g, slots[0], false);
    assert_eq!(g.s.object(slots[0]).zone(), Zone::Graveyard);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(counters(&g, slots[1]), 1);
}
