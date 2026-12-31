//! "Whenever you cast a spell that shares a creature type with this creature" (Folk Hero's shape):
//! the spell is compared with the permanent that has the ability, both where the ability is printed
//! on it and where another permanent grants it. The filter's reader passes that permanent, and
//! without it no spell would ever match.

use vellum_card::effect::build::{draw, you};
use vellum_card::prelude::{
    Ability, CardDef, Face, Filter, LayerSpec, Modification, Objects, Players, Subtype, Subtypes,
    Trigger, Types, Zone as CardZone, card,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Profile};

/// "Whenever you cast a spell that shares a creature type with this creature, draw a card. This
/// ability triggers only once each turn."
static KIN_DRAW: [Ability; 1] = [Ability::triggered(&Trigger::casts(
    Players::You,
    Filter::SharesCreatureTypeWithThis,
))
.effect(&draw(you(), 1))
.triggers_once_each_turn()];

/// A 1/1 creature for {0} with these subtypes.
const fn creature(subtypes: &'static [Subtype]) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }
    .subtypes(Subtypes::of(subtypes))
}

static GOBLIN: CardDef = card("Kin Goblin", &[creature(&[Subtype::Goblin])]);
static ELF: CardDef = card("Kin Elf", &[creature(&[Subtype::Elf])]);
/// A Goblin that prints the ability.
static PRINTED: CardDef = card(
    "Kin Printed",
    &[creature(&[Subtype::Goblin]).abilities(&KIN_DRAW)],
);
/// "Creatures have" the ability. The enchantment has no creature type itself, so a reader that
/// compared the spell with it would match nothing.
static GRANTER: CardDef = card(
    "Kin Granter",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: CardZone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
            },
            condition: None,
            modifications: &[Modification::grant(0)],
        })])
        .grants(&KIN_DRAW)],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &GOBLIN, &ELF, &PRINTED, &GRANTER]);

const DECK: &Decklist = &[
    (30, "Test Land"),
    (8, "Kin Goblin"),
    (8, "Kin Elf"),
    (2, "Kin Printed"),
    (2, "Kin Granter"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Casts a new `name` from the active player's hand, and returns how many abilities triggered.
/// The stack is empty again afterwards.
fn triggers_on(g: &mut Game, player: Seat, name: &str) -> usize {
    let spell: Slot = g.give(player, name, Zone::Hand);
    g.pick(cast(spell));
    let triggered = g.s.stack().len() - 1;
    let cards = g.s.library(player).len();
    for _ in 0..=triggered {
        g.pass_both();
    }
    assert!(g.s.stack().is_empty());
    assert_eq!(g.s.library(player).len(), cards - triggered, "cards drawn");
    triggered
}

#[test]
fn a_printed_ability_compares_the_spell_with_its_own_creature() {
    let mut g = game();
    let me = g.me;
    g.give(me, PRINTED.name, Zone::Battlefield);
    assert_eq!(triggers_on(&mut g, me, ELF.name), 0, "an Elf spell");
    assert_eq!(triggers_on(&mut g, me, GOBLIN.name), 1, "a Goblin spell");
    assert_eq!(triggers_on(&mut g, me, GOBLIN.name), 0, "once each turn");
}

#[test]
fn a_granted_ability_compares_the_spell_with_the_creature_that_has_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    // The other player's enchantment gives it, and each creature's controller is its "you".
    g.give(them, GRANTER.name, Zone::Battlefield);
    g.give(them, ELF.name, Zone::Battlefield);
    g.give(me, GOBLIN.name, Zone::Battlefield);
    assert_eq!(triggers_on(&mut g, me, ELF.name), 0, "an Elf spell");
    // The Goblin has it, and so has the Elf that just resolved, which shares no type.
    assert_eq!(triggers_on(&mut g, me, GOBLIN.name), 1, "a Goblin spell");
}

#[test]
fn a_granted_ability_goes_with_what_grants_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let granter = g.give(them, GRANTER.name, Zone::Battlefield);
    g.give(me, GOBLIN.name, Zone::Battlefield);
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        granter,
        Zone::Graveyard,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
    assert_eq!(triggers_on(&mut g, me, GOBLIN.name), 0);
}
