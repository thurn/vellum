//! Where cards a player looked at, revealed or found go ([`PutTo`]): a look that puts chosen
//! creatures onto the battlefield, as Collected Company does, a reveal that puts the card it
//! found into the hand and the rest into the graveyard, as Hermit Druid does, and a search
//! that splits two lands between the battlefield and the hand, as Cultivate does. The cards
//! here are test-only stand-ins shaped like those.

use vellum_card::definition::Shape;
use vellum_card::effect::build::{dig_choose, gain_life, permanents, reveal_until_then, you};
use vellum_card::phrases::when_enters;
use vellum_card::prelude::mana_value_at_most;
use vellum_card::{
    Ability, Amount, CardDef, Choose, Comparison, Condition, Cost, Effect, Face, Filter, Found,
    LibraryOrder, LibraryRest, ManaCost, ObjectAbility, Players, Purpose, PutTo, Revealed, Subtype,
    Subtypes, Supertypes, Taken, TargetSpec, Types,
};

use super::cast::{Game, index_of, object_index};
use super::{DUAL, LAND};
use crate::facade::bitboard::Bitboard;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{Event, Sink};
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, Scratch};

/// "Put up to two creature cards with mana value 3 or less from among them onto the
/// battlefield. Put the rest on the bottom of your library in any order."
static COMPANY: Choose = Choose {
    count: 2,
    up_to: true,
    filter: Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(3)]),
    to: PutTo::Battlefield { tapped: false },
    different: None,
};

static DEVICE: CardDef = CardDef {
    name: "Test Put Device",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::NONE).effect(&dig_choose(
                you(),
                6,
                &COMPANY,
                LibraryRest::Bottom(LibraryOrder::Any),
            )),
            // "Search your library for up to two land cards, put one onto the battlefield
            // tapped and the other into your hand, then shuffle."
            Ability::activated(Cost::NONE).effect(&Effect::Search {
                player: Players::You,
                filter: Filter::Types(Types::LAND),
                count: Amount::Fixed(2),
                found: Found::Split {
                    first: PutTo::Battlefield { tapped: true },
                    rest: PutTo::Hand { reveal: false },
                },
            }),
            Ability::activated(Cost::NONE).effect(&reveal_until_then(
                you(),
                Filter::Types(Types::LAND),
                &Revealed {
                    found: PutTo::Hand { reveal: false },
                    rest: LibraryRest::Graveyard,
                    matches: 1,
                },
            )),
            // "Search your library for up to three land cards. Put two of them onto the
            // battlefield tapped and the other into your hand, then shuffle."
            Ability::activated(Cost::NONE).effect(&Effect::Search {
                player: Players::You,
                filter: Filter::Types(Types::LAND),
                count: Amount::Fixed(3),
                found: Found::SplitMany {
                    count: 2,
                    first: PutTo::Battlefield { tapped: true },
                    rest: PutTo::Hand { reveal: false },
                },
            }),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A creature of mana value 2 that gains its controller 1 life as it enters.
static BEAR: CardDef = CardDef {
    name: "Test Entering Bear",
    faces: &[Face::EMPTY
        .cost(ManaCost::generic(2))
        .types(Types::CREATURE)
        .abilities(&[when_enters(&gain_life(Players::You, 1))])],
    ..DEVICE
};

/// A creature of mana value 4, too large for [`COMPANY`].
static GIANT: CardDef = CardDef {
    name: "Test Giant",
    faces: &[Face::EMPTY
        .cost(ManaCost::generic(4))
        .types(Types::CREATURE)],
    ..DEVICE
};

static CARDS: CardTable = CardTable::new(&[&LAND, &DUAL, &DEVICE, &BEAR, &GIANT]);
const DECK: &Decklist = &[
    (36, "Test Land"),
    (1, "Test Dual"),
    (1, "Test Put Device"),
    (2, "Test Entering Bear"),
    (1, "Test Giant"),
];

/// A game with the device on the battlefield and, on top of the library, a bear, a giant and
/// another bear, then lands.
fn game() -> (Game, Slot, [Slot; 3]) {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let device = game.give(game.me, DEVICE.name, Zone::Battlefield);
    let second = game.on_top(game.me, BEAR.name);
    let giant = game.on_top(game.me, GIANT.name);
    let first = game.on_top(game.me, BEAR.name);
    game.x = Scratch::recording();
    (game, device, [first, giant, second])
}

fn activate(game: &mut Game, device: Slot, index: u8) {
    game.pick(Opt::Activate {
        slot: device,
        ability: ObjectAbility::own(index),
    });
    game.pass_both();
}

/// Answers every question of the resolution with its first option, as the bottom order of
/// interchangeable cards, until a player has priority again.
fn finish(game: &mut Game) {
    while game.current().kind != DecisionKind::Priority {
        game.choose(Choice(0));
    }
}

/// Exiles every card of `player`'s library but `keep`, from the bottom up, so the library is
/// as short as a test needs.
fn shorten_library(game: &mut Game, keep: usize) {
    let library = game.s.library(game.me).to_vec();
    for &slot in &library[..library.len() - keep] {
        game.s
            .move_object(&mut Sink::off(), slot, Zone::Exile, Place::Top)
            .unwrap();
    }
}

/// Picks the first object the open decision offers, returning it.
fn pick_any_object(game: &mut Game) -> Slot {
    let d = game.current();
    let slot = (0..d.len())
        .find_map(|i| match d.candidates.option(Choice(i as u16)) {
            Some(Opt::Object(slot)) => Some(slot),
            _ => None,
        })
        .expect("an object offered");
    game.pick(Opt::Object(slot));
    slot
}

fn battlefield(game: &Game) -> Bitboard<Slot> {
    game.s.zone(ZoneKey::Of(game.me, Zone::Battlefield))
}

fn hand(game: &Game) -> Bitboard<Slot> {
    game.s.zone(ZoneKey::Of(game.me, Zone::Hand))
}

#[test]
fn a_look_puts_both_chosen_creatures_onto_the_battlefield_together() {
    let (mut game, device, [first, giant, second]) = game();
    activate(&mut game, device, 0);
    let d = game.current();
    assert_eq!(d.prompt.purpose, Purpose::Look);
    // Each card's mana value must be 3 or less: the giant's 4 is not offered.
    assert!(index_of(&d, Opt::Object(giant)).is_none());
    // The two bears are alike: the pick offers them as one.
    let one = pick_any_object(&mut game);
    let other = pick_any_object(&mut game);
    assert_eq!(
        Bitboard::single(one) | Bitboard::single(other),
        Bitboard::single(first) | Bitboard::single(second)
    );
    finish(&mut game);

    assert!(battlefield(&game).contains(first) && battlefield(&game).contains(second));
    // One event put both onto the battlefield, so both enter triggers wait together.
    assert_eq!(game.s.stack().len(), 2);
    let library = game.s.library(game.me);
    assert!(
        library[..4].contains(&giant),
        "the giant goes to the bottom"
    );
    assert_eq!(library.len(), 38);
}

#[test]
fn a_look_that_chooses_none_puts_all_six_on_the_bottom() {
    let (mut game, device, [first, giant, second]) = game();
    let top_six: Vec<_> = game
        .s
        .library(game.me)
        .iter()
        .rev()
        .take(6)
        .copied()
        .collect();
    activate(&mut game, device, 0);
    game.pick(Opt::Done);
    finish(&mut game);

    assert!(!battlefield(&game).contains(first) && !battlefield(&game).contains(second));
    let library = game.s.library(game.me);
    for slot in top_six {
        assert!(
            library[..6].contains(&slot),
            "every card looked at is on the bottom"
        );
    }
    assert!(library[..6].contains(&giant));
}

#[test]
fn a_look_at_a_library_of_four_looks_at_four() {
    let (mut game, device, [first, giant, second]) = game();
    shorten_library(&mut game, 4);
    activate(&mut game, device, 0);
    assert_eq!(game.current().prompt.count, 4);
    // The two bears are alike: the pick offers them as one.
    let one = pick_any_object(&mut game);
    let other = pick_any_object(&mut game);
    assert_eq!(
        Bitboard::single(one) | Bitboard::single(other),
        Bitboard::single(first) | Bitboard::single(second)
    );
    finish(&mut game);

    assert!(battlefield(&game).contains(first) && battlefield(&game).contains(second));
    let library = game.s.library(game.me);
    assert_eq!(library.len(), 2);
    assert!(library.contains(&giant));
}

#[test]
fn a_reveal_with_no_land_puts_every_revealed_card_into_the_graveyard() {
    let (mut game, device, [first, giant, second]) = game();
    shorten_library(&mut game, 3);
    activate(&mut game, device, 2);
    finish(&mut game);

    assert!(game.s.library(game.me).is_empty());
    let graveyard = game.s.graveyard(game.me);
    assert_eq!(graveyard.len(), 3);
    assert!(
        [first, giant, second]
            .iter()
            .all(|slot| graveyard.contains(slot))
    );
    assert!(hand(&game).is_empty());
}

#[test]
fn a_reveal_puts_the_land_into_the_hand_and_the_cards_above_it_into_the_graveyard() {
    let (mut game, device, [first, giant, second]) = game();
    let land = game.s.library(game.me)[game.s.library(game.me).len() - 4];
    activate(&mut game, device, 2);
    finish(&mut game);

    assert_eq!(hand(&game).sole(), Some(land));
    let graveyard = game.s.graveyard(game.me);
    assert_eq!(graveyard.len(), 3);
    assert!(
        [first, giant, second]
            .iter()
            .all(|slot| graveyard.contains(slot))
    );
}

#[test]
fn a_split_search_puts_the_chosen_land_onto_the_battlefield_tapped_and_the_other_into_hand() {
    let (mut game, device, _) = game();
    let dual = game.on_top(game.me, DUAL.name);
    activate(&mut game, device, 1);
    assert_eq!(game.current().prompt.purpose, Purpose::Search);
    game.pick(Opt::Object(dual));
    let land = pick_any_object(&mut game);
    let d = game.current();
    assert_eq!(d.prompt.purpose, Purpose::Choose);
    game.pick_object(dual);
    finish(&mut game);

    assert!(battlefield(&game).contains(dual));
    assert!(game.s.object(dual).is_tapped());
    assert_eq!(hand(&game).sole(), Some(land));
    assert!(!battlefield(&game).contains(land));
}

#[test]
fn a_split_search_that_finds_one_land_puts_it_onto_the_battlefield_tapped() {
    let (mut game, device, _) = game();
    let dual = game.on_top(game.me, DUAL.name);
    activate(&mut game, device, 1);
    game.pick(Opt::Object(dual));
    game.pick(Opt::Done);
    finish(&mut game);

    assert!(battlefield(&game).contains(dual));
    assert!(game.s.object(dual).is_tapped());
    assert!(hand(&game).is_empty());
}

#[test]
fn a_split_of_three_puts_the_two_chosen_lands_onto_the_battlefield_and_the_other_into_hand() {
    let (mut game, device, _) = game();
    let dual = game.on_top(game.me, DUAL.name);
    activate(&mut game, device, 3);
    game.pick(Opt::Object(dual));
    let lands = [pick_any_object(&mut game), pick_any_object(&mut game)];
    let d = game.current();
    assert_eq!((d.prompt.purpose, d.prompt.most), (Purpose::Choose, 2));
    // The dual stays for the hand.
    for _ in 0..2 {
        let d = game.current();
        let land = lands
            .into_iter()
            .find(|&land| object_index(&d, land).is_some());
        game.pick_object(land.expect("a land offered"));
    }
    finish(&mut game);

    let both = Bitboard::single(lands[0]) | Bitboard::single(lands[1]);
    assert_eq!(battlefield(&game) & both, both);
    assert!(lands.iter().all(|&land| game.s.object(land).is_tapped()));
    assert_eq!(hand(&game).sole(), Some(dual));
}

/// The ruling of a search that finds two cards or fewer: "you'll put them onto the battlefield
/// tapped. You won't be able to put any of them into your hand, even if you want to."
#[test]
fn a_split_of_three_that_finds_two_puts_both_onto_the_battlefield() {
    let (mut game, device, _) = game();
    let dual = game.on_top(game.me, DUAL.name);
    activate(&mut game, device, 3);
    game.pick(Opt::Object(dual));
    let land = pick_any_object(&mut game);
    game.pick(Opt::Done);
    assert_eq!(
        game.current().kind,
        DecisionKind::Priority,
        "nothing to split"
    );

    assert!(battlefield(&game).contains(dual) && battlefield(&game).contains(land));
    assert!(game.s.object(dual).is_tapped() && game.s.object(land).is_tapped());
    assert!(hand(&game).is_empty());
}

#[test]
fn a_split_search_that_finds_nothing_only_shuffles() {
    let (mut game, device, _) = game();
    let before = battlefield(&game);
    activate(&mut game, device, 1);
    game.pick(Opt::Done);
    finish(&mut game);

    assert_eq!(battlefield(&game), before);
    assert!(hand(&game).is_empty());
    assert!(
        game.x
            .events
            .drain()
            .any(|event| event == Event::LibraryShuffled { player: game.me })
    );
}

static PERMANENT_MV_3_OR_LESS: Filter =
    Filter::All(&[Filter::Types(Types::PERMANENT), mana_value_at_most(3)]);

static REVEALED_TOP_OFFER: Choose = Choose {
    count: 1,
    up_to: false,
    filter: Filter::Any,
    to: PutTo::MayEnterMatchingElseHand(&PERMANENT_MV_3_OR_LESS),
    different: None,
};

static CONTROLS_WASTES: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
        Filter::Named("Wastes"),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

static MAY_ENTER_DEVICE: CardDef = CardDef {
    name: "Test May Enter Device",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::NONE).effect(&Effect::Dig {
                player: Players::You,
                library: None,
                look: Amount::Fixed(1),
                take: Taken::ChooseRevealed(&REVEALED_TOP_OFFER),
                top: 0,
                top_optional: false,
                rest: LibraryRest::Hand,
            }),
            Ability::activated(Cost::NONE).effect(&Effect::Search {
                player: Players::You,
                filter: Filter::All(&[
                    Filter::Supertypes(Supertypes::BASIC),
                    Filter::Types(Types::LAND),
                ]),
                count: Amount::Fixed(1),
                found: Found::MayEnterTappedIfElseHand(&CONTROLS_WASTES),
            }),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static TEST_AURA: CardDef = CardDef {
    name: "Test Aura",
    shape: Shape::Single,
    faces: &[Face::EMPTY
        .cost(ManaCost::new(1, [1, 0, 0, 0, 0, 0]))
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[Ability::spell().target(&TargetSpec::creature())])],
    tokens: &[],
};

static TEST_WASTES: CardDef = CardDef {
    name: "Wastes",
    shape: Shape::Single,
    faces: &[Face::EMPTY.types(Types::LAND).supertypes(Supertypes::BASIC)],
    tokens: &[],
};

static TEST_BASIC: CardDef = CardDef {
    name: "Test Forest",
    shape: Shape::Single,
    faces: &[Face::EMPTY.types(Types::LAND).supertypes(Supertypes::BASIC)],
    tokens: &[],
};

static MAY_ENTER_CARDS: CardTable = CardTable::new(&[
    &MAY_ENTER_DEVICE,
    &TEST_AURA,
    &TEST_WASTES,
    &TEST_BASIC,
    &LAND,
]);
const WASTES_ONLY_DECK: &Decklist = &[
    (1, "Test May Enter Device"),
    (3, "Wastes"),
    (20, "Test Land"),
];
const MAY_ENTER_DECK: &Decklist = &[
    (1, "Test May Enter Device"),
    (1, "Test Aura"),
    (1, "Wastes"),
    (3, "Test Forest"),
    (20, "Test Land"),
];

#[test]
fn may_enter_matching_else_hand_puts_unattachable_aura_into_hand() {
    let mut game = Game::with(&MAY_ENTER_CARDS, MAY_ENTER_DECK, Profile::EXACT);
    let device = game.give(game.me, MAY_ENTER_DEVICE.name, Zone::Battlefield);
    let aura = game.on_top(game.me, TEST_AURA.name);
    game.x = Scratch::recording();

    activate(&mut game, device, 0);
    assert_eq!(game.current().prompt.purpose, Purpose::May);
    game.pick(Opt::Yes);
    finish(&mut game);

    assert!(hand(&game).contains(aura));
    assert!(!battlefield(&game).contains(aura));
    assert!(!game.s.in_zone(Zone::Library).contains(aura));
}

#[test]
fn may_enter_tapped_if_else_hand_shuffles_once_and_checks_before_entry() {
    // Without Wastes already on the battlefield, finding Wastes goes straight to hand
    // (no battlefield offer) and shuffles once.
    let mut game = Game::with(&MAY_ENTER_CARDS, WASTES_ONLY_DECK, Profile::EXACT);
    let device = game.give(game.me, MAY_ENTER_DEVICE.name, Zone::Battlefield);
    game.x = Scratch::recording();

    activate(&mut game, device, 1);
    let wastes = pick_any_object(&mut game);
    assert_eq!(
        game.current().kind,
        DecisionKind::Priority,
        "searching for Wastes alone must not offer battlefield entry"
    );
    assert!(hand(&game).contains(wastes));
    let shuffles = game
        .x
        .events
        .drain()
        .filter(|event| *event == Event::LibraryShuffled { player: game.me })
        .count();
    assert_eq!(shuffles, 1);

    // With Wastes on the battlefield, finding a basic land and accepting enters tapped
    // and shuffles once.
    let mut game = Game::with(&MAY_ENTER_CARDS, MAY_ENTER_DECK, Profile::EXACT);
    let device = game.give(game.me, MAY_ENTER_DEVICE.name, Zone::Battlefield);
    game.give(game.me, TEST_WASTES.name, Zone::Battlefield);
    game.x = Scratch::recording();

    activate(&mut game, device, 1);
    let land = pick_any_object(&mut game);
    assert_eq!(game.current().prompt.purpose, Purpose::May);
    game.pick(Opt::Yes);
    finish(&mut game);

    assert!(battlefield(&game).contains(land));
    assert!(game.s.object(land).is_tapped());
    let shuffles = game
        .x
        .events
        .drain()
        .filter(|event| *event == Event::LibraryShuffled { player: game.me })
        .count();
    assert_eq!(shuffles, 1);

    // Failing to find still shuffles exactly once.
    let mut game = Game::with(&MAY_ENTER_CARDS, MAY_ENTER_DECK, Profile::EXACT);
    let device = game.give(game.me, MAY_ENTER_DEVICE.name, Zone::Battlefield);
    game.give(game.me, TEST_WASTES.name, Zone::Battlefield);
    game.x = Scratch::recording();

    activate(&mut game, device, 1);
    game.pick(Opt::Done);
    finish(&mut game);

    let shuffles = game
        .x
        .events
        .drain()
        .filter(|event| *event == Event::LibraryShuffled { player: game.me })
        .count();
    assert_eq!(shuffles, 1);
}
