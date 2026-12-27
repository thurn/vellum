//! "Each other multicolored creature you control gets +1/+1 for each of its colors"
//! ([`Amount::ColorsOf`] of [`Objects::Those`]), with test-only cards: each creature counts its own
//! colors (see CR 105.2) as layer 5 left them, and the bonus applies in layer 7c (see CR 613.4c).

use vellum_card::prelude::*;

use super::LAND;
use super::cast::Game;
use crate::facade::continuous::layers::refresh;
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Decklist, Profile};

static ITS_COLORS: Amount = Amount::ColorsOf(Objects::Those);

const WHITE_GREEN: Colors = Colors::WHITE.union(Colors::GREEN);

const fn body(colors: Colors) -> Face {
    Face {
        types: Types::CREATURE,
        colors,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }
}

static KNIGHT: CardDef = card(
    "Test Knight",
    &[
        body(WHITE_GREEN).abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Multicolored,
                Filter::Types(Types::CREATURE),
                yours(),
            ]))),
            condition: None,
            modifications: &[Modification::plus_pt_by(&ITS_COLORS, &ITS_COLORS)],
        })]),
    ],
);
static TWO: CardDef = card("Test Two Colors", &[body(WHITE_GREEN)]);
static THREE: CardDef = card(
    "Test Three Colors",
    &[body(WHITE_GREEN.union(Colors::BLUE))],
);
static ONE: CardDef = card("Test One Color", &[body(Colors::WHITE)]);

/// "All creatures are [colors]", in addition to their other colors or in place of them.
const fn painter(change: &'static [Modification]) -> LayerSpec {
    LayerSpec {
        affected: permanents(Filter::Types(Types::CREATURE)),
        condition: None,
        modifications: change,
    }
}
static ALSO_RED: CardDef = card(
    "Test Also Red",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&painter(&[
            Modification::AddColors(Colors::RED),
        ]))])],
);
static ALL_BLACK: CardDef = card(
    "Test All Black",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&painter(&[
            Modification::SetColors(Colors::BLACK),
        ]))])],
);

static CARDS: CardTable =
    CardTable::new(&[&LAND, &KNIGHT, &TWO, &THREE, &ONE, &ALSO_RED, &ALL_BLACK]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, KNIGHT.name),
    (2, TWO.name),
    (2, THREE.name),
    (2, ONE.name),
    (1, ALSO_RED.name),
    (1, ALL_BLACK.name),
];

fn sizes(g: &mut Game, slots: &[Slot]) -> Vec<(i64, i64)> {
    use vellum_kernel::Number as _;
    refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    (slots.iter())
        .map(|&slot| {
            (
                g.s.power(&g.t, slot).to_i64(),
                g.s.toughness(&g.t, slot).to_i64(),
            )
        })
        .collect()
}

#[test]
fn each_other_multicolored_creature_you_control_counts_its_own_colors() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let knight = g.give(me, KNIGHT.name, Zone::Battlefield);
    let two = g.give(me, TWO.name, Zone::Battlefield);
    let three = g.give(me, THREE.name, Zone::Battlefield);
    let one = g.give(me, ONE.name, Zone::Battlefield);
    let theirs = g.give(g.them, THREE.name, Zone::Battlefield);
    let all = [knight, two, three, one, theirs];
    assert_eq!(
        sizes(&mut g, &all),
        [(1, 1), (3, 3), (4, 4), (1, 1), (1, 1)]
    );
    // Two of them change each other, and each changes the others.
    let second = g.give(me, KNIGHT.name, Zone::Battlefield);
    assert_eq!(
        sizes(&mut g, &[knight, second, two, three, one]),
        [(3, 3), (3, 3), (5, 5), (7, 7), (1, 1)]
    );
}

#[test]
fn a_color_an_effect_adds_or_sets_counts_as_layer_five_left_it() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.give(me, KNIGHT.name, Zone::Battlefield);
    let two = g.give(me, TWO.name, Zone::Battlefield);
    let one = g.give(me, ONE.name, Zone::Battlefield);
    assert_eq!(sizes(&mut g, &[two, one]), [(3, 3), (1, 1)]);
    // The white creature is white and red now, so it is multicolored and has two colors.
    g.give(me, ALSO_RED.name, Zone::Battlefield);
    assert_eq!(sizes(&mut g, &[two, one]), [(4, 4), (3, 3)]);
    // Set to one color by a later effect, neither is multicolored.
    g.give(me, ALL_BLACK.name, Zone::Battlefield);
    assert_eq!(sizes(&mut g, &[two, one]), [(1, 1), (1, 1)]);
}
