//! A player sacrificing a number of permanents of their choice (`Effect::SacrificeChosen`),
//! through a test device shaped like annihilator's "defending player sacrifices six
//! permanents" and Barter in Blood's "Each player sacrifices two creatures of their choice".

use vellum_card::definition::Shape;
use vellum_card::effect::build::{for_each_player, may, permanents, sacrifice_chosen, sequence};
use vellum_card::{
    Ability, Amount, CardDef, Cost, Effect, Face, Filter, Found, ObjectAbility, Players, Purpose,
    Supertypes, Types,
};

use super::LAND;
use super::cast::Game;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Event;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, Scratch};

/// "{0}: Each opponent sacrifices six permanents of their choice." and "{0}: Each player
/// sacrifices two creatures of their choice."
static EDICT: CardDef = CardDef {
    name: "Test Edict",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::NONE).effect(&sacrifice_chosen(
                Players::EachOpponent,
                Filter::Any,
                6,
            )),
            Ability::activated(Cost::NONE).effect(&sacrifice_chosen(
                Players::EachPlayer,
                Filter::Types(Types::CREATURE),
                2,
            )),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static NOT_BASIC: Filter = Filter::Not(&Filter::Supertypes(Supertypes::BASIC));
static GOES: Filter = Filter::AnyOf(&[
    Filter::Types(Types::ARTIFACT),
    Filter::All(&[Filter::Types(Types::LAND), NOT_BASIC]),
]);
static LAND_THEY_CONTROLLED: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::ThatPlayer),
]);

/// "{0}: Each player sacrifices all artifacts and nonbasic lands they control. For each land
/// sacrificed this way, its controller may search their library for a basic land card and put it
/// onto the battlefield tapped. Then each player who searched their library this way shuffles."
static WAVE: CardDef = CardDef {
    name: "Test Wave",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::activated(Cost::NONE).effect(&sequence(&[
            Effect::Sacrifice(permanents(GOES)),
            for_each_player(
                Players::EachPlayer,
                &may(
                    Players::ThatPlayer,
                    &Effect::Search {
                        player: Players::ThatPlayer,
                        filter: Filter::All(&[
                            Filter::Types(Types::LAND),
                            Filter::Supertypes(Supertypes::BASIC),
                        ]),
                        count: Amount::SacrificedMatching(&LAND_THEY_CONTROLLED),
                        found: Found::OntoBattlefieldTapped,
                    },
                ),
            ),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};
/// An artifact land.
static SEAT: CardDef = CardDef {
    name: "Test Seat",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT.union(Types::LAND),
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A vanilla 2/2's face, which each test creature has under its own name.
const BODY: &[Face] = &[Face {
    types: Types::CREATURE,
    power: Some(2),
    toughness: Some(2),
    has_mana_cost: true,
    ..Face::EMPTY
}];

const fn creature(name: &'static str) -> CardDef {
    CardDef {
        name,
        shape: Shape::Single,
        faces: BODY,
        tokens: &[],
    }
}

static BEAR: CardDef = creature("Test Bear");
static WOLF: CardDef = creature("Test Wolf");
static ELK: CardDef = creature("Test Elk");
static OWL: CardDef = creature("Test Owl");

static CARDS: CardTable = CardTable::new(&[&LAND, &EDICT, &WAVE, &SEAT, &BEAR, &WOLF, &ELK, &OWL]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (1, "Test Edict"),
    (1, "Test Wave"),
    (3, "Test Seat"),
    (2, "Test Bear"),
    (2, "Test Wolf"),
    (2, "Test Elk"),
    (2, "Test Owl"),
];

/// A game of [`DECK`] mirrors with the device on the starting player's battlefield and
/// `theirs` on the other player's.
fn game(theirs: &[&str]) -> (Game, Slot) {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let device = game.give(game.me, EDICT.name, Zone::Battlefield);
    for &name in theirs {
        game.give(game.them, name, Zone::Battlefield);
    }
    (game, device)
}

fn activate(game: &mut Game, device: Slot, index: u8) {
    game.pick(Opt::Activate {
        slot: device,
        ability: ObjectAbility::own(index),
    });
    game.pass_both();
}

/// The names of the permanents `player` controls, sorted.
fn controlled(game: &Game, player: Seat) -> Vec<&'static str> {
    let s = &game.s;
    let mut names: Vec<&'static str> = super::fixture_slots(s.in_zone(Zone::Battlefield))
        .filter(|&slot| s.controller(slot) == player)
        .map(|slot| s.definition_name(&game.t, slot))
        .collect();
    names.sort_unstable();
    names
}

/// The open decision, which must be `player`'s pick of a permanent to sacrifice with `most`
/// still to pick, answered with one named `name`.
fn sacrifice(game: &mut Game, player: Seat, most: u16, name: &str) {
    let d = game.current();
    assert_eq!(
        (d.kind, d.prompt.purpose, d.prompt.most, d.player),
        (DecisionKind::ChooseObject, Purpose::Sacrifice, most, player),
        "{d:?}"
    );
    let slot = d
        .object_candidates()
        .find(|&slot| game.s.definition_name(&game.t, slot) == name)
        .unwrap_or_else(|| panic!("{name} not offered in {d:?}"));
    game.pick_object(slot);
}

const EIGHT: &[&str] = &[
    "Test Land",
    "Test Land",
    "Test Land",
    "Test Land",
    "Test Bear",
    "Test Wolf",
    "Test Elk",
    "Test Owl",
];

/// Of eight permanents, the player chooses six in one prompt whose count falls with each
/// pick, and all six go to the graveyard together once the last is chosen.
#[test]
fn a_player_with_eight_permanents_sacrifices_six_of_their_choice_together() {
    let (mut game, device) = game(EIGHT);
    let them = game.them;
    game.x = Scratch::recording();
    activate(&mut game, device, 0);
    let picks = [
        "Test Bear",
        "Test Land",
        "Test Wolf",
        "Test Land",
        "Test Elk",
        "Test Land",
    ];
    for (i, name) in picks.into_iter().enumerate() {
        // Nothing is sacrificed while the choice is still being made.
        assert_eq!(controlled(&game, them).len(), 8, "before pick {i}");
        sacrifice(&mut game, them, 6 - i as u16, name);
    }

    assert_eq!(game.current().kind, DecisionKind::Priority);
    assert_eq!(controlled(&game, them), ["Test Land", "Test Owl"]);
    assert_eq!(game.s.zone(ZoneKey::Of(them, Zone::Graveyard)).count(), 6);
    // The six moves come one after another, with no other move between them.
    let moves: Vec<Zone> = game
        .x
        .events
        .drain()
        .filter_map(|event| match event {
            Event::ZoneChange { to, .. } => Some(to),
            _ => None,
        })
        .collect();
    let first = moves.iter().position(|&to| to == Zone::Graveyard).unwrap();
    assert_eq!(moves[first..], [Zone::Graveyard; 6]);
}

/// A player who controls no more permanents than the number is not asked: they sacrifice
/// all of them.
#[test]
fn a_player_with_four_permanents_sacrifices_all_four_unasked() {
    let (mut game, device) = game(&["Test Land", "Test Land", "Test Bear", "Test Wolf"]);
    let them = game.them;
    activate(&mut game, device, 0);

    assert_eq!(game.current().kind, DecisionKind::Priority);
    assert!(controlled(&game, them).is_empty());
    assert_eq!(game.s.zone(ZoneKey::Of(them, Zone::Graveyard)).count(), 4);
}

/// Four untapped lands of one card are interchangeable (architecture §7.2): the pick offers
/// them as one candidate beside the four creatures, and still does after one was picked.
#[test]
fn identical_permanents_are_one_candidate() {
    let (mut game, device) = game(EIGHT);
    let them = game.them;
    activate(&mut game, device, 0);
    let offered = |game: &mut Game| game.current().object_candidates().count();
    assert_eq!(offered(&mut game), 5);
    sacrifice(&mut game, them, 6, "Test Land");
    assert_eq!(offered(&mut game), 5);
    sacrifice(&mut game, them, 5, "Test Bear");
    assert_eq!(offered(&mut game), 4);
}

/// "Each player sacrifices two creatures of their choice": the active player chooses first,
/// then the other player, and the creatures go together. Lands are not offered.
#[test]
fn each_player_chooses_in_turn_order_before_any_is_sacrificed() {
    let (mut game, device) = game(&["Test Land", "Test Bear", "Test Wolf", "Test Elk"]);
    let (me, them) = (game.me, game.them);
    for name in [OWL.name, ELK.name, LAND.name] {
        game.give(me, name, Zone::Battlefield);
    }
    activate(&mut game, device, 1);
    assert_eq!(game.s.turn().active(), me);
    // Ours are two creatures: both go, unasked. Theirs are three, of which they pick two.
    sacrifice(&mut game, them, 2, "Test Bear");
    assert_eq!(controlled(&game, me).len(), 4, "ours wait for their choice");
    sacrifice(&mut game, them, 1, "Test Elk");

    assert_eq!(controlled(&game, me), ["Test Edict", "Test Land"]);
    assert_eq!(controlled(&game, them), ["Test Land", "Test Wolf"]);
}

/// Lands count for the player who controlled them as they were sacrificed, not for their owner, and
/// an artifact land is a land. A player who sacrificed no land is not asked. The first player's
/// finds wait in the library until every player has searched, and all enter together, tapped.
#[test]
fn each_player_searches_for_the_lands_they_sacrificed_and_all_enter_together() {
    for both in [false, true] {
        let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
        game.x = Scratch::recording();
        let (me, them) = (game.me, game.them);
        let wave = game.give(me, WAVE.name, Zone::Battlefield);
        game.give(me, EDICT.name, Zone::Battlefield);
        if both {
            game.give(me, SEAT.name, Zone::Battlefield);
        }
        game.give(them, SEAT.name, Zone::Battlefield);
        let lent = game.give(me, SEAT.name, Zone::Battlefield);
        game.s.board().set_controller(lent, them);
        activate(&mut game, wave, 0);

        let searchers: &[(Seat, u16)] = if both {
            &[(me, 1), (them, 2)]
        } else {
            &[(them, 2)]
        };
        for &(player, most) in searchers {
            let d = game.current();
            assert_eq!((d.player, d.prompt.purpose), (player, Purpose::MaySearch));
            assert!(!controlled(&game, me).contains(&LAND.name), "mine waits");
            game.pick(Opt::Yes);
            for _ in 0..most {
                let d = game.current();
                assert_eq!((d.player, d.prompt.most), (player, most), "{d:?}");
                let land = (0..d.len())
                    .filter_map(|i| d.candidates.option(Choice::at(i)))
                    .find(|opt| matches!(opt, Opt::Object(_)));
                game.pick(land.expect("a basic land"));
            }
        }
        assert_eq!(game.current().kind, DecisionKind::Priority);
        assert_eq!(controlled(&game, them), ["Test Land"; 2]);
        let mine: &[&str] = if both {
            &["Test Land", "Test Wave"]
        } else {
            &["Test Wave"]
        };
        assert_eq!(controlled(&game, me), mine);
        let entered = super::fixture_slots(game.s.in_zone(Zone::Battlefield))
            .filter(|&slot| slot != wave)
            .all(|slot| game.s.object(slot).is_tapped());
        assert!(entered, "each enters tapped");
    }
}
