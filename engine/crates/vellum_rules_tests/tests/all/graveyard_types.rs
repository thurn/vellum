//! The permission to play a land and cast a spell of each permanent type from a graveyard in each
//! of your turns ([`vellum_card::Ability::PLAY_FROM_GRAVEYARD_EACH_TYPE`]).

use vellum_kernel::chosen::CARD_TYPES;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{Ability, CardDef, Face, Keywords, ManaCost, Purpose, Types};
use crate::facade::casting::castable_from_graveyard;
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, Opt, Profile};

/// "During each of your turns, you may play a land and cast a permanent spell of each permanent
/// type from your graveyard."
static TIDE: CardDef = vellum_card::card(
    "Test Tide",
    &[Face::EMPTY
        .cost(ManaCost::generic(6))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::PLAY_FROM_GRAVEYARD_EACH_TYPE])],
);

/// "Once during each of your turns, you may cast an artifact spell from your graveyard."
static FORGE: CardDef = vellum_card::card(
    "Test Forge",
    &[Face::EMPTY
        .cost(ManaCost::generic(6))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::cast_from_graveyard_each_turn(&Filter::Types(
            Types::ARTIFACT,
        ))])],
);

/// A card of `types` that costs {0}, with flash so that only the turn can stop its cast.
const fn free(name: &'static str, faces: &'static [Face]) -> CardDef {
    vellum_card::card(name, faces)
}

const FLASHY: Face = Face {
    cost: ManaCost::generic(0),
    keywords: Keywords::FLASH,
    power: Some(1),
    toughness: Some(1),
    has_mana_cost: true,
    ..Face::EMPTY
};

static MYR: CardDef = free(
    "Test Myr",
    &[Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        ..FLASHY
    }],
);
static BEAST: CardDef = free(
    "Test Beast",
    &[Face {
        types: Types::CREATURE,
        ..FLASHY
    }],
);
static ARBOR: CardDef = free(
    "Test Arbor",
    &[Face {
        types: Types::LAND.union(Types::CREATURE),
        has_mana_cost: false,
        ..FLASHY
    }],
);
static TRICK: CardDef = free(
    "Test Trick",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()],
        ..FLASHY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &TIDE, &FORGE, &MYR, &BEAST, &ARBOR, &TRICK]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (4, TIDE.name),
    (4, FORGE.name),
    (4, MYR.name),
    (4, BEAST.name),
    (4, ARBOR.name),
    (4, TRICK.name),
];

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.main(g.me);
    g
}

/// The option that names `card_type`.
fn as_type(card_type: Types) -> Opt {
    let n = (CARD_TYPES.iter())
        .position(|&(types, _)| types == card_type)
        .unwrap();
    Opt::Number(u8::try_from(n).unwrap())
}

/// Whether casting the card in `slot`, which is offered, asks which type it is cast as.
fn cast_asks(g: &mut Game, slot: Slot) -> bool {
    assert!(g.offers_cast(slot), "the cast is offered");
    g.pick(cast(slot));
    g.current().prompt.purpose == Purpose::CardType
}

/// A spell with two open types asks which it is cast as, one with one open type doesn't, and one
/// with none isn't offered.
#[test]
fn a_spell_uses_the_one_type_its_caster_chooses() {
    let mut g = game();
    let me = g.me;
    g.give(me, TIDE.name, Zone::Battlefield);
    // One Myr at a time: two of them in one graveyard are one choice.
    let first = g.give(me, MYR.name, Zone::Graveyard);
    let beast = g.give(me, BEAST.name, Zone::Graveyard);
    let trick = g.give(me, TRICK.name, Zone::Graveyard);
    assert!(!g.offers_cast(trick), "an instant is no permanent spell");
    assert!(cast_asks(&mut g, first));
    assert_eq!(g.current().len(), 2, "an artifact or a creature");
    g.pick(as_type(Types::ARTIFACT));
    g.pass_both();
    assert_eq!(g.s.object(first).zone(), Zone::Battlefield);
    let second = g.give(me, MYR.name, Zone::Graveyard);
    assert!(!cast_asks(&mut g, second), "only a creature is left");
    g.pass_both();
    let third = g.give(me, MYR.name, Zone::Graveyard);
    assert!(!g.offers_cast(third));
    assert!(!g.offers_cast(beast));
    assert!(!castable_from_graveyard(&g.s, &g.t, me).contains(beast));

    // Another such permanent is another allowance.
    g.give(me, TIDE.name, Zone::Battlefield);
    assert!(cast_asks(&mut g, third));
}

/// "Once you begin to cast a spell, losing control of [this] won't affect the spell."
#[test]
fn losing_the_permanent_while_casting_changes_nothing() {
    let mut g = game();
    let me = g.me;
    let tide = g.give(me, TIDE.name, Zone::Battlefield);
    let myr = g.give(me, MYR.name, Zone::Graveyard);
    assert!(cast_asks(&mut g, myr));
    g.pick(as_type(Types::CREATURE));
    g.current();
    g.s.move_object(&mut g.x.events, tide, Zone::Graveyard, Place::Top)
        .unwrap();
    g.pass_both();
    assert_eq!(g.s.object(myr).zone(), Zone::Battlefield);
}

/// The permission is for your own turns, whatever the card's timing.
#[test]
fn nothing_is_cast_from_the_graveyard_in_another_players_turn() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, TIDE.name, Zone::Battlefield);
    let beast = g.give(me, BEAST.name, Zone::Graveyard);
    g.current();
    assert!(castable_from_graveyard(&g.s, &g.t, me).contains(beast));
    g.main(them);
    g.current();
    assert!(castable_from_graveyard(&g.s, &g.t, me).is_empty());
}

/// A land card is played and not cast (see CR 305.9), so a creature land uses the allowance for a
/// land alone, and a land from the hand uses none of it.
#[test]
fn a_creature_land_uses_the_allowance_for_a_land() {
    let mut g = game();
    let me = g.me;
    g.give(me, TIDE.name, Zone::Battlefield);
    let arbor = g.give(me, ARBOR.name, Zone::Graveyard);
    let beast = g.give(me, BEAST.name, Zone::Graveyard);
    assert!(!g.offers_cast(arbor));
    assert!(castable_from_graveyard(&g.s, &g.t, me).contains(arbor));
    g.pick(Opt::PlayLand(arbor));
    assert_eq!(g.s.object(arbor).zone(), Zone::Battlefield);
    let land = CARD_TYPES
        .iter()
        .position(|&(types, _)| types == Types::LAND);
    let land = u8::try_from(land.unwrap()).unwrap();
    let tide = (g.s.battlefield().iter().copied())
        .find(|&slot| slot != arbor)
        .unwrap();
    assert!(g.s.graveyard_type_used(tide, land));
    assert!(!cast_asks(&mut g, beast), "the creature is still open");
}

/// A permission for one spell a turn is used before the one for each type, which it leaves for the
/// next spell.
#[test]
fn a_permission_for_one_spell_is_used_first() {
    let mut g = game();
    let me = g.me;
    g.give(me, TIDE.name, Zone::Battlefield);
    g.give(me, FORGE.name, Zone::Battlefield);
    let first = g.give(me, MYR.name, Zone::Graveyard);
    assert!(!cast_asks(&mut g, first));
    g.pass_both();
    let second = g.give(me, MYR.name, Zone::Graveyard);
    assert!(cast_asks(&mut g, second));
}
