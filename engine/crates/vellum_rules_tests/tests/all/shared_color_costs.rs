//! "Reveal two cards from your hand that share a color"
//! ([`vellum_card::CostPart::reveal_sharing_color`]): when it can be paid, what each pick is
//! offered, and that the revealed cards stay in the hand. One color must be common to all of
//! the cards ([CR 105.2]).
//!
//! [CR 105.2]: https://yawgatog.com/resources/magic-rules/#R1052

use vellum_card::definition::card;
use vellum_card::effect::build::{draw, you};
use vellum_card::{
    Ability, CardDef, Colors, Cost, CostPart, Face, Filter, ObjectAbility, Types, mana,
};

use super::cast::{Game, ISLAND, cast, index_of};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

/// Artifact. "{1}, {T}, Reveal two cards from your hand that share a color: Draw a card."
static FOLIO: CardDef = card(
    "Test Folio",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::of(
            mana("{1}"),
            &[
                CostPart::TAP,
                CostPart::reveal_sharing_color(Filter::Any, 2),
            ],
        ))
        .effect(&draw(you(), 1))],
        ..Face::EMPTY
    }],
);

/// The same with three cards.
static ATLAS: CardDef = card(
    "Test Atlas",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::of(
            mana("{1}"),
            &[
                CostPart::TAP,
                CostPart::reveal_sharing_color(Filter::Any, 3),
            ],
        ))
        .effect(&draw(you(), 1))],
        ..Face::EMPTY
    }],
);

const fn instant(colors: Colors) -> Face {
    Face {
        types: Types::INSTANT,
        colors,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static WHITE: CardDef = card("Test White Card", &[instant(Colors::WHITE)]);
static PALE: CardDef = card("Test Pale Card", &[instant(Colors::WHITE)]);
static BLUE: CardDef = card("Test Blue Card", &[instant(Colors::BLUE)]);
static AZORIUS: CardDef = card(
    "Test White Blue Card",
    &[instant(Colors::WHITE.union(Colors::BLUE))],
);
static DIMIR: CardDef = card(
    "Test Blue Black Card",
    &[instant(Colors::BLUE.union(Colors::BLACK))],
);
static ORZHOV: CardDef = card(
    "Test White Black Card",
    &[instant(Colors::WHITE.union(Colors::BLACK))],
);
static GREEN: CardDef = card("Test Green Card", &[instant(Colors::GREEN)]);
/// A green land creature, as Dryad Arbor is.
static ARBOR: CardDef = card(
    "Test Arbor",
    &[Face {
        types: Types::LAND.union(Types::CREATURE),
        colors: Colors::GREEN,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
);
static ROCK: CardDef = card("Test Rock", &[instant(Colors::NONE)]);
/// A colorless card whose ability costs {W}: white is in its color identity, not its color.
static IDOL: CardDef = card(
    "Test Idol",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::mana(mana("{W}"))).effect(&draw(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &ISLAND, &FOLIO, &ATLAS, &WHITE, &PALE, &BLUE, &AZORIUS, &DIMIR, &ORZHOV, &GREEN, &ARBOR,
    &ROCK, &IDOL,
]);

const DECK: &Decklist = &[
    (20, "Test Island"),
    (2, "Test Folio"),
    (2, "Test Atlas"),
    (4, "Test White Card"),
    (4, "Test Pale Card"),
    (4, "Test Blue Card"),
    (4, "Test White Blue Card"),
    (4, "Test Blue Black Card"),
    (4, "Test White Black Card"),
    (4, "Test Green Card"),
    (4, "Test Arbor"),
    (4, "Test Rock"),
    (4, "Test Idol"),
];

/// A game in which player 1 has `source`, an Island and the cards of `hand`, none of which the
/// opponent has seen.
fn game(source: &CardDef, hand: &[&CardDef]) -> (Game, Opt, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let slot = g.give(g.me, source.name, Zone::Battlefield);
    g.give(g.me, ISLAND.name, Zone::Battlefield);
    let hand = hand
        .iter()
        .map(|def| {
            let card = g.give(g.me, def.name, Zone::Hand);
            g.s.forget(g.them, card);
            card
        })
        .collect();
    let activate = Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    };
    (g, activate, hand)
}

fn can_activate(source: &CardDef, hand: &[&CardDef]) -> bool {
    let (mut g, activate, _) = game(source, hand);
    index_of(&g.current(), activate).is_some()
}

/// Asserts that the open pick offers exactly `cards`.
fn assert_offers(g: &mut Game, cards: &[Slot]) {
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::ChooseObject, "{d:?}");
    let offered: Vec<Slot> = d.object_candidates().collect();
    assert_eq!(offered.len(), cards.len(), "{d:?}");
    assert!(cards.iter().all(|card| offered.contains(card)), "{d:?}");
}

#[test]
fn two_cards_of_one_color_are_needed() {
    assert!(can_activate(&FOLIO, &[&WHITE, &PALE]));
    assert!(can_activate(&FOLIO, &[&AZORIUS, &BLUE]));
    assert!(can_activate(&FOLIO, &[&AZORIUS, &WHITE]));
    assert!(!can_activate(&FOLIO, &[&WHITE, &BLUE]));
    // One card can't be both.
    assert!(!can_activate(&FOLIO, &[&AZORIUS, &ROCK]));
}

/// Colorless is no color, and a card's color is not its color identity.
#[test]
fn colorless_cards_share_no_color() {
    assert!(!can_activate(&FOLIO, &[&ROCK, &IDOL]));
    assert!(!can_activate(&FOLIO, &[&ISLAND, &ROCK]));
    assert!(!can_activate(&FOLIO, &[&IDOL, &WHITE]));
}

/// A land can have a color, as Dryad Arbor has.
#[test]
fn a_green_land_shares_green() {
    assert!(can_activate(&FOLIO, &[&ARBOR, &GREEN]));
    assert!(!can_activate(&FOLIO, &[&ISLAND, &GREEN]));
}

/// The first pick leaves out every card that would strand the player, and the next every card
/// without a color of the first.
#[test]
fn each_pick_offers_only_cards_that_can_complete_the_cost() {
    let (mut g, activate, hand) = game(&FOLIO, &[&WHITE, &PALE, &AZORIUS, &BLUE, &GREEN, &ROCK]);
    g.pick(activate);
    assert_offers(&mut g, &hand[..4]);
    g.pick_object(hand[0]);
    assert_offers(&mut g, &hand[1..3]);
}

/// Three cards that share a color two by two share none all together.
#[test]
fn three_cards_need_one_color_common_to_all() {
    assert!(!can_activate(&ATLAS, &[&AZORIUS, &DIMIR, &ORZHOV]));
    let (mut g, activate, hand) = game(&ATLAS, &[&AZORIUS, &ORZHOV, &WHITE, &DIMIR]);
    g.pick(activate);
    assert_offers(&mut g, &hand[..3]);
    g.pick_object(hand[0]);
    assert_offers(&mut g, &hand[1..3]);
}

/// The picked cards are shown to the opponent and stay in the hand, and the others stay hidden.
/// Casting a revealed card while the ability waits changes nothing.
#[test]
fn the_revealed_cards_stay_in_the_hand_and_may_be_played() {
    let (mut g, activate, hand) = game(&FOLIO, &[&WHITE, &PALE, &BLUE]);
    let them = g.them;
    let before = g.s.library(g.me).len();
    g.pick(activate);
    g.pick_object(hand[0]);
    for &card in &hand[..2] {
        assert!(g.s.knows(them, card));
        assert_eq!(g.s.object(card).zone(), Zone::Hand);
    }
    assert!(!g.s.knows(them, hand[2]));
    g.pick(cast(hand[0]));
    g.pass_both();
    g.pass_both();
    assert_eq!(g.s.library(g.me).len(), before - 1);
}
