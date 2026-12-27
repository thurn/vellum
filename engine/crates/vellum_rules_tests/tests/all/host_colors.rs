//! "Equipped creature gets +1/+0 for each of its colors" ([`Amount::ColorsOf`] of
//! [`Objects::AttachedTo`]), with test-only cards: the colors are those that layer 5 left the
//! creature (see CR 613.1e), and the bonus applies in layer 7c (see CR 613.4c).

use vellum_card::prelude::*;

use super::LAND;
use super::cast::Game;
use crate::facade::continuous::layers::refresh;
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Decklist, Profile};

static SABER: CardDef = card(
    "Test Saber",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::ColorsOf(Objects::AttachedTo),
                &Amount::Fixed(0),
            )],
        })])],
);

const fn body(colors: Colors) -> Face {
    Face {
        types: Types::CREATURE,
        colors,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }
}
static GOLD: CardDef = card("Test Gold", &[body(Colors::WHITE.union(Colors::GREEN))]);
static GRAY: CardDef = card("Test Gray", &[body(Colors::NONE)]);

/// "All creatures are black."
static NIGHT: CardDef = card(
    "Test Night",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::CREATURE)),
            condition: None,
            modifications: &[Modification::SetColors(Colors::BLACK)],
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SABER, &GOLD, &GRAY, &NIGHT]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, SABER.name),
    (2, GOLD.name),
    (2, GRAY.name),
    (1, NIGHT.name),
];

fn size(g: &mut Game, slot: Slot) -> (i64, i64) {
    use vellum_kernel::Number as _;
    refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    (
        g.s.power(&g.t, slot).to_i64(),
        g.s.toughness(&g.t, slot).to_i64(),
    )
}

fn attach(g: &mut Game, saber: Slot, host: Slot) {
    let [saber, host] = [saber, host].map(|slot| g.s.permanent(g.s.object_ref(slot)).unwrap());
    g.s.attach(saber, host);
}

#[test]
fn a_bonus_for_each_color_of_the_host_follows_the_host_and_its_colors() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let gold = g.give(me, GOLD.name, Zone::Battlefield);
    let gray = g.give(g.them, GRAY.name, Zone::Battlefield);
    let saber = g.give(me, SABER.name, Zone::Battlefield);
    let other = g.give(me, SABER.name, Zone::Battlefield);
    assert_eq!(size(&mut g, gold), (1, 1), "attached to nothing");
    attach(&mut g, saber, gold);
    assert_eq!(size(&mut g, gold), (3, 1));
    attach(&mut g, other, gold);
    assert_eq!(size(&mut g, gold), (5, 1), "each counts for itself");
    // Moved onto a colorless creature, one gives nothing.
    attach(&mut g, saber, gray);
    assert_eq!(size(&mut g, gray), (1, 1));
    assert_eq!(size(&mut g, gold), (3, 1));
    // An effect that sets the colors counts, for a creature that had none and one that had two.
    g.give(me, NIGHT.name, Zone::Battlefield);
    assert_eq!(size(&mut g, gray), (2, 1));
    assert_eq!(size(&mut g, gold), (2, 1));
}
