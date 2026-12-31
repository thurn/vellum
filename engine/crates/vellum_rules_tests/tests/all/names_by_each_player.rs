//! "Each player chooses a card name. Then each player reveals the top card of their library. If
//! the card a player revealed has the name they chose, that player puts it into their hand. If it
//! doesn't, that player puts it on the bottom of their library." The names are chosen in turn
//! order from the active player ([CR 101.4]): "the active player (the player whose turn it is)
//! makes any choices required, then the next player in turn order".
//!
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014

use vellum_card::definition::Shape;
use vellum_card::effect::build::{
    choose_value, put_into_library, return_to_hand, reveal, sequence, top_of_library,
};
use vellum_card::{
    Ability, CardDef, ChosenKind, Cost, Face, LibraryPosition, Objects, Players, Types,
};
use vellum_kernel::chosen::ChosenValue;

use super::LAND;
use super::target_chosen_by_another::{Pod, Slot};
use crate::facade::ids::Seat;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, Decision, DecisionKind, Decklist, Large, Opt};

const SPELL: Face = Face {
    types: Types::SORCERY,
    has_mana_cost: true,
    ..Face::EMPTY
};

/// "{0}: [the effect of the module comment]".
static RIDDLER: CardDef = vellum_card::card(
    "Test Riddler",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[Ability::activated(Cost::NONE).effect(&sequence(&[
            choose_value(Players::EachPlayer, ChosenKind::CardName),
            reveal(top_of_library(&Players::EachPlayer, 1)),
            return_to_hand(Objects::RevealedAsNamed),
            put_into_library(
                Objects::RevealedBy(&Players::EachPlayer),
                LibraryPosition::Bottom,
            ),
        ]))],
        ..Face::EMPTY
    }],
);
static ALPHA: CardDef = vellum_card::card("Test Alpha", &[SPELL]);
static BETA: CardDef = vellum_card::card("Test Beta", &[SPELL]);
static SPLIT: CardDef = CardDef {
    name: "Test Left // Test Right",
    shape: Shape::Split { fuse: false },
    faces: &[
        Face {
            name: "Test Left",
            ..SPELL
        },
        Face {
            name: "Test Right",
            ..SPELL
        },
    ],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &RIDDLER, &ALPHA, &BETA, &SPLIT]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (4, RIDDLER.name),
    (4, ALPHA.name),
    (4, BETA.name),
    (4, SPLIT.name),
];

/// Puts a card named `name` on top of `player`'s library.
fn on_top(g: &mut Pod, player: Seat, name: &str) -> Slot {
    let cards =
        g.s.zone(ZoneKey::Of(player, Zone::Library)) | g.s.zone(ZoneKey::Of(player, Zone::Hand));
    let slot = (crate::fixture_slots(cards))
        .find(|&slot| g.s.definition_name(&g.t, slot) == name)
        .expect("a card of that name");
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        slot,
        Zone::Library,
        Place::Top,
    )
    .unwrap();
    slot
}

/// Answers the open question, which asks `player` for a card name, with `name`.
fn name(g: &mut Pod, player: Seat, name: &str) {
    let d: Decision<Large> = g.settle();
    assert_eq!(d.player, player, "{d:?}");
    assert_ne!(d.kind, DecisionKind::Priority, "{d:?}");
    let i = (0..d.len() as u16)
        .find(|&i| {
            let Some(Opt::Number(n)) = d.candidates.option(Choice(i)) else {
                return false;
            };
            ChosenValue::<Large>::of_number(ChosenKind::CardName, u16::try_from(n).unwrap())
                .and_then(|value| value.card_name(&g.t))
                == Some(name)
        })
        .unwrap_or_else(|| panic!("{name} is not offered"));
    g.answer(Choice(i));
}

fn zone(g: &Pod, slot: Slot) -> Zone {
    g.s.object(slot).zone()
}

fn is_bottom(g: &Pod, player: Seat, slot: Slot) -> bool {
    g.s.library_cards_from_bottom(player).next() == Some(slot)
}

#[test]
fn each_player_compares_the_card_they_revealed_with_the_name_they_chose() {
    let mut g = Pod::of(&CARDS, DECK, 3);
    // P1 has the ability in P0's turn, and the active player still chooses first.
    let riddler = g.put(Seat::P1, RIDDLER.name);
    let alpha = on_top(&mut g, Seat::P0, ALPHA.name);
    let beta = on_top(&mut g, Seat::P1, BETA.name);
    let third = on_top(&mut g, Seat::P2, BETA.name);
    g.activate(riddler);
    name(&mut g, Seat::P0, ALPHA.name);
    // P1 names the card P0 is about to reveal, which is not the card P1 reveals.
    name(&mut g, Seat::P1, ALPHA.name);
    name(&mut g, Seat::P2, BETA.name);
    g.settle();
    assert_eq!(zone(&g, alpha), Zone::Hand);
    assert_eq!(zone(&g, third), Zone::Hand);
    assert_eq!(zone(&g, beta), Zone::Library);
    assert!(is_bottom(&g, Seat::P1, beta));
}

#[test]
fn a_player_with_no_library_still_names_a_card_and_reveals_none() {
    let mut g = Pod::of(&CARDS, DECK, 2);
    let riddler = g.put(Seat::P0, RIDDLER.name);
    let library = g.s.zone(ZoneKey::Of(Seat::P0, Zone::Library));
    for slot in crate::fixture_slots(library) {
        g.s.board().place(slot, Zone::Exile).unwrap();
    }
    g.refresh();
    let alpha = on_top(&mut g, Seat::P1, ALPHA.name);
    let hand = g.s.zone(ZoneKey::Of(Seat::P0, Zone::Hand)).count();
    g.activate(riddler);
    name(&mut g, Seat::P0, ALPHA.name);
    name(&mut g, Seat::P1, BETA.name);
    g.settle();
    assert_eq!(g.s.zone(ZoneKey::Of(Seat::P0, Zone::Hand)).count(), hand);
    assert!(is_bottom(&g, Seat::P1, alpha));
}

/// CR 709.4a: a split card has both names, and either one is the card's.
#[test]
fn either_name_of_a_split_card_matches() {
    for half in ["Test Left", "Test Right"] {
        let mut g = Pod::of(&CARDS, DECK, 2);
        let riddler = g.put(Seat::P0, RIDDLER.name);
        let split = on_top(&mut g, Seat::P0, SPLIT.name);
        let alpha = on_top(&mut g, Seat::P1, ALPHA.name);
        g.activate(riddler);
        name(&mut g, Seat::P0, half);
        name(&mut g, Seat::P1, half);
        g.settle();
        assert_eq!(zone(&g, split), Zone::Hand, "{half}");
        assert!(is_bottom(&g, Seat::P1, alpha), "{half}");
    }
}
