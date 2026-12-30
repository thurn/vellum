//! Where cards a player looked at, revealed or found go ([`PutTo`]): a look that puts chosen
//! creatures onto the battlefield, as Collected Company does, a reveal that puts the card it
//! found into the hand and the rest into the graveyard, as Hermit Druid does, and a search
//! that splits two lands between the battlefield and the hand, as Cultivate does. The cards
//! here are test-only stand-ins shaped like those.

use crate::SHARED_ZONES_FORMAT;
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
            // "Search your library for up to two land cards, reveal those cards, put one onto
            // the battlefield tapped and the other into your hand, then shuffle."
            Ability::activated(Cost::NONE).effect(&Effect::Search {
                player: Players::You,
                filter: Filter::Types(Types::LAND),
                count: Amount::Fixed(2),
                found: Found::Split {
                    first: PutTo::Battlefield { tapped: true },
                    rest: PutTo::Hand { reveal: true },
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
fn a_split_search_that_reveals_shows_every_card_found_before_dividing_them() {
    let (mut game, device, _) = game();
    let dual = game.on_top(game.me, DUAL.name);
    activate(&mut game, device, 4);
    game.pick(Opt::Object(dual));
    let land = pick_any_object(&mut game);
    assert_eq!(game.current().prompt.purpose, Purpose::Choose);
    let shown: Vec<Slot> = game
        .x
        .events
        .drain()
        .filter_map(|event| match event {
            Event::Reveal { slot, .. } => Some(slot),
            _ => None,
        })
        .collect();
    assert_eq!(shown.len(), 2);
    assert!(shown.contains(&dual) && shown.contains(&land));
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

static CHOOSE_ALLIES_TOP: Choose = Choose {
    count: 4,
    up_to: true,
    filter: Filter::Subtype(Subtype::Ally),
    to: PutTo::RevealOnTop,
    different: None,
};

static REVEAL_TOP_DEVICE: CardDef = CardDef {
    name: "Test Reveal Top Device",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::NONE).effect(&Effect::May {
            player: Players::You,
            effect: &Effect::Dig {
                player: Players::You,
                library: None,
                look: Amount::Fixed(4),
                take: Taken::Choose(&CHOOSE_ALLIES_TOP),
                top: 0,
                top_optional: false,
                rest: LibraryRest::Bottom(LibraryOrder::Any),
            },
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static ALLY_ALPHA: CardDef = CardDef {
    name: "Ally Alpha",
    shape: Shape::Single,
    faces: &[Face::EMPTY
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[Subtype::Ally]))
        .power_toughness(1, 1)],
    tokens: &[],
};

static ALLY_BETA: CardDef = CardDef {
    name: "Ally Beta",
    shape: Shape::Single,
    faces: &[Face::EMPTY
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[Subtype::Ally]))
        .power_toughness(2, 2)],
    tokens: &[],
};

static NON_ALLY_A: CardDef = CardDef {
    name: "Non Ally A",
    shape: Shape::Single,
    faces: &[Face::EMPTY.types(Types::LAND)],
    tokens: &[],
};

static NON_ALLY_B: CardDef = CardDef {
    name: "Non Ally B",
    shape: Shape::Single,
    faces: &[Face::EMPTY.types(Types::CREATURE).power_toughness(1, 1)],
    tokens: &[],
};

static REVEAL_TOP_CARDS: CardTable = CardTable::new(&[
    &REVEAL_TOP_DEVICE,
    &ALLY_ALPHA,
    &ALLY_BETA,
    &NON_ALLY_A,
    &NON_ALLY_B,
    &LAND,
]);

fn top_slots(game: &Game) -> Vec<Slot> {
    game.s.library_cards_from_top(game.me).collect()
}

fn put_library_order(game: &mut Game, names: &[&str]) -> Vec<Slot> {
    let mut slots = Vec::with_capacity(names.len());
    for name in names.iter().rev() {
        let slot = game.on_top(game.me, name);
        slots.push(slot);
    }
    slots.reverse();
    slots
}

const REVEAL_TOP_DECK: &Decklist = &[
    (1, "Test Reveal Top Device"),
    (1, "Ally Alpha"),
    (1, "Ally Beta"),
    (1, "Non Ally A"),
    (1, "Non Ally B"),
    (20, "Test Land"),
];

#[test]
fn reveal_on_top_declining_changes_nothing_and_hides_cards() {
    let mut game = Game::with(&REVEAL_TOP_CARDS, REVEAL_TOP_DECK, Profile::EXACT);
    let device = game.give(game.me, REVEAL_TOP_DEVICE.name, Zone::Battlefield);
    let before = top_slots(&game);
    let top = before[0];

    activate(&mut game, device, 0);
    assert_eq!(game.current().prompt.purpose, Purpose::May);
    assert!(!game.s.knows(game.me, top));
    assert!(!game.s.knows(game.them, top));
    game.pick(Opt::No);
    finish(&mut game);

    assert_eq!(top_slots(&game), before);
    assert!(!game.s.knows(game.me, top));
    assert!(!game.s.knows(game.them, top));
}

#[test]
fn reveal_on_top_two_matches_reveals_only_selected_and_orders_both_piles() {
    let mut game = Game::with(&REVEAL_TOP_CARDS, REVEAL_TOP_DECK, Profile::EXACT);
    let device = game.give(game.me, REVEAL_TOP_DEVICE.name, Zone::Battlefield);
    let inserted = put_library_order(
        &mut game,
        &[
            ALLY_ALPHA.name,
            NON_ALLY_A.name,
            ALLY_BETA.name,
            NON_ALLY_B.name,
        ],
    );
    let [alpha, land_a, beta, land_b] = inserted[..] else {
        unreachable!();
    };
    let lib_len = top_slots(&game).len();
    game.x = Scratch::recording();

    activate(&mut game, device, 0);
    assert_eq!(game.current().prompt.purpose, Purpose::May);
    game.pick(Opt::Yes);

    // Choose both Allies.
    assert_eq!(game.current().prompt.purpose, Purpose::Look);
    game.pick(Opt::Object(alpha));
    game.pick(Opt::Object(beta));

    // Only selected Allies are revealed; unchosen cards stay hidden from opponent.
    assert!(game.s.knows(game.them, alpha));
    assert!(game.s.knows(game.them, beta));
    assert!(!game.s.knows(game.them, land_a));
    assert!(!game.s.knows(game.them, land_b));

    // Order selected Allies on top: put Beta above Alpha.
    let top_prompt = game.current().prompt;
    assert_eq!(top_prompt.purpose, Purpose::Arrange);
    assert_eq!(top_prompt.part, vellum_card::Part::First);
    assert_eq!(
        top_prompt.places,
        [
            vellum_card::prompt::Place::Top,
            vellum_card::prompt::Place::Bottom
        ]
    );
    game.pick_object(beta);

    // Order remaining two non-Allies on bottom: land_b then land_a (land_a ends on very bottom).
    let bottom_prompt = game.current().prompt;
    assert_eq!(bottom_prompt.purpose, Purpose::Arrange);
    assert_eq!(bottom_prompt.part, vellum_card::Part::Second);
    assert_eq!(
        bottom_prompt.places,
        [
            vellum_card::prompt::Place::Top,
            vellum_card::prompt::Place::Bottom
        ]
    );
    game.pick_object(land_b);
    finish(&mut game);

    let after = top_slots(&game);
    assert_eq!(after.len(), lib_len);
    assert_eq!(after[0], beta);
    assert_eq!(after[1], alpha);
    assert_eq!(after[after.len() - 2], land_b);
    assert_eq!(after[after.len() - 1], land_a);
    // CR 401.4: after ordering 2+ revealed cards privately, opponents forget which slot holds
    // which card.
    assert!(!game.s.knows(game.them, alpha));
    assert!(!game.s.knows(game.them, beta));
    let shuffles = game
        .x
        .events
        .drain()
        .filter(|event| *event == Event::LibraryShuffled { player: game.me })
        .count();
    assert_eq!(shuffles, 0);
}

#[test]
fn reveal_on_top_no_hits_reveals_nothing_and_orders_bottom() {
    let mut game = Game::with(&REVEAL_TOP_CARDS, REVEAL_TOP_DECK, Profile::EXACT);
    let device = game.give(game.me, REVEAL_TOP_DEVICE.name, Zone::Battlefield);
    // Keep only the two non-Allies so the bottom order is exact and unambiguous.
    let non_ally_a = game
        .s
        .library_cards_from_top(game.me)
        .find(|&s| game.s.definition_name(&game.t, s) == NON_ALLY_A.name)
        .unwrap();
    let non_ally_b = game
        .s
        .library_cards_from_top(game.me)
        .find(|&s| game.s.definition_name(&game.t, s) == NON_ALLY_B.name)
        .unwrap();
    for slot in top_slots(&game) {
        if slot != non_ally_a && slot != non_ally_b {
            game.s
                .move_object(&mut Sink::off(), slot, Zone::Exile, Place::Top)
                .unwrap();
        }
    }
    let (land_a, land_b) = (non_ally_a, non_ally_b);
    activate(&mut game, device, 0);
    game.pick(Opt::Yes);
    // No hits: goes straight to arranging the bottom cards.
    assert_eq!(game.current().prompt.purpose, Purpose::Arrange);
    assert!(!game.s.knows(game.them, land_a));
    assert!(!game.s.knows(game.them, land_b));
    game.pick_object(land_b);
    finish(&mut game);

    let after = top_slots(&game);
    assert_eq!(after[after.len() - 2], land_b);
    assert_eq!(after[after.len() - 1], land_a);
}

#[test]
fn reveal_on_top_fewer_cards_than_requested_and_trivial_orders_skipped() {
    let mut game = Game::with(&REVEAL_TOP_CARDS, REVEAL_TOP_DECK, Profile::EXACT);
    let device = game.give(game.me, REVEAL_TOP_DEVICE.name, Zone::Battlefield);
    let ally = game
        .s
        .library_cards_from_top(game.me)
        .find(|&s| game.s.definition_name(&game.t, s) == ALLY_ALPHA.name)
        .unwrap();
    let non_ally = game
        .s
        .library_cards_from_top(game.me)
        .find(|&s| game.s.definition_name(&game.t, s) == NON_ALLY_A.name)
        .unwrap();
    // Remove all existing cards from library so only 2 cards remain.
    for slot in top_slots(&game) {
        game.s
            .move_object(&mut Sink::off(), slot, Zone::Exile, Place::Top)
            .unwrap();
    }
    game.s
        .move_object(&mut Sink::off(), non_ally, Zone::Library, Place::Top)
        .unwrap();
    game.s
        .move_object(&mut Sink::off(), ally, Zone::Library, Place::Top)
        .unwrap();
    // Moving cards through Exile during setup made them public; reset knowledge before digging.
    game.s.forget(game.them, non_ally);
    game.s.forget(game.them, ally);
    let (alpha, land_a) = (ally, non_ally);

    activate(&mut game, device, 0);
    game.pick(Opt::Yes);
    game.pick(Opt::Object(alpha));
    // 1 card on top and 1 card on bottom: both trivial orders are skipped.
    finish(&mut game);

    assert!(game.s.knows(game.them, alpha));
    assert!(!game.s.knows(game.them, land_a));
    assert_eq!(top_slots(&game), vec![alpha, land_a]);
}

#[test]
fn reveal_on_top_empty_library_does_nothing() {
    let mut game = Game::with(&REVEAL_TOP_CARDS, REVEAL_TOP_DECK, Profile::EXACT);
    let device = game.give(game.me, REVEAL_TOP_DEVICE.name, Zone::Battlefield);
    for slot in top_slots(&game) {
        game.s
            .move_object(&mut Sink::off(), slot, Zone::Exile, Place::Top)
            .unwrap();
    }

    activate(&mut game, device, 0);
    assert_eq!(game.current().prompt.purpose, Purpose::May);
    game.pick(Opt::Yes);
    finish(&mut game);

    assert!(top_slots(&game).is_empty());
}

static CHOOSE_ONE_BASIC_TOP: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::All(&[
        Filter::Supertypes(Supertypes::BASIC),
        Filter::Types(Types::LAND),
    ]),
    to: PutTo::RevealOnTop,
    different: None,
};

static REVEAL_BASIC_DEVICE: CardDef = CardDef {
    name: "Test Reveal Basic Device",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::NONE).effect(&Effect::May {
            player: Players::You,
            effect: &Effect::Dig {
                player: Players::You,
                library: None,
                look: Amount::Fixed(5),
                take: Taken::Choose(&CHOOSE_ONE_BASIC_TOP),
                top: 0,
                top_optional: false,
                rest: LibraryRest::Bottom(LibraryOrder::Any),
            },
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static BASIC_FOREST: CardDef = CardDef {
    name: "Test Basic Forest",
    shape: Shape::Single,
    faces: &[Face::EMPTY
        .types(Types::LAND)
        .supertypes(Supertypes::BASIC)
        .subtypes(Subtypes::of(&[Subtype::Forest]))],
    tokens: &[],
};

static REVEAL_BASIC_CARDS: CardTable =
    CardTable::new(&[&REVEAL_BASIC_DEVICE, &BASIC_FOREST, &NON_ALLY_A, &LAND]);

#[test]
fn reveal_on_top_single_optional_basic_land_can_be_declined() {
    let deck: &Decklist = &[
        (1, REVEAL_BASIC_DEVICE.name),
        (1, BASIC_FOREST.name),
        (20, LAND.name),
    ];
    let mut game = Game::with(&REVEAL_BASIC_CARDS, deck, Profile::EXACT);
    let device = game.give(game.me, REVEAL_BASIC_DEVICE.name, Zone::Battlefield);
    let forest = game.on_top(game.me, BASIC_FOREST.name);

    activate(&mut game, device, 0);
    game.pick(Opt::Yes);
    // Decline to reveal even though a basic land is present.
    assert_eq!(game.current().prompt.purpose, Purpose::Look);
    assert_eq!(game.current().kind, DecisionKind::YesNo);
    game.pick(Opt::No);
    // Order the bottom cards.
    while game.current().prompt.purpose == Purpose::Arrange {
        game.choose(Choice(0));
    }
    finish(&mut game);

    assert!(!game.s.knows(game.them, forest));
    assert_ne!(top_slots(&game)[0], forest);
}

#[test]
fn reveal_on_top_shared_library_reveals_only_selected() {
    use super::decide;
    use crate::Other as _;
    use crate::facade::{GameTable, Replay, State, apply};

    const SHARED_DECK: &Decklist = &[
        (10, "Test Reveal Top Device"),
        (10, "Ally Alpha"),
        (10, "Non Ally A"),
        (10, "Test Land"),
    ];
    let t = GameTable::new(SHARED_ZONES_FORMAT, &REVEAL_TOP_CARDS, [SHARED_DECK, &[]]).unwrap();
    let mut s = State::new(&t, 7, Profile::EXACT).unwrap();
    let mut sink = Scratch::recording();
    let _ = decide(&t, &mut s);
    apply(&mut s, &t, &mut sink, &mut Replay, Choice(0));
    for _ in 0..2 {
        let d = decide(&t, &mut s);
        let keep = (0..d.len())
            .map(|i| Choice(i as u16))
            .find(|&c| d.candidates.option(c) == Some(Opt::Keep))
            .unwrap();
        apply(&mut s, &t, &mut sink, &mut Replay, keep);
    }
    let me = s.turn().starting_player();
    let them = me.other();
    let find = |s: &State, name: &str| {
        s.library_cards_from_top(me)
            .find(|&slot| s.definition_name(&t, slot) == name)
            .unwrap()
    };
    let to_top = |s: &mut State, slot| {
        let card = s
            .card_in(s.object_ref(slot), vellum_kernel::reference::Library)
            .unwrap();
        s.reorder_library(card, Place::Top).unwrap();
    };
    let device = find(&s, REVEAL_TOP_DEVICE.name);
    // Draw from the shared library first so the card acquires an owner before entering play.
    to_top(&mut s, device);
    let device = s.draw(&mut Sink::off(), me).unwrap().unwrap();
    s.move_object(&mut Sink::off(), device, Zone::Battlefield, Place::Top)
        .unwrap();
    let (non_ally, ally) = (find(&s, NON_ALLY_A.name), find(&s, ALLY_ALPHA.name));
    to_top(&mut s, non_ally);
    to_top(&mut s, ally);
    let d = decide(&t, &mut s);
    let act = (0..d.len())
        .map(|i| Choice(i as u16))
        .find(|&c| matches!(d.candidates.option(c), Some(Opt::Activate { .. })))
        .unwrap();
    apply(&mut s, &t, &mut sink, &mut Replay, act);
    let mut picked_ally = false;
    loop {
        let d = decide(&t, &mut s);
        let choice = match d.kind {
            DecisionKind::Priority | DecisionKind::ChooseObject => Choice(0),
            DecisionKind::YesNo => (0..d.len())
                .map(|i| Choice(i as u16))
                .find(|&c| d.candidates.option(c) == Some(Opt::Yes))
                .unwrap(),
            DecisionKind::ChooseUpTo if d.prompt.purpose == Purpose::Look => {
                let want = if picked_ally {
                    Opt::Done
                } else {
                    picked_ally = true;
                    Opt::Object(ally)
                };
                (0..d.len())
                    .map(|i| Choice(i as u16))
                    .find(|&c| d.candidates.option(c) == Some(want))
                    .unwrap()
            }
            _ => break,
        };
        apply(&mut s, &t, &mut sink, &mut Replay, choice);
        if s.stack().is_empty()
            && s.library_cards_from_top(me).next() == Some(ally)
            && s.knows(them, ally)
        {
            break;
        }
    }
    assert!(s.knows(them, ally));
    assert!(!s.knows(them, non_ally));
}

#[test]
fn malformed_reveal_on_top_is_rejected() {
    static MANDATORY_REVEAL: Choose = Choose {
        count: 1,
        up_to: false,
        filter: Filter::Any,
        to: PutTo::RevealOnTop,
        different: None,
    };
    static MANDATORY: Effect = Effect::Dig {
        player: Players::You,
        library: None,
        look: Amount::Fixed(4),
        take: Taken::Choose(&MANDATORY_REVEAL),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Bottom(LibraryOrder::Any),
    };
    static WRONG_REST: Effect = Effect::Dig {
        player: Players::You,
        library: None,
        look: Amount::Fixed(4),
        take: Taken::Choose(&CHOOSE_ALLIES_TOP),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Graveyard,
    };
    static INSIDE_CHOOSE_REVEALED: Effect = Effect::Dig {
        player: Players::You,
        library: None,
        look: Amount::Fixed(4),
        take: Taken::ChooseRevealed(&CHOOSE_ALLIES_TOP),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Bottom(LibraryOrder::Any),
    };
    static MANDATORY_ABILITIES: [Ability; 1] = [Ability::activated(Cost::NONE).effect(&MANDATORY)];
    static MANDATORY_FACES: [Face; 1] = [Face {
        types: Types::ARTIFACT,
        abilities: &MANDATORY_ABILITIES,
        has_mana_cost: true,
        ..Face::EMPTY
    }];
    static MANDATORY_DEF: CardDef = CardDef {
        name: "Malformed Reveal Mandatory",
        shape: Shape::Single,
        faces: &MANDATORY_FACES,
        tokens: &[],
    };
    static WRONG_REST_ABILITIES: [Ability; 1] =
        [Ability::activated(Cost::NONE).effect(&WRONG_REST)];
    static WRONG_REST_FACES: [Face; 1] = [Face {
        types: Types::ARTIFACT,
        abilities: &WRONG_REST_ABILITIES,
        has_mana_cost: true,
        ..Face::EMPTY
    }];
    static WRONG_REST_DEF: CardDef = CardDef {
        name: "Malformed Reveal Rest",
        shape: Shape::Single,
        faces: &WRONG_REST_FACES,
        tokens: &[],
    };
    static CHOSEN_REV_ABILITIES: [Ability; 1] =
        [Ability::activated(Cost::NONE).effect(&INSIDE_CHOOSE_REVEALED)];
    static CHOSEN_REV_FACES: [Face; 1] = [Face {
        types: Types::ARTIFACT,
        abilities: &CHOSEN_REV_ABILITIES,
        has_mana_cost: true,
        ..Face::EMPTY
    }];
    static CHOSEN_REV_DEF: CardDef = CardDef {
        name: "Malformed Reveal ChooseRevealed",
        shape: Shape::Single,
        faces: &CHOSEN_REV_FACES,
        tokens: &[],
    };
    assert!(MANDATORY_DEF.check().is_err());
    assert!(WRONG_REST_DEF.check().is_err());
    assert!(CHOSEN_REV_DEF.check().is_err());
}
