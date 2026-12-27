//! 4- and 5-branch [`Found::OneOfEach`] library searches (CR 701.23a-b): finding zero or fewer
//! cards than branches, and multicolored/dual-land cards each filling at most one branch.

use std::collections::BTreeMap;

use vellum_card::SubtypeWords;
use vellum_card::definition::Shape;
use vellum_card::effect::build::you;
use vellum_card::{
    Ability, Amount, CardDef, Colors, Cost, Effect, Face, Filter, Found, PutTo, Subtype, Subtypes,
    Types,
};

use super::LAND;
use crate::facade::ids::Seat;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{CardTable, Choice, Decklist, Opt, Profile, Scratch};

const fn card_of(name: &'static str, faces: &'static [Face]) -> CardDef {
    CardDef {
        name,
        shape: Shape::Single,
        faces,
        tokens: &[],
    }
}

const fn colored(colors: Colors) -> [Face; 1] {
    [Face {
        types: Types::INSTANT,
        colors,
        ..Face::EMPTY
    }]
}

const fn land_of(subtypes: Subtypes) -> [Face; 1] {
    [Face {
        types: Types::LAND,
        subtypes: SubtypeWords::new(subtypes),
        ..Face::EMPTY
    }]
}

static WHITE_CARD: CardDef = card_of("Test White", &colored(Colors::WHITE));
static BLUE_CARD: CardDef = card_of("Test Blue", &colored(Colors::BLUE));
static BLACK_CARD: CardDef = card_of("Test Black", &colored(Colors::BLACK));
static RED_CARD: CardDef = card_of("Test Red", &colored(Colors::RED));
static GREEN_CARD: CardDef = card_of("Test Green", &colored(Colors::GREEN));
static UW_CARD: CardDef = card_of("Test Azorius", &colored(Colors::WHITE.union(Colors::BLUE)));

static PLAINS: CardDef = card_of("Test Plains", &land_of(Subtypes::of(&[Subtype::Plains])));
static ISLAND: CardDef = card_of("Test Island", &land_of(Subtypes::of(&[Subtype::Island])));
static SWAMP: CardDef = card_of("Test Swamp", &land_of(Subtypes::of(&[Subtype::Swamp])));
static MOUNTAIN: CardDef = card_of(
    "Test Mountain",
    &land_of(Subtypes::of(&[Subtype::Mountain])),
);
static DUAL_UW: CardDef = card_of(
    "Test Tundra",
    &land_of(Subtypes::of(&[Subtype::Plains, Subtype::Island])),
);

static FIVE_COLOR_SEARCH: Effect = Effect::Search {
    player: you(),
    filter: Filter::AnyOf(&[
        Filter::Colors(Colors::WHITE),
        Filter::Colors(Colors::BLUE),
        Filter::Colors(Colors::BLACK),
        Filter::Colors(Colors::RED),
        Filter::Colors(Colors::GREEN),
    ]),
    count: Amount::Fixed(5),
    found: Found::OneOfEach(PutTo::Hand { reveal: true }),
};
static FOUR_LAND_SEARCH: Effect = Effect::Search {
    player: you(),
    filter: Filter::AnyOf(&[
        Filter::Subtype(Subtype::Plains),
        Filter::Subtype(Subtype::Island),
        Filter::Subtype(Subtype::Swamp),
        Filter::Subtype(Subtype::Mountain),
    ]),
    count: Amount::Fixed(4),
    found: Found::OneOfEach(PutTo::Hand { reveal: true }),
};

static FIVE_ABILITY: Ability = Ability::activated(Cost::NONE).effect(&FIVE_COLOR_SEARCH);
static FOUR_ABILITY: Ability = Ability::activated(Cost::NONE).effect(&FOUR_LAND_SEARCH);

static DEVICE: CardDef = CardDef {
    name: "Test OneOfEach Device",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::NONE).effect(&FIVE_COLOR_SEARCH),
            Ability::activated(Cost::NONE).effect(&FOUR_LAND_SEARCH),
        ],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &DEVICE,
    &WHITE_CARD,
    &BLUE_CARD,
    &BLACK_CARD,
    &RED_CARD,
    &GREEN_CARD,
    &UW_CARD,
    &PLAINS,
    &ISLAND,
    &SWAMP,
    &MOUNTAIN,
    &DUAL_UW,
]);

fn resolve_with_library<F>(
    p0_deck: &Decklist,
    ability: &'static Ability,
    mut choose: F,
) -> (Vec<&'static str>, Vec<&'static str>)
where
    F: FnMut(&[(&'static str, Choice)], Option<Choice>) -> Choice,
{
    let p1_deck: &Decklist = &[(1, DEVICE.name)];
    let table = crate::facade::GameTable::new(
        vellum_kernel::format::Format::CONSTRUCTED,
        &CARDS,
        [p0_deck, p1_deck],
    )
    .unwrap();
    let mut state =
        crate::facade::State::<crate::facade::Large>::deal(&table, 1, Profile::EXACT).unwrap();
    let player = Seat::P0;
    let mut scratch = Scratch::<crate::facade::Large>::recording();

    let device_card = state.copiable(state.library(Seat::P1)[0]).record(&table).0;
    let source_slot = state
        .board()
        .place_token(player, device_card, vellum_card::FaceIx::FRONT, &[])
        .unwrap();
    let source = state.object_ref(source_slot);

    let names: BTreeMap<_, _> = state
        .library(player)
        .iter()
        .map(|&slot| (slot, state.card_def(&table, slot).unwrap().name))
        .collect();

    super::effects::resolve_large(&table, &mut state, &mut scratch, source, ability, |d| {
        let mut offered = Vec::new();
        let mut done = None;
        for i in 0..d.len() {
            let c = Choice(u16::try_from(i).unwrap());
            match d.candidates.option(c) {
                Some(Opt::Object(slot)) => offered.push((names[&slot], c)),
                Some(Opt::Done) => done = Some(c),
                _ => {}
            }
        }
        Some(choose(&offered, done))
    });

    let hand: Vec<_> = crate::fixture_slots(state.zone(ZoneKey::Of(player, Zone::Hand)))
        .map(|slot| state.card_def(&table, slot).unwrap().name)
        .collect();
    let lib: Vec<_> = state
        .library(player)
        .iter()
        .map(|&slot| state.card_def(&table, slot).unwrap().name)
        .collect();
    (hand, lib)
}

#[test]
fn five_and_four_branch_searches_allow_zero_and_partial_finds() {
    let color_deck: &Decklist = &[
        (1, WHITE_CARD.name),
        (1, BLUE_CARD.name),
        (1, BLACK_CARD.name),
        (1, RED_CARD.name),
        (1, GREEN_CARD.name),
    ];
    let land_deck: &Decklist = &[
        (1, PLAINS.name),
        (1, ISLAND.name),
        (1, SWAMP.name),
        (1, MOUNTAIN.name),
    ];

    for (deck, ability, total) in [
        (color_deck, &FIVE_ABILITY, 5),
        (land_deck, &FOUR_ABILITY, 4),
    ] {
        // Choosing Done immediately finds 0 cards (CR 701.23b).
        let (hand, lib) = resolve_with_library(deck, ability, |_offered, done| {
            done.expect("Done must be offered on first pick")
        });
        assert!(hand.is_empty());
        assert_eq!(lib.len(), total);

        // Picking only 2 cards and stopping is legal (CR 701.23b).
        let mut picks = 0;
        let (hand, lib) = resolve_with_library(deck, ability, |offered, done| {
            if picks < 2 {
                picks += 1;
                offered[0].1
            } else {
                done.expect("Done must be offered on partial pick")
            }
        });
        assert_eq!(hand.len(), 2);
        assert_eq!(lib.len(), total - 2);
    }
}

#[test]
fn five_branch_search_multicolored_fills_one_branch_each() {
    // Two white-blue cards can fill both the white and blue branches.
    let deck: &Decklist = &[(2, UW_CARD.name), (1, WHITE_CARD.name)];
    let mut step = 0;
    let (hand, lib) = resolve_with_library(deck, &FIVE_ABILITY, |offered, done| {
        step += 1;
        match step {
            1 => {
                // Pick the first white-blue card.
                offered
                    .iter()
                    .find(|(name, _)| *name == UW_CARD.name)
                    .unwrap()
                    .1
            }
            2 => {
                // Both the second white-blue card and the mono-white card remain legal.
                assert!(offered.iter().any(|(name, _)| *name == UW_CARD.name));
                assert!(offered.iter().any(|(name, _)| *name == WHITE_CARD.name));
                offered
                    .iter()
                    .find(|(name, _)| *name == WHITE_CARD.name)
                    .unwrap()
                    .1
            }
            _ => panic!("unexpected third prompt with no valid card left: {offered:?} {done:?}"),
        }
    });
    // Now white is filled by WHITE_CARD and blue by UW_CARD; the second UW_CARD has no branch
    // left so the search finishes automatically after 2 picks.
    assert_eq!(hand.len(), 2);
    assert_eq!(lib, vec![UW_CARD.name]);

    // A single white-blue card alone can only satisfy one branch, never both.
    let single: &Decklist = &[(1, UW_CARD.name)];
    let (hand, lib) = resolve_with_library(single, &FIVE_ABILITY, |offered, _done| {
        assert_eq!(offered.len(), 1);
        offered[0].1
    });
    assert_eq!(hand, vec![UW_CARD.name]);
    assert!(lib.is_empty());
}

#[test]
fn four_branch_search_dual_land_fills_one_branch_each() {
    // Tundra (Plains Island) + Plains + Island: picking Plains and Island blocks Tundra.
    let deck: &Decklist = &[
        (1, DUAL_UW.name),
        (1, PLAINS.name),
        (1, ISLAND.name),
        (1, SWAMP.name),
        (1, MOUNTAIN.name),
    ];
    let mut step = 0;
    let (hand, lib) = resolve_with_library(deck, &FOUR_ABILITY, |offered, _done| {
        step += 1;
        match step {
            1 => offered.iter().find(|(n, _)| *n == PLAINS.name).unwrap().1,
            2 => {
                // Tundra is still legal because it can fill the Island branch.
                assert!(offered.iter().any(|(n, _)| *n == DUAL_UW.name));
                offered.iter().find(|(n, _)| *n == ISLAND.name).unwrap().1
            }
            3 => {
                // With Plains and Island filled, Tundra is no longer legal.
                assert!(!offered.iter().any(|(n, _)| *n == DUAL_UW.name));
                offered.iter().find(|(n, _)| *n == SWAMP.name).unwrap().1
            }
            4 => {
                assert!(!offered.iter().any(|(n, _)| *n == DUAL_UW.name));
                offered.iter().find(|(n, _)| *n == MOUNTAIN.name).unwrap().1
            }
            _ => panic!("unexpected prompt {step}"),
        }
    });
    assert_eq!(hand.len(), 4);
    assert_eq!(lib, vec![DUAL_UW.name]);

    // A single dual land alone cannot fill both Plains and Island.
    let single: &Decklist = &[(1, DUAL_UW.name)];
    let (hand, lib) = resolve_with_library(single, &FOUR_ABILITY, |offered, _done| {
        assert_eq!(offered.len(), 1);
        offered[0].1
    });
    assert_eq!(hand, vec![DUAL_UW.name]);
    assert!(lib.is_empty());
}
