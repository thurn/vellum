//! Names that resolved effects set (CR 612.8): "Some cards create a continuous effect that sets
//! the name of an object. This changes the text that represents the object’s name. That object
//! loses any names it had and has only the specified name." Beside one that a static ability sets,
//! the one with the later timestamp holds (CR 613.7).
//!
//! And where a spell goes that "would be put into a graveyard" beside two effects that say
//! otherwise (CR 616.1).
//!
//! Implements: none. Exercises effects that set names and replace where a spell goes.

use vellum_card::effect::build::{gain_life, may_cast_on, modify};
use vellum_card::{
    Ability, CardDef, CastTerms, Cost, Duration, Face, Filter, LayerSpec, Modification,
    ObjectAbility, Objects, Players, Replaced, Replacement, Rewrite, Types,
};

use super::LAND;
use super::cast::Game;
use crate::facade::decision::Choice;
use crate::facade::ids::Slot;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{CardTable, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY
};

/// "{0}: This artifact is named First. {0}: This artifact is named Second."
static RENAMER: CardDef = vellum_card::card(
    "Test Renamer",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::NONE).effect(&modify(
                Objects::This,
                &[Modification::SetName("First")],
                Duration::Indefinite,
            )),
            Ability::activated(Cost::NONE).effect(&modify(
                Objects::This,
                &[Modification::SetName("Second")],
                Duration::EndOfTurn,
            )),
        ],
        ..FREE
    }],
);

/// "You may cast a sorcery card from your graveyard. If that spell would be put into a graveyard,
/// put it on the bottom of its owner's library instead."
static RIDE: CardDef = vellum_card::card(
    "Test Ride",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::NONE).effect(&may_cast_on(
            Players::You,
            Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: &Players::You,
                filter: Filter::Types(Types::SORCERY),
            },
            &CastTerms::PLAIN.bottomed_instead(),
        ))],
        ..FREE
    }],
);

/// "If a card would be put into a graveyard from anywhere, exile it instead."
static PEACE: CardDef = vellum_card::card(
    "Test Peace",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::replacing(&Replacement {
            replaces: Replaced::PutInto(&Filter::Any, Zone::Graveyard),
            rewrite: Rewrite::ToZone(Zone::Exile),
        })],
        ..FREE
    }],
);

static GAIN: CardDef = vellum_card::card(
    "Test Gain",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&gain_life(Players::You, 1))],
        ..FREE
    }],
);

/// "This artifact is named Fixed."
static FIXED: CardDef = vellum_card::card(
    "Test Fixed Name",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[Modification::SetName("Fixed")],
            }),
            Ability::activated(Cost::NONE).effect(&modify(
                Objects::This,
                &[Modification::SetName("Later")],
                Duration::EndOfTurn,
            )),
        ],
        ..FREE
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &RENAMER, &RIDE, &PEACE, &GAIN, &FIXED]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (4, RENAMER.name),
    (4, RIDE.name),
    (4, PEACE.name),
    (4, GAIN.name),
    (4, FIXED.name),
];

fn activate(g: &mut Game, slot: Slot, index: u8) {
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::own(index),
    });
    g.pass_both();
}

#[test]
fn the_latest_name_holds_until_its_effect_ends() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let renamer = g.give(g.me, RENAMER.name, Zone::Battlefield);
    let other = g.give(g.me, RENAMER.name, Zone::Battlefield);
    let fixed = g.give(g.me, FIXED.name, Zone::Battlefield);
    let name = |g: &Game, slot| g.s.permanent_name(&g.t, slot);
    assert_eq!(name(&g, renamer), RENAMER.name);
    activate(&mut g, renamer, 0);
    assert_eq!(name(&g, renamer), "First");
    assert_eq!(name(&g, other), RENAMER.name);
    activate(&mut g, renamer, 1);
    assert_eq!(name(&g, renamer), "Second");
    activate(&mut g, renamer, 0);
    assert_eq!(name(&g, renamer), "First");
    assert_eq!(name(&g, fixed), "Fixed");
    activate(&mut g, fixed, 1);
    assert_eq!(name(&g, fixed), "Later");
}

/// Casts a sorcery with the ride's terms, with `peace` on the battlefield or not, answering a
/// choice between the two replacements with its `answer`th candidate, and says where it went.
fn rides(peace: bool, answer: u16) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let ride = g.give(g.me, RIDE.name, Zone::Battlefield);
    if peace {
        g.give(g.me, PEACE.name, Zone::Battlefield);
    }
    let gain = g.give(g.me, GAIN.name, Zone::Graveyard);
    activate(&mut g, ride, 0);
    let d = g.current();
    let cast = (0..d.len())
        .map(|i| Choice(i as u16))
        .find(|&c| matches!(d.candidates.option(c), Some(Opt::Cast { .. })))
        .expect("the offered cast");
    g.choose(cast);
    g.pass_both();
    if peace {
        assert!(g.is_paused(), "its controller chooses a replacement");
        g.choose(Choice(answer));
    }
    (g, gain)
}

#[test]
fn a_spell_cast_so_goes_to_the_bottom_of_its_owners_library() {
    let (g, gain) = rides(false, 0);
    assert_eq!(g.s.object(gain).zone(), Zone::Library);
    assert_eq!(g.s.library(g.me).first(), Some(&gain));
}

#[test]
fn its_controller_chooses_between_the_library_and_exile() {
    let went = |answer| {
        let (g, gain) = rides(true, answer);
        assert!(!g.s.zone(ZoneKey::Of(g.me, Zone::Graveyard)).contains(gain));
        g.s.object(gain).zone()
    };
    let both = [went(0), went(1)];
    assert!(both.contains(&Zone::Library) && both.contains(&Zone::Exile));
}
