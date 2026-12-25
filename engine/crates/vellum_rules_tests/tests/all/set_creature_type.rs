//! "Creatures you control are the chosen type. The same is true for creature spells you control
//! and creature cards you own that aren't on the battlefield.", as Conspiracy says:
//! `Modification::Chosen` that replaces the creature types ([CR 205.1a]): "when an effect sets
//! one or more of an object's subtypes, the new subtype(s) replaces any existing subtypes from
//! the appropriate set".
//!
//! [CR 205.1a]: https://yawgatog.com/resources/magic-rules/#R2051a

use vellum_card::effect::build::{creature, yours};
use vellum_card::{
    Ability, CardDef, ChosenKind, Face, Filter, LayerSpec, ManaCost, Modification, Objects,
    Replacement, Subtype, SubtypeWord, Subtypes, Types, Words,
};
use vellum_kernel::filter::Evaluate;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Profile};
use vellum_kernel::chosen::ChosenValue;

static CONSPIRACY: CardDef = vellum_card::card(
    "Test Conspiracy",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
            Ability::static_ability(&LayerSpec {
                affected: Objects::Everywhere(Filter::All(&[creature(), yours()])),
                condition: None,
                modifications: &[Modification::Chosen {
                    kind: ChosenKind::CreatureType,
                    set: true,
                }],
            }),
        ])],
);

static ELF: CardDef = vellum_card::card(
    "Test Set Elf",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[Subtype::Elf]))
        .power_toughness(1, 1)],
);

static GOBLIN: CardDef = vellum_card::card(
    "Test Set Goblin",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[Subtype::Goblin]))
        .power_toughness(1, 1)],
);

/// An Equipment that is an Elf creature, as one with reconfigure is.
static LIVING_GEAR: CardDef = vellum_card::card(
    "Test Set Gear",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT.union(Types::CREATURE))
        .subtypes(Subtypes::of(&[Subtype::Equipment, Subtype::Elf]))
        .power_toughness(1, 1)],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &CONSPIRACY, &ELF, &GOBLIN, &LIVING_GEAR]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, CONSPIRACY.name),
    (6, ELF.name),
    (1, GOBLIN.name),
    (1, LIVING_GEAR.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Gives `g.me` a Conspiracy that chose `subtype`.
fn conspiracy(g: &mut Game, subtype: Subtype) {
    let slot = g.give(g.me, CONSPIRACY.name, Zone::Battlefield);
    let (number, _) = (g.t.subtypes().creature_types())
        .find(|&(_, each)| each == subtype)
        .unwrap();
    g.s.choose_anew(slot, ChosenValue::CreatureType(Some(number)))
        .unwrap();
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::default()).unwrap();
}

fn is(g: &Game, slot: Slot, subtype: Subtype) -> bool {
    Filter::SubtypeWord(SubtypeWord::new(subtype)).matches(&g.s, &g.t, slot, g.me, &Words::NONE)
}

/// Your Elf is a Goblin and no Elf wherever it is, and an opponent's stays an Elf.
#[test]
fn creatures_and_creature_cards_you_own_are_only_the_chosen_type_in_every_zone() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = [
        Zone::Battlefield,
        Zone::Hand,
        Zone::Library,
        Zone::Graveyard,
        Zone::Exile,
    ]
    .map(|zone| g.give(me, ELF.name, zone));
    let theirs = [Zone::Battlefield, Zone::Graveyard].map(|zone| g.give(them, ELF.name, zone));
    conspiracy(&mut g, Subtype::Goblin);
    for slot in mine {
        let zone = g.s.object(slot).zone();
        assert!(is(&g, slot, Subtype::Goblin), "in {zone:?}");
        assert!(!is(&g, slot, Subtype::Elf), "in {zone:?}");
    }
    for slot in theirs {
        assert!(is(&g, slot, Subtype::Elf));
        assert!(!is(&g, slot, Subtype::Goblin));
    }
}

#[test]
fn a_creature_spell_you_control_is_only_the_chosen_type() {
    let mut g = game();
    let elf = g.give(g.me, ELF.name, Zone::Hand);
    conspiracy(&mut g, Subtype::Goblin);
    g.pick(cast(elf));
    assert_eq!(g.s.object(elf).zone(), Zone::Stack);
    assert!(is(&g, elf, Subtype::Goblin));
    assert!(!is(&g, elf, Subtype::Elf));
}

/// Only the creature types are replaced (CR 205.1a), so an Equipment stays one, and an artifact
/// type or a land without the creature type gains nothing.
#[test]
fn the_other_subtypes_stay() {
    let mut g = game();
    let gear = g.give(g.me, LIVING_GEAR.name, Zone::Battlefield);
    let land = g.give(g.me, LAND.name, Zone::Battlefield);
    conspiracy(&mut g, Subtype::Goblin);
    assert!(is(&g, gear, Subtype::Equipment));
    assert!(is(&g, gear, Subtype::Goblin));
    assert!(!is(&g, gear, Subtype::Elf));
    assert!(!is(&g, land, Subtype::Goblin));
}

/// CR 613.7: "An effect with an earlier timestamp is applied before an effect with a later
/// timestamp." Of two that set the type, the later one is what is left, in every zone.
#[test]
fn the_later_of_two_with_different_types_wins() {
    let mut g = game();
    let creature = g.give(g.me, ELF.name, Zone::Battlefield);
    let card = g.give(g.me, ELF.name, Zone::Hand);
    conspiracy(&mut g, Subtype::Elf);
    conspiracy(&mut g, Subtype::Goblin);
    for slot in [creature, card] {
        assert!(is(&g, slot, Subtype::Goblin));
        assert!(!is(&g, slot, Subtype::Elf));
    }
}
