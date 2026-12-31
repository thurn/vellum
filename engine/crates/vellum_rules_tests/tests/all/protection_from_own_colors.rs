//! Protection from each creature's own colors ([`Protection::ColorsOf`] of [`Objects::Those`]), and the
//! loss of protection from one color alone ([`Modification::lose_protection_from`], CR 702.16g).

use vellum_card::effect::build::{modify, permanents, target};
use vellum_card::prelude::card;
use vellum_card::{Duration, Protection, SparedAuras};

use super::LAND;
use super::cast::Game;
use super::effects::resolve;
use crate::facade::card::{
    Ability, CardDef, Colors, Face, LayerSpec, Modification, Objects, TargetSpec, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::replacement::protected;
use crate::facade::state::{Target, Zone};
use crate::facade::{CardTable, Decklist, Profile, Scratch};
use vellum_card::SpecIx;

const CREATURES: Objects = permanents(Filter::Types(Types::CREATURE));
static CREATURE: TargetSpec = TargetSpec::permanent(Filter::Types(Types::CREATURE));

/// "Target creature loses protection from black until end of turn."
static LOSS: Ability = Ability::spell().target(&CREATURE).effect(&modify(
    target(),
    &[Modification::lose_protection_from(Colors::BLACK)],
    Duration::EndOfTurn,
));
/// "Target creature gains protection from black until end of turn."
static GRANT: Ability = Ability::spell().target(&CREATURE).effect(&modify(
    target(),
    &[Modification::AddProtection(Protection::Colors(
        Colors::BLACK,
    ))],
    Duration::EndOfTurn,
));
/// "Target creature becomes white and black until end of turn."
static PAINT: Ability = Ability::spell().target(&CREATURE).effect(&modify(
    target(),
    &[Modification::SetColors(Colors::WHITE.union(Colors::BLACK))],
    Duration::EndOfTurn,
));

const fn protecting(from: Protection) -> Face {
    Face {
        has_mana_cost: true,
        ..Face::EMPTY
    }
    .types(Types::ENCHANTMENT)
    .abilities(match from {
        Protection::Sparing(..) => &[SPARING],
        _ => &[FELLOWSHIP],
    })
}

/// "Each creature has protection from each of its colors."
const FELLOWSHIP: Ability = Ability::static_ability(&LayerSpec {
    affected: CREATURES,
    condition: None,
    modifications: &[Modification::AddProtection(Protection::ColorsOf(
        &Objects::Those,
    ))],
});
/// "Creatures have protection from each color. This effect doesn't remove Auras."
const SPARING: Ability = Ability::static_ability(&LayerSpec {
    affected: CREATURES,
    condition: None,
    modifications: &[Modification::AddProtection(ALL_COLORS)],
});
const ALL_COLORS: Protection =
    Protection::Sparing(&Protection::Colors(Colors::ALL), SparedAuras::All);

static OF_OWN: CardDef = card(
    "Test Fellowship",
    &[protecting(Protection::ColorsOf(&Objects::Those))],
);
static OF_ALL: CardDef = card("Test Shroud", &[protecting(ALL_COLORS)]);
static SPELLS: CardDef = card(
    "Test Spells",
    &[Face {
        has_mana_cost: true,
        ..Face::EMPTY
    }
    .types(Types::SORCERY)
    .abilities(&[LOSS])
    // A face has one spell ability; the others are listed only for `resolves`.
    .grants(&[GRANT, PAINT])],
);

const fn creature(colors: Colors) -> Face {
    Face {
        colors,
        has_mana_cost: true,
        ..Face::EMPTY
    }
    .types(Types::CREATURE)
    .power_toughness(2, 2)
}
static BLACK: CardDef = card("Test Black", &[creature(Colors::BLACK)]);
static GOLD: CardDef = card("Test Gold", &[creature(Colors::BLACK.union(Colors::GREEN))]);
static GREEN: CardDef = card("Test Green", &[creature(Colors::GREEN)]);
static WHITE: CardDef = card("Test White", &[creature(Colors::WHITE)]);
static GRAY: CardDef = card("Test Gray", &[creature(Colors::NONE)]);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &OF_OWN, &OF_ALL, &SPELLS, &BLACK, &GOLD, &GREEN, &WHITE, &GRAY,
]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (3, "Test Fellowship"),
    (3, "Test Shroud"),
    (3, "Test Spells"),
    (3, "Test Black"),
    (3, "Test Gold"),
    (3, "Test Green"),
    (3, "Test White"),
    (3, "Test Gray"),
];

fn enters(g: &mut Game, name: &str) -> Slot {
    let slot = g.give(g.me, name, Zone::Battlefield);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    slot
}

/// `ability` of the sorcery resolves for `at`.
fn resolves(g: &mut Game, ability: &'static Ability, at: Slot) {
    let spells = g.s.library(g.me).iter().copied();
    let source = { spells }
        .find(|&slot| g.s.definition_name(&g.t, slot) == "Test Spells")
        .unwrap();
    let source = g.s.object_ref(source);
    let targets = [Target::object(SpecIx::new(0), g.s.object_ref(at))];
    resolve(
        &g.t,
        &mut g.s,
        &mut Scratch::new(),
        source,
        ability,
        &targets,
        &[],
    );
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
}

/// Which of a black, a green, a white and a colorless creature the creature in `slot` has protection
/// from.
fn from(g: &Game, slot: Slot, sources: [Slot; 4]) -> [bool; 4] {
    sources.map(|source| protected(&g.s, &g.t, slot, source))
}

#[test]
fn each_creature_has_protection_from_the_colors_it_has_now() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let sources =
        ["Test Black", "Test Green", "Test White", "Test Gray"].map(|n| enters(&mut g, n));
    let gold = enters(&mut g, "Test Gold");
    assert_eq!(from(&g, gold, sources), [false; 4]);
    enters(&mut g, "Test Fellowship");
    assert_eq!(from(&g, gold, sources), [true, true, false, false]);
    assert_eq!(from(&g, sources[0], sources), [true, false, false, false]);
    // A colorless creature has none.
    assert_eq!(from(&g, sources[3], sources), [false; 4]);
    // Its colors are read as they are.
    resolves(&mut g, &PAINT, gold);
    assert_eq!(from(&g, gold, sources), [true, false, true, false]);
}

/// Protection from the colors of the creature loses black and keeps green. What is given later says
/// black again, and losing it again takes that too.
#[test]
fn losing_protection_from_a_color_keeps_the_others() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let sources =
        ["Test Black", "Test Green", "Test White", "Test Gray"].map(|n| enters(&mut g, n));
    let gold = enters(&mut g, "Test Gold");
    enters(&mut g, "Test Fellowship");
    resolves(&mut g, &LOSS, gold);
    assert_eq!(from(&g, gold, sources), [false, true, false, false]);
    // No other creature lost any.
    assert_eq!(from(&g, sources[0], sources), [true, false, false, false]);
    resolves(&mut g, &GRANT, gold);
    assert_eq!(from(&g, gold, sources), [true, true, false, false]);
    resolves(&mut g, &LOSS, gold);
    assert_eq!(from(&g, gold, sources), [false, true, false, false]);
    // A second such enchantment has a later timestamp (see CR 613.7).
    enters(&mut g, "Test Fellowship");
    assert_eq!(from(&g, gold, sources), [true, true, false, false]);
    g.s.expire(crate::facade::state::Duration::EndOfTurn);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    assert_eq!(from(&g, gold, sources), [true, true, false, false]);
}

/// "Protection from each color" that spares Auras is protection from the other four colors then.
#[test]
fn protection_from_each_color_loses_one() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let sources =
        ["Test Black", "Test Green", "Test White", "Test Gray"].map(|n| enters(&mut g, n));
    let gray = enters(&mut g, "Test Gray");
    enters(&mut g, "Test Shroud");
    assert_eq!(from(&g, gray, sources), [true, true, true, false]);
    resolves(&mut g, &LOSS, gray);
    assert_eq!(from(&g, gray, sources), [false, true, true, false]);
}
