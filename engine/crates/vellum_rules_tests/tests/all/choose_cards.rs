//! Choosing exactly N cards from several zones at once (`Effect::ChooseCards`), and cards put
//! into libraries with each owner arranging their own (`LibraryPosition::TopAnyOrder` and
//! `LibraryPosition::BottomAnyOrder`), through test cards shaped like Doomsday ("Search your
//! library and graveyard for five cards and exile the rest. Put the chosen cards on top of your
//! library in any order.") and Terminus ("Put all creatures on the bottom of their owners'
//! libraries.").

use crate::Other as _;
use crate::SHARED_ZONES_FORMAT;
use vellum_card::definition::Shape;
use vellum_card::effect::build::{
    choose_cards, choose_one_of_each, except_those, exile, permanents, put_into_library,
    return_to_hand, sequence, those,
};
use vellum_card::{
    Ability, CardDef, ChoiceEffect, Cost, Effect, Face, Filter, LibraryPosition, ManaCost,
    ObjectAbility, Objects, Players, Prompt, Purpose, Subtype, Subtypes, Types,
};

use super::cast::Game;
use super::target_chosen_by_another::Pod;
use super::{LAND, begin};
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::{Event, Sink};
use crate::facade::state::{State, Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, GameTable, Opt, Profile, Scratch};

/// "Your library and graveyard", as one set.
const LIBRARY_AND_GRAVEYARD: Objects = Objects::CardsIn {
    players: &Players::You,
    zones: &[Zone::Library, Zone::Graveyard],
};

/// "Your library", for a pick of one card already in it.
const LIBRARY: Objects = Objects::CardsIn {
    players: &Players::You,
    zones: &[Zone::Library],
};

/// Doomsday's first two sentences, with the cards put on top before the rest are exiled, so
/// that "the rest" is what the instruction before did not act on.
static DOOM: CardDef = CardDef {
    name: "Test Doom",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::NONE).effect(&sequence(&[
                choose_cards(Players::You, LIBRARY_AND_GRAVEYARD, 5),
                put_into_library(those(), LibraryPosition::TopAnyOrder),
                exile(except_those(&LIBRARY_AND_GRAVEYARD)),
            ])),
            Ability::activated(Cost::NONE).effect(&put_into_library(
                permanents(Filter::Types(Types::CREATURE)),
                LibraryPosition::BottomAnyOrder,
            )),
            Ability::activated(Cost::NONE).effect(&sequence(&[
                choose_cards(Players::You, LIBRARY, 1),
                put_into_library(those(), LibraryPosition::TopAnyOrder),
            ])),
        ],
        has_mana_cost: true,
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
static FOX: CardDef = creature("Test Fox");

static CARDS: CardTable = CardTable::new(&[
    &LAND, &DOOM, &BEAR, &WOLF, &ELK, &OWL, &FOX, &PICKER, &GOLEM,
]);
const DECK: &Decklist = &[
    (2, "Test Picker"),
    (1, "Test Golem"),
    (30, "Test Land"),
    (1, "Test Doom"),
    (2, "Test Bear"),
    (1, "Test Wolf"),
    (1, "Test Elk"),
    (1, "Test Owl"),
    (1, "Test Fox"),
];

/// "Exile an artifact card and/or a creature card from your graveyard."
static PICKER: CardDef = CardDef {
    name: "Test Picker",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::NONE).effect(&sequence(&[
            choose_one_of_each(
                Players::You,
                Objects::Matching(&GRAVEYARD, ARTIFACT_OR_CREATURE),
                Prompt::new(Purpose::Choose),
            ),
            exile(those()),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

const GRAVEYARD: Objects = Objects::CardsIn {
    players: &Players::You,
    zones: &[Zone::Graveyard],
};

const ARTIFACT_OR_CREATURE: Filter = Filter::AnyOf(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Types(Types::CREATURE),
]);

/// A card of both kinds.
static GOLEM: CardDef = CardDef {
    name: "Test Golem",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// The objects the open pick offers. A pick that may end lists them as options beside its end.
fn offered_slots(game: &mut Game) -> Vec<Slot> {
    let d = game.current();
    (0..d.len())
        .filter_map(|i| match d.candidates.option(Choice::at(i)) {
            Some(Opt::Object(slot)) => Some(slot),
            _ => None,
        })
        .collect()
}

/// The names the open pick offers.
fn offered(game: &mut Game) -> Vec<&'static str> {
    let slots = offered_slots(game);
    let mut names: Vec<_> = (slots.into_iter())
        .map(|slot| game.s.definition_name(&game.t, slot))
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

/// A card of both kinds fills whichever place the other pick leaves.
#[test]
fn one_card_of_each_kind_is_offered_while_each_picked_has_a_place_of_its_own() {
    for (first, then) in [
        (GOLEM.name, vec![BEAR.name, PICKER.name]),
        (BEAR.name, vec![GOLEM.name, PICKER.name]),
    ] {
        let (mut game, _) = game();
        let me = game.me;
        let device = game.give(me, PICKER.name, Zone::Battlefield);
        for name in [BEAR.name, GOLEM.name, PICKER.name, LAND.name] {
            game.give(me, name, Zone::Graveyard);
        }
        activate(&mut game, device, 0);
        assert_eq!(offered(&mut game), [BEAR.name, GOLEM.name, PICKER.name]);
        let slot = (offered_slots(&mut game).into_iter())
            .find(|&slot| game.s.definition_name(&game.t, slot) == first)
            .expect("the first pick is offered");
        game.pick(Opt::Object(slot));
        assert_eq!(offered(&mut game), then, "after {first}");
    }
}

/// A game of [`DECK`] mirrors with the Doom device on the starting player's battlefield.
fn game() -> (Game, Slot) {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let device = game.give(game.me, DOOM.name, Zone::Battlefield);
    (game, device)
}

/// A game of the shared-deck format, one library and one graveyard dealt from [`DECK`], with
/// empty hands and the Doom device on the battlefield under the starting player's control.
fn shared_game() -> (Game, Slot) {
    let t = GameTable::new(SHARED_ZONES_FORMAT, &CARDS, [DECK, &[]]).unwrap();
    let mut s = State::new(&t, 5, Profile::EXACT).unwrap();
    begin(&t, &mut s);
    let me = s.turn().starting_player();
    for p in [crate::facade::ids::Seat::P0, crate::facade::ids::Seat::P1] {
        for slot in super::fixture_slots(s.zone(ZoneKey::Of(p, Zone::Hand))) {
            (s.move_object(&mut Sink::off(), slot, Zone::Library, Place::Bottom)).unwrap();
        }
    }
    let device = named_in_library(&t, &s, me, DOOM.name);
    s.claim(device, me);
    (s.move_object(&mut Sink::off(), device, Zone::Battlefield, Place::Top)).unwrap();
    let mut game = Game {
        t,
        s,
        x: Scratch::new(),
        me,
        them: me.other(),
    };
    game.main(me);
    (game, device)
}

fn named_in_library(
    t: &GameTable,
    s: &State,
    player: crate::facade::ids::Seat,
    name: &str,
) -> Slot {
    *s.library(player)
        .iter()
        .find(|&&slot| s.definition_name(t, slot) == name)
        .unwrap_or_else(|| panic!("no {name} in the library"))
}

fn activate(game: &mut Game, device: Slot, index: u8) {
    game.pick(Opt::Activate {
        slot: device,
        ability: ObjectAbility::own(index),
    });
    game.pass_both();
}

/// The names of a player's library from the top down.
fn top_down(game: &Game, player: crate::facade::ids::Seat) -> Vec<&'static str> {
    let library = game.s.library(player);
    library
        .iter()
        .rev()
        .map(|&slot| game.s.definition_name(&game.t, slot))
        .collect()
}

/// The names of a player's library from the bottom up.
fn bottom_up(game: &Game, player: crate::facade::ids::Seat) -> Vec<&'static str> {
    let library = game.s.library(player);
    library
        .iter()
        .map(|&slot| game.s.definition_name(&game.t, slot))
        .collect()
}

/// The open decision, which must offer a card named `name`, answered with it.
fn pick_named(game: &mut Game, name: &str) {
    let d = game.current();
    let slot = d
        .object_candidates()
        .find(|&slot| game.s.definition_name(&game.t, slot) == name)
        .unwrap_or_else(|| panic!("{name} not offered in {d:?}"));
    game.pick_object(slot);
}

/// The open decision, which must be the arrangement asked of `player`, answered with the card
/// named `name`.
fn arrange(game: &mut Game, player: crate::facade::ids::Seat, name: &str) {
    let d = game.current();
    assert_eq!(
        (d.prompt.purpose, d.player),
        (Purpose::Arrange, player),
        "{d:?}"
    );
    pick_named(game, name);
}

/// Five cards found among a library and a graveyard: Bear, Wolf and Elk from the library, Owl
/// and Fox from the graveyard, then arranged Owl, Bear, Fox, Wolf from the top, Elk last and
/// unasked.
fn doom_with_two_in_graveyard(game: &mut Game, device: Slot) {
    let me = game.me;
    game.give(me, OWL.name, Zone::Graveyard);
    game.give(me, FOX.name, Zone::Graveyard);
    activate(game, device, 0);
    let d = game.current();
    assert_eq!(
        (d.kind, d.prompt.purpose, d.prompt.most, d.player),
        (DecisionKind::ChooseObject, Purpose::Search, 5, me),
        "an exact pick of five offers no end"
    );
    for name in [BEAR.name, OWL.name, WOLF.name, FOX.name, ELK.name] {
        pick_named(game, name);
    }
    for name in [OWL.name, BEAR.name, FOX.name, WOLF.name] {
        arrange(game, me, name);
    }
}

#[test]
fn five_cards_found_in_a_library_and_graveyard_go_on_top_in_the_order_chosen() {
    let (mut game, device) = game();
    let me = game.me;
    // All but the Owl and Fox, which go to the graveyard, and the three found with them.
    let rest = game.s.library(me).len() - 5;
    game.x = Scratch::recording();
    doom_with_two_in_graveyard(&mut game, device);

    assert_eq!(game.current().kind, DecisionKind::Priority);
    assert_eq!(
        top_down(&game, me),
        ["Test Owl", "Test Bear", "Test Fox", "Test Wolf", "Test Elk"]
    );
    assert!(game.s.graveyard(me).is_empty());
    assert_eq!(
        game.s.zone(ZoneKey::Of(me, Zone::Exile)).count() as usize,
        rest
    );
    // The rest of both zones go to exile in one batch: no other move comes between them.
    let moves: Vec<Zone> = game
        .x
        .events
        .drain()
        .filter_map(|event| match event {
            Event::ZoneChange { to, .. } => Some(to),
            _ => None,
        })
        .collect();
    let first = moves.iter().position(|&to| to == Zone::Exile).unwrap();
    assert!(
        moves[first..first + rest]
            .iter()
            .all(|&to| to == Zone::Exile)
    );
    assert!(!moves[first + rest..].contains(&Zone::Exile));
}

#[test]
fn with_four_cards_in_the_two_zones_all_four_are_found_and_none_is_exiled() {
    let (mut game, device) = game();
    let me = game.me;
    // One of each, the second Bear exiled with the lands.
    let mut keep = vec![BEAR.name, WOLF.name, ELK.name, OWL.name];
    for slot in game.s.library(me).to_vec() {
        let name = game.s.definition_name(&game.t, slot);
        if let Some(i) = keep.iter().position(|&kept| kept == name) {
            keep.remove(i);
        } else {
            (game.s)
                .move_object(&mut Sink::off(), slot, Zone::Exile, Place::Top)
                .unwrap();
        }
    }
    let exiled = game.s.zone(ZoneKey::Of(me, Zone::Exile)).count();
    game.give(me, OWL.name, Zone::Graveyard);
    activate(&mut game, device, 0);

    // Nothing to choose: the first question is the order.
    for name in [OWL.name, BEAR.name, WOLF.name] {
        arrange(&mut game, me, name);
    }
    assert_eq!(game.current().kind, DecisionKind::Priority);
    assert_eq!(
        top_down(&game, me),
        ["Test Owl", "Test Bear", "Test Wolf", "Test Elk"]
    );
    assert_eq!(game.s.zone(ZoneKey::Of(me, Zone::Exile)).count(), exiled);
}

#[test]
fn each_owner_arranges_their_own_cards_on_the_bottom_in_turn_order() {
    let (mut game, device) = game();
    let (me, them) = (game.me, game.them);
    game.give(me, BEAR.name, Zone::Battlefield);
    game.give(me, WOLF.name, Zone::Battlefield);
    game.give(them, WOLF.name, Zone::Battlefield);
    game.give(them, BEAR.name, Zone::Battlefield);
    activate(&mut game, device, 1);

    // The active player first; each has one pick, the last card left going under it.
    arrange(&mut game, me, BEAR.name);
    arrange(&mut game, them, WOLF.name);
    assert_eq!(game.current().kind, DecisionKind::Priority);
    assert_eq!(bottom_up(&game, me)[..2], ["Test Wolf", "Test Bear"]);
    assert_eq!(bottom_up(&game, them)[..2], ["Test Bear", "Test Wolf"]);
}

#[test]
fn identical_cards_and_a_lone_card_are_put_on_the_bottom_without_a_question() {
    let (mut game, device) = game();
    let (me, them) = (game.me, game.them);
    game.give(me, BEAR.name, Zone::Battlefield);
    game.give(me, BEAR.name, Zone::Battlefield);
    game.give(them, WOLF.name, Zone::Battlefield);
    activate(&mut game, device, 1);

    assert_eq!(game.current().kind, DecisionKind::Priority);
    assert_eq!(bottom_up(&game, me)[..2], ["Test Bear", "Test Bear"]);
    assert_eq!(bottom_up(&game, them)[0], "Test Wolf");
}

#[test]
fn a_lone_card_chosen_from_deep_in_the_library_goes_on_top() {
    let (mut game, device) = game();
    let me = game.me;
    let bottom = game.s.library(me)[0];
    activate(&mut game, device, 2);
    game.pick_object(bottom);

    assert_eq!(game.current().kind, DecisionKind::Priority);
    assert_eq!(game.s.library(me).last(), Some(&bottom));
}

#[test]
fn the_other_player_learns_neither_the_cards_found_nor_their_order() {
    let (mut game, device) = game();
    let (me, them) = (game.me, game.them);
    game.x = Scratch::recording();
    doom_with_two_in_graveyard(&mut game, device);

    let library = game.s.library(me);
    assert_eq!(library.len(), 5);
    for &slot in library {
        assert!(game.s.knows(me, slot));
        // Not even the two that were in the graveyard, whose order would tell them apart.
        assert!(!game.s.knows(them, slot));
    }
    assert!(
        !game
            .x
            .events
            .drain()
            .any(|event| matches!(event, Event::Reveal { .. } | Event::LookedAt(_)))
    );
}

#[test]
fn in_the_shared_deck_format_the_player_searches_and_arranges_the_one_library() {
    let (mut game, device) = shared_game();
    let me = game.me;
    let owl = named_in_library(&game.t, &game.s, me, OWL.name);
    (game.s)
        .move_object(&mut Sink::off(), owl, Zone::Graveyard, Place::Top)
        .unwrap();
    assert!(!game.s.has_owner(owl));
    let rest = game.s.library(me).len() - 4;
    activate(&mut game, device, 0);
    let d = game.current();
    assert_eq!((d.prompt.purpose, d.player), (Purpose::Search, me));
    for name in [BEAR.name, OWL.name, WOLF.name, FOX.name, ELK.name] {
        pick_named(&mut game, name);
    }
    // The cards have no owner, so the player who searched arranges them all.
    for name in [FOX.name, OWL.name, ELK.name, BEAR.name] {
        arrange(&mut game, me, name);
    }

    assert_eq!(game.current().kind, DecisionKind::Priority);
    assert_eq!(
        top_down(&game, game.them),
        ["Test Fox", "Test Owl", "Test Elk", "Test Bear", "Test Wolf"]
    );
    assert!(
        game.s
            .library(me)
            .iter()
            .all(|&slot| !game.s.has_owner(slot))
    );
    assert!(game.s.graveyard(me).is_empty());
    let exile = game.s.zone(ZoneKey::Of(me, Zone::Exile))
        | game.s.zone(ZoneKey::Of(game.them, Zone::Exile));
    assert_eq!(exile.count() as usize, rest);
}

/// "Each player chooses a creature type and returns any number of cards of that type from their
/// graveyard to their hand."
static SIFT: CardDef = vellum_card::card(
    "Test Sift",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&sequence(&[
            Effect::Choice(ChoiceEffect::EachChoosesCreatureTypeThenCards),
            return_to_hand(those()),
        ]))])],
);

static ELF: CardDef = vellum_card::card(
    "Test Elf",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[Subtype::Elf]))
        .power_toughness(1, 1)],
);
static GOBLIN: CardDef = vellum_card::card(
    "Test Goblin",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[Subtype::Goblin]))
        .power_toughness(1, 1)],
);
/// A card of a creature type that is no creature card.
static KIN: CardDef = vellum_card::card(
    "Test Kin",
    &[Face::EMPTY
        .types(Types::KINDRED.union(Types::SORCERY))
        .subtypes(Subtypes::of(&[Subtype::Elf]))],
);

static SIFT_CARDS: CardTable = CardTable::new(&[&LAND, &SIFT, &ELF, &GOBLIN, &KIN]);
const SIFT_DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Sift"),
    (4, "Test Elf"),
    (4, "Test Goblin"),
    (4, "Test Kin"),
];

/// Players choose in turn order from the active player, each a type and then any number of
/// their own cards of it, none at all included, and the cards return together once all have.
#[test]
fn each_player_chooses_a_type_and_any_number_of_their_cards_return_together() {
    let mut g = Pod::of(&SIFT_CARDS, SIFT_DECK, 4);
    let elf = g.give(Seat::P0, ELF.name, Zone::Graveyard);
    let kin = g.give(Seat::P0, KIN.name, Zone::Graveyard);
    let goblin = g.give(Seat::P0, GOBLIN.name, Zone::Graveyard);
    let theirs = g.give(Seat::P1, ELF.name, Zone::Graveyard);
    g.s.board().set_active(Seat::P2);
    g.cast(Seat::P0, SIFT.name);
    let mut asked = Vec::new();
    let mut returning = vec![elf, kin];
    let mut shown = Vec::new();
    loop {
        let d = g.settle();
        if d.kind == DecisionKind::Priority {
            break;
        }
        let subtype = |i: u16| match d.candidates.option(Choice(i)) {
            Some(Opt::Number(n)) => g.t.subtypes().subtype(u8::try_from(n).unwrap()),
            _ => None,
        };
        if let Some(i) = (0..d.len() as u16).find(|&i| subtype(i) == Some(Subtype::Elf)) {
            asked.push(d.player);
            g.answer(Choice(i));
        } else if d.player == Seat::P0 && !returning.is_empty() {
            let card = returning.pop().unwrap();
            g.pick(&d, Opt::Object(card));
            shown.extend(g.revealed());
            assert_eq!(g.s.object(kin).zone(), Zone::Graveyard, "not yet");
        } else {
            g.pick(&d, Opt::Done);
        }
    }
    assert_eq!(asked, [Seat::P2, Seat::P3, Seat::P0, Seat::P1]);
    shown.extend(g.revealed());
    shown.sort_unstable();
    let mut picked = vec![elf, kin];
    picked.sort_unstable();
    assert_eq!(shown, picked, "both choices were public");
    let zones = [elf, kin, goblin, theirs].map(|slot| g.s.object(slot).zone());
    assert_eq!(
        zones,
        [Zone::Hand, Zone::Hand, Zone::Graveyard, Zone::Graveyard]
    );
}

/// Tokens put into a library cease to exist on the next state-based check (CR 704.5d), so
/// `BottomAnyOrder` only asks the owner to arrange non-token cards. This keeps stacked and
/// unstacked tokens from diverging when their multiplicity is reset off the battlefield.
#[test]
fn bottom_any_order_skips_tokens_when_arranging() {
    use vellum_kernel::SlotId;
    let (mut g, device) = game();
    let me = g.me;
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    let wolf = g.give(me, WOLF.name, Zone::Graveyard);
    let what = g.s.copiable(wolf);
    let token = Slot::pool()
        .find(|&s| g.s.object(s).zone() == Zone::Nowhere)
        .expect("a free slot");
    g.s.make_token(&g.t, token, me, what).unwrap();
    g.s.move_object(&mut Sink::off(), token, Zone::Battlefield, Place::Top)
        .unwrap();
    activate(&mut g, device, 1);
    assert_eq!(
        g.current().kind,
        DecisionKind::Priority,
        "one non-token creature and one token should not ask to arrange"
    );
    assert_eq!(g.s.object(bear).zone(), Zone::Library);
    assert_eq!(g.s.object(token).zone(), Zone::Library);
}

/// Revealing cards and putting them on the bottom of a library "in any order" (`put_rest` with
/// `LibraryRest::Bottom(LibraryOrder::Any)`) hides their order from opponents (CR 401.4): only
/// the player who ordered them knows which card is in which slot afterwards.
#[test]
fn put_rest_bottom_any_order_hides_positions_from_opponents() {
    use vellum_card::effect::build::reveal_until_then;
    use vellum_card::{LibraryOrder, LibraryRest, PutTo, Revealed};

    static REVEAL_BOTTOM: CardDef = CardDef {
        name: "Test Reveal Bottom",
        shape: Shape::Single,
        faces: &[Face {
            types: Types::ARTIFACT,
            abilities: &[Ability::activated(Cost::NONE).effect(&reveal_until_then(
                Players::You,
                Filter::Types(Types::PLANESWALKER),
                &Revealed {
                    found: PutTo::Hand { reveal: false },
                    rest: LibraryRest::Bottom(LibraryOrder::Any),
                    matches: 1,
                },
            ))],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };
    static CARDS_REVEAL: CardTable = CardTable::new(&[&BEAR, &WOLF, &REVEAL_BOTTOM]);
    let deck: &Decklist = &[(10, BEAR.name), (10, WOLF.name), (1, REVEAL_BOTTOM.name)];
    let mut g = Game::with(&CARDS_REVEAL, deck, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let device = g.give(me, REVEAL_BOTTOM.name, Zone::Battlefield);
    let bear = g.give(me, BEAR.name, Zone::Exile);
    let wolf = g.give(me, WOLF.name, Zone::Exile);
    // Clear the rest of `me`'s library so only one Bear and one Wolf are revealed and ordered.
    for slot in super::fixture_slots(g.s.zone(ZoneKey::Of(me, Zone::Library))) {
        g.s.move_object(&mut Sink::off(), slot, Zone::Exile, Place::Top)
            .unwrap();
    }
    g.s.move_object(&mut Sink::off(), bear, Zone::Library, Place::Top)
        .unwrap();
    g.s.move_object(&mut Sink::off(), wolf, Zone::Library, Place::Top)
        .unwrap();

    activate(&mut g, device, 0);
    // Put Bear on the bottom first, then Wolf under it.
    let lib = g.s.library(me).to_vec();
    assert_eq!(lib.len(), 2);
    g.pick_object(bear);
    if g.current().kind != DecisionKind::Priority {
        g.pick_object(wolf);
    }

    assert_eq!(g.current().kind, DecisionKind::Priority);
    for &slot in g.s.library(me) {
        assert!(g.s.knows(me, slot), "owner should still know {slot:?}");
        assert!(
            !g.s.knows(them, slot),
            "opponent should forget the order of {slot:?}"
        );
    }
}
