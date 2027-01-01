//! The permission to play a land and cast a spell of each permanent type from a graveyard in each
//! of your turns ([`vellum_card::Ability::PLAY_FROM_GRAVEYARD_EACH_TYPE`]).

use vellum_card::effect::build::{gain_life, you};
use vellum_card::prelude::When;
use vellum_card::{GraveyardPlay, Modification};
use vellum_kernel::chosen::CARD_TYPES;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{
    Ability, CardDef, Face, Governed, Keywords, ManaCost, Players, Purpose, RuleChange, Trigger,
    Types,
};
use crate::facade::casting::castable_from_graveyard;
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, Decklist, Opt, Profile};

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

/// "You may play lands from your graveyard."
static CRUCIBLE: CardDef = vellum_card::card(
    "Test Crucible",
    &[Face::EMPTY
        .cost(ManaCost::generic(6))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Graveyard),
            when: When::AsUsual,
        })])],
);

/// "Once during each of your turns, you may play a land from your graveyard or cast an artifact spell
/// from your graveyard. If you do, it gains 'When this permanent dies, you gain 2 life.'"
static ANGEL: CardDef = vellum_card::card(
    "Test Angel",
    &[Face::EMPTY
        .cost(ManaCost::generic(6))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::play_from_graveyard_each_turn(&GraveyardPlay {
            spells: Filter::Types(Types::ARTIFACT),
            changed: &[Modification::grant(0)],
        })])
        .grants(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 2))])],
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

static CARDS: CardTable = CardTable::new(&[
    &LAND, &TIDE, &FORGE, &CRUCIBLE, &ANGEL, &MYR, &BEAST, &ARBOR, &TRICK,
]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (4, TIDE.name),
    (4, FORGE.name),
    (4, CRUCIBLE.name),
    (4, ANGEL.name),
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

/// The permanents whose permissions the card about to be played may use, after `option` is taken, and
/// whether the card may be played without any of them. Empty where nothing is asked.
fn permissions(g: &mut Game, option: Opt) -> (Vec<Slot>, bool) {
    g.pick(option);
    let d = g.current();
    if d.prompt.purpose != Purpose::PlayPermission {
        return (Vec::new(), false);
    }
    let options = (0..d.len() as u16).filter_map(|c| d.candidates.option(Choice(c)));
    let options: Vec<Opt> = options.collect();
    let slots = options.iter().filter_map(|option| match option {
        Opt::Object(slot) => Some(*slot),
        _ => None,
    });
    (slots.collect(), options.contains(&Opt::Done))
}

/// A permission for one artifact spell and one for a spell of each type differ in what else they let
/// their controller cast, so the caster is asked which the spell uses, and then which type it is cast
/// as if it uses the second.
#[test]
fn the_caster_chooses_between_permissions_that_differ() {
    for with_tide in [false, true] {
        let mut g = game();
        let me = g.me;
        let tide = g.give(me, TIDE.name, Zone::Battlefield);
        let forge = g.give(me, FORGE.name, Zone::Battlefield);
        let first = g.give(me, MYR.name, Zone::Graveyard);
        assert!(g.offers_cast(first));
        let (slots, other) = permissions(&mut g, cast(first));
        assert_eq!((slots.len(), other), (2, false));
        assert!(slots.contains(&tide) && slots.contains(&forge));
        g.pick(Opt::Object(if with_tide { tide } else { forge }));
        assert_eq!(g.current().prompt.purpose == Purpose::CardType, with_tide);
        if with_tide {
            g.pick(as_type(Types::CREATURE));
        }
        g.pass_both();
        assert_eq!(g.s.object(first).zone(), Zone::Battlefield);
        assert_eq!(g.s.cast_from_graveyard_this_turn(forge), !with_tide);
        // A creature that is no artifact can use the second alone.
        let beast = g.give(me, BEAST.name, Zone::Graveyard);
        assert_eq!(g.offers_cast(beast), !with_tide);
    }
}

/// Two permissions of the same ability leave nothing to choose.
#[test]
fn alike_permissions_ask_nothing() {
    let mut g = game();
    let me = g.me;
    g.give(me, FORGE.name, Zone::Battlefield);
    g.give(me, FORGE.name, Zone::Battlefield);
    let myr = g.give(me, MYR.name, Zone::Graveyard);
    assert_eq!(permissions(&mut g, cast(myr)), (Vec::new(), false));
    g.pass_both();
    assert_eq!(g.s.object(myr).zone(), Zone::Battlefield);

    let mut g = game();
    let me = g.me;
    g.give(me, TIDE.name, Zone::Battlefield);
    g.give(me, TIDE.name, Zone::Battlefield);
    let arbor = g.give(me, ARBOR.name, Zone::Graveyard);
    assert_eq!(
        permissions(&mut g, Opt::PlayLand(arbor)),
        (Vec::new(), false)
    );
    assert_eq!(g.s.object(arbor).zone(), Zone::Battlefield);
}

/// "You may play lands from your graveyard" has no end of uses and says nothing of the land, so it is
/// asked about only beside a permission that says something of it, and then declining that one uses it.
#[test]
fn a_standing_permission_is_offered_beside_one_that_says_something() {
    for with_angel in [false, true] {
        let mut g = game();
        let me = g.me;
        g.give(me, CRUCIBLE.name, Zone::Battlefield);
        g.give(me, TIDE.name, Zone::Battlefield);
        let angel = g.give(me, ANGEL.name, Zone::Battlefield);
        let arbor = g.give(me, ARBOR.name, Zone::Graveyard);
        g.current();
        assert_eq!(
            permissions(&mut g, Opt::PlayLand(arbor)),
            (vec![angel], true)
        );
        g.pick(if with_angel {
            Opt::Object(angel)
        } else {
            Opt::Done
        });
        assert_eq!(g.s.object(arbor).zone(), Zone::Battlefield);
        assert_eq!(g.s.cast_from_graveyard_this_turn(angel), with_angel);
        let gained = g.s.abilities(&g.t, arbor).count();
        assert_eq!(gained, usize::from(with_angel));
    }
    let mut g = game();
    let me = g.me;
    g.give(me, CRUCIBLE.name, Zone::Battlefield);
    g.give(me, TIDE.name, Zone::Battlefield);
    let arbor = g.give(me, ARBOR.name, Zone::Graveyard);
    assert_eq!(
        permissions(&mut g, Opt::PlayLand(arbor)),
        (Vec::new(), false)
    );
}
