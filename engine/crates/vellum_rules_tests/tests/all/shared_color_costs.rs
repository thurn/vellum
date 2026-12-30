//! "Reveal two cards from your hand that share a color"
//! ([`vellum_card::CostPart::reveal_sharing_color`]): when it can be paid, what each pick is
//! offered, and that the revealed cards stay in the hand. One color must be common to all of
//! the cards ([CR 105.2]). Then the other readers of a shared color: the most common color among all
//! permanents, the colors of the last spell cast, and "Sacrifice enchanted creature"
//! ([`vellum_card::CostPart::SACRIFICE_ENCHANTED`]) of an Aura.
//!
//! [CR 105.2]: https://yawgatog.com/resources/magic-rules/#R1052

use vellum_card::definition::card;
use vellum_card::effect::build::{draw, you};
use vellum_card::{
    Ability, CardDef, Colors, Cost, CostPart, Face, Filter, Governed, ObjectAbility, Players,
    RuleChange, Span, Subtype, SubtypeWords, Subtypes, TargetSpec, Types, When, mana,
};
use vellum_kernel::query::most_common_among;

use super::cast::{Game, ISLAND, cast, index_of};
use crate::facade::ids::Slot;
use crate::facade::state::{Count, Zone};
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

/// Ties, permanents of several colors and stacks of tokens. Colorless permanents have no color to
/// count, and nothing is most common among them alone.
#[test]
fn each_permanent_counts_once_for_each_of_its_colors() {
    let common = |permanents: &[(Colors, u64)]| most_common_among(&mut permanents.iter().copied());
    assert_eq!(common(&[]), Colors::NONE);
    assert_eq!(common(&[(Colors::NONE, 9)]), Colors::NONE);
    let azorius = Colors::WHITE.union(Colors::BLUE);
    assert_eq!(common(&[(azorius, 1), (Colors::NONE, 5)]), azorius);
    assert_eq!(
        common(&[(azorius, 1), (Colors::BLUE, 1), (Colors::RED, 1)]),
        Colors::BLUE
    );
    assert_eq!(common(&[(azorius, 1), (Colors::RED, 3)]), Colors::RED);
}

/// Players can't cast spells that share a color with the spell most recently cast this turn.
pub(crate) static LABYRINTH: CardDef = card(
    "Test Labyrinth",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastSpells(Filter::SharesColorWithLastSpellCast),
            when: When::Never,
        })],
        ..Face::EMPTY
    }],
);
static LAST_SPELL: CardTable = CardTable::new(&[&ISLAND, &LABYRINTH, &WHITE, &AZORIUS, &ROCK]);

/// One color of several is enough, the opponent's spell takes the place of one's own, and a
/// colorless one stops nothing.
#[test]
fn only_the_last_spell_cast_stops_a_color() {
    let deck = [
        (20, ISLAND.name),
        (2, LABYRINTH.name),
        (4, WHITE.name),
        (4, AZORIUS.name),
        (4, ROCK.name),
    ];
    let mut g = Game::with(&LAST_SPELL, &deck, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let white = g.give(me, WHITE.name, Zone::Hand);
    let azorius = g.give(me, AZORIUS.name, Zone::Hand);
    let rock = g.give(me, ROCK.name, Zone::Hand);
    g.give(them, LABYRINTH.name, Zone::Battlefield);
    assert!(g.offers_cast(white) && g.offers_cast(azorius) && g.offers_cast(rock));
    g.pick(cast(white));
    assert!(!g.offers_cast(azorius));
    assert!(g.offers_cast(rock));
    g.s.note_last_spell_colors(&g.t, them, Colors::BLACK)
        .expect("a byte holds five colors");
    assert_eq!(g.s.last_spell_colors(&g.t), Colors::BLACK);
    assert!(g.offers_cast(azorius));
    g.s.note_last_spell_colors(&g.t, me, Colors::BLUE)
        .expect("a byte holds five colors");
    assert!(!g.offers_cast(azorius));
    g.pick(cast(rock));
    assert_eq!(g.s.last_spell_colors(&g.t), Colors::NONE);
    assert!(g.offers_cast(azorius));
}

#[test]
fn a_game_that_never_asks_keeps_no_last_spell() {
    let (mut g, _, hand) = game(&FOLIO, &[&WHITE]);
    let kept = g.t.tally_place(Count::LastSpellColors, Span::ThisTurn);
    assert_eq!(kept, None);
    g.pick(cast(hand[0]));
    assert_eq!(g.s.last_spell_colors(&g.t), Colors::NONE);
}

/// Aura. "Enchant creature" and "Sacrifice enchanted creature: Draw a card."
static PYRE: CardDef = card(
    "Test Pyre",
    &[Face {
        types: Types::ENCHANTMENT,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Aura])),
        has_mana_cost: true,
        abilities: &[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE_ENCHANTED]))
                .effect(&draw(you(), 1)),
        ],
        ..Face::EMPTY
    }],
);
static OGRE: CardDef = card(
    "Test Ogre",
    &[Face {
        types: Types::CREATURE,
        colors: Colors::RED,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static AURAS: CardTable = CardTable::new(&[&ISLAND, &PYRE, &ARBOR, &OGRE]);

/// Only the enchanted creature pays, not another the player controls, and only while they control
/// it. The Aura still enchants a creature that another player takes.
#[test]
fn only_a_creature_its_player_controls_pays_for_its_aura() {
    let deck = [
        (20, ISLAND.name),
        (4, PYRE.name),
        (4, ARBOR.name),
        (4, OGRE.name),
    ];
    let mut g = Game::with(&AURAS, &deck, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let host = g.give(me, ARBOR.name, Zone::Battlefield);
    let other = g.give(me, OGRE.name, Zone::Battlefield);
    let pyre = g.give(me, PYRE.name, Zone::Hand);
    g.pick(cast(pyre));
    g.pick_object(host);
    g.pass_both();
    assert_eq!(g.s.object(pyre).attached_to(), Some(host));
    let activate = Opt::Activate {
        slot: pyre,
        ability: ObjectAbility::own(1),
    };
    g.s.board().set_controller(host, them);
    assert!(index_of(&g.current(), activate).is_none());
    g.s.board().set_controller(host, me);
    g.pick(activate);
    assert_eq!(g.s.object(host).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(other).zone(), Zone::Battlefield);
}
