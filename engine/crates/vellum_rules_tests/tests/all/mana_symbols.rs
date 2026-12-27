//! Counting the mana symbols of a color in the mana costs of objects ([`Amount::ManaSymbols`]), with
//! test-only cards. This is what every chroma card does. Chroma is an ability word, so the wording of
//! the cards decides all of it (see CR 207.2c).

use vellum_card::mana::mana;
use vellum_card::phrases::pt_are;
use vellum_card::prelude::*;

use super::LAND;
use super::cast::Game;
use super::stacks::{large_game_of, put_token_stack_on_battlefield, refresh_and_decide};
use crate::facade::ids::{Seat, Slot, SlotId as _};
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone as GameZone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};
use vellum_card::ObjectAbility;

const YOURS: Filter = Filter::Whose(&Players::You);

/// The symbols of `colors` in the mana costs of permanents you control.
const fn among_yours(colors: Colors) -> Amount {
    Amount::ManaSymbols {
        objects: Objects::All {
            zone: Zone::Battlefield,
            filter: YOURS,
        },
        colors,
    }
}
static WHITE: Amount = among_yours(Colors::WHITE);
static BLACK: Amount = among_yours(Colors::BLACK);
static GREEN: Amount = among_yours(Colors::GREEN);
static WHITE_DEVOTION: Amount = Amount::Devotion {
    players: Players::You,
    colors: Colors::WHITE,
};
static BURIED_BLACK: Amount = Amount::ManaSymbols {
    objects: Objects::InZoneOf {
        zone: Zone::Graveyard,
        players: &Players::You,
        filter: Filter::Any,
    },
    colors: Colors::BLACK,
};
static ITS_WHITE: Amount = Amount::ManaSymbols {
    objects: Objects::Those,
    colors: Colors::WHITE,
};

/// A creature with a mana cost that defines its power and its toughness.
macro_rules! defined {
    ($name:literal, $cost:expr, $power:expr, $toughness:expr) => {
        card(
            $name,
            &[Face::EMPTY
                .cost($cost)
                .types(Types::CREATURE)
                .power_toughness(0, 0)
                .abilities(&[Ability::static_ability(&LayerSpec {
                    affected: Objects::This,
                    condition: None,
                    modifications: &[pt_are(&$power, &$toughness)],
                })])],
        )
    };
}
/// White symbols, and devotion to white. Its own cost has none.
static PALE: CardDef = defined!("Test Pale", mana("{0}"), WHITE, WHITE_DEVOTION);
/// Black symbols, and green ones. Its own cost has none.
static MOSS: CardDef = defined!("Test Moss", mana("{0}"), BLACK, GREEN);
/// Umbra Stalker, for {4}{B}{B}{B}.
static STALKER: CardDef = defined!(
    "Test Stalker",
    mana("{4}{B}{B}{B}"),
    BURIED_BLACK,
    BURIED_BLACK
);

/// A 1/1 creature with a mana cost and no abilities.
const fn body(name: &'static str, faces: &'static [Face]) -> CardDef {
    card(name, faces)
}
const fn costing(cost: ManaCost) -> Face {
    Face::EMPTY
        .cost(cost)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
}
static HYBRID: CardDef = body("Test Hybrid", &[costing(mana("{B/G}"))]);
static TWOBRID: CardDef = body("Test Twobrid", &[costing(mana("{2/W}"))]);
static PHYREXIAN: CardDef = body("Test Phyrexian", &[costing(mana("{W/P}"))]);
static GENERIC: CardDef = body("Test Generic", &[costing(mana("{X}{3}{C}"))]);
static KNIGHT: CardDef = body("Test Knight", &[costing(mana("{1}{W}{W}"))]);
static OGRE: CardDef = body("Test Ogre", &[costing(mana("{1}{R}{R/G}"))]);
/// A creature with no mana cost, as a token that copies nothing is.
static PLAIN: CardDef = body(
    "Test Plain",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(1, 1)],
);

/// A {1}{W}{W} creature with embalm {0}.
static MUMMY: CardDef = card(
    "Test Mummy",
    &[Face {
        abilities: &[Ability::embalm(mana("{0}"), 0)],
        excepts: &[EMBALMED],
        ..costing(mana("{1}{W}{W}"))
    }],
);

/// "Each color of devotion you have is increased by one."
static ALTAR: CardDef = card(
    "Test Altar",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraDevotion(1),
            when: When::AsUsual,
        })])],
);

/// Light from Within: "Each creature you control gets +1/+1 for each white mana symbol in its mana
/// cost."
static LIGHT: CardDef = card(
    "Test Light",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[Filter::Types(Types::CREATURE), YOURS]),
            },
            condition: None,
            modifications: &[Modification::plus_pt_by(&ITS_WHITE, &ITS_WHITE)],
        })])],
);

/// "Sacrifice a creature: You gain life equal to the number of red mana symbols in the sacrificed
/// creature's mana cost."
static BOMBARDMENT: CardDef = card(
    "Test Bombardment",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::activated(Cost::part(&CostPart::sacrifice(Filter::Types(
                Types::CREATURE,
            ))))
            .effect(&Effect::GainLife {
                player: Players::You,
                amount: Amount::ManaSymbols {
                    objects: Objects::Paid(CostAction::Sacrifice),
                    colors: Colors::RED,
                },
            }),
        ])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &PALE,
    &MOSS,
    &STALKER,
    &HYBRID,
    &TWOBRID,
    &PHYREXIAN,
    &GENERIC,
    &KNIGHT,
    &OGRE,
    &PLAIN,
    &MUMMY,
    &ALTAR,
    &LIGHT,
    &BOMBARDMENT,
]);
const DECK: &Decklist = &[
    (29, "Test Land"),
    (2, "Test Pale"),
    (2, "Test Moss"),
    (4, "Test Stalker"),
    (3, "Test Hybrid"),
    (3, "Test Twobrid"),
    (3, "Test Phyrexian"),
    (2, "Test Generic"),
    (3, "Test Knight"),
    (3, "Test Ogre"),
    (2, "Test Plain"),
    (1, "Test Mummy"),
    (1, "Test Altar"),
    (1, "Test Light"),
    (1, "Test Bombardment"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn pt(g: &mut Game, slot: Slot) -> (i32, i32) {
    g.current();
    (
        i32::from(g.s.power(&g.t, slot)),
        i32::from(g.s.toughness(&g.t, slot)),
    )
}

/// A token copy of the card `name` on `g.me`'s battlefield.
fn token(g: &mut Game, name: &str) -> Slot {
    let card = *(g.s.library(g.me).iter())
        .find(|&&slot| g.s.definition_name(&g.t, slot) == name)
        .expect("a card to copy");
    let what = g.s.copiable(card);
    let slot = Slot::pool()
        .find(|&slot| g.s.object(slot).zone() == GameZone::Nowhere)
        .expect("a free slot");
    g.s.make_token(&g.t, slot, g.me, what).unwrap();
    g.s.move_object(&mut Sink::off(), slot, GameZone::Battlefield, Place::Top)
        .unwrap();
    slot
}

/// The white symbols, and the devotion to white, once permanents named `names` are beside a card
/// that counts both.
fn white_of(names: &[&str]) -> (i32, i32) {
    let mut g = game();
    let me = g.me;
    // It stays a creature that lives: with nothing to count, its toughness is 0.
    g.give(me, "Test Knight", Zone::Battlefield);
    let pale = g.give(me, "Test Pale", Zone::Battlefield);
    for name in names {
        g.give(me, name, Zone::Battlefield);
    }
    let (symbols, devotion) = pt(&mut g, pale);
    (symbols - 2, devotion - 2)
}

/// See CR 107.4e and CR 107.4f: a hybrid and a Phyrexian symbol are symbols of their colors.
#[test]
fn a_hybrid_or_phyrexian_symbol_is_a_symbol_of_each_of_its_colors() {
    assert_eq!(white_of(&["Test Twobrid"]).0, 1);
    assert_eq!(white_of(&["Test Phyrexian"]).0, 1);
    assert_eq!(white_of(&["Test Hybrid"]).0, 0);
    let mut g = game();
    let me = g.me;
    let moss = g.give(me, "Test Moss", Zone::Battlefield);
    g.give(me, "Test Hybrid", Zone::Battlefield);
    assert_eq!(pt(&mut g, moss), (1, 1));
}

/// See CR 202.1b: a land and most tokens have no mana cost. {X}, generic and colorless symbols are
/// of no color.
#[test]
fn a_generic_symbol_and_an_object_with_no_mana_cost_count_nothing() {
    assert_eq!(white_of(&["Test Land"]).0, 0);
    assert_eq!(white_of(&["Test Plain"]).0, 0);
    assert_eq!(white_of(&["Test Generic"]).0, 0);
}

#[test]
fn an_effect_that_raises_devotion_leaves_the_symbols_alone() {
    assert_eq!(white_of(&["Test Knight"]), (2, 2));
    assert_eq!(white_of(&["Test Knight", "Test Altar"]), (2, 3));
}

/// Off the battlefield the ability still counts the permanents its owner controls (see CR 604.3),
/// and an opponent's permanents never count.
#[test]
fn a_card_in_a_hand_counts_its_owners_permanents() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let pale = g.give(me, "Test Pale", Zone::Hand);
    assert_eq!(pt(&mut g, pale), (0, 0));
    g.give(me, "Test Knight", Zone::Battlefield);
    g.give(them, "Test Phyrexian", Zone::Battlefield);
    assert_eq!(pt(&mut g, pale), (2, 2));
}

#[test]
fn a_power_follows_the_symbols_in_your_graveyard() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let buried = g.give(me, "Test Stalker", Zone::Graveyard);
    // The card in the graveyard counts itself.
    assert_eq!(pt(&mut g, buried), (3, 3));
    let stalker = g.give(me, "Test Stalker", Zone::Battlefield);
    assert_eq!(pt(&mut g, stalker), (3, 3));
    let hybrid = g.give(me, "Test Hybrid", Zone::Graveyard);
    g.give(them, "Test Stalker", Zone::Graveyard);
    assert_eq!(pt(&mut g, stalker), (4, 4));
    assert_eq!(pt(&mut g, buried), (4, 4));
    let leave = |g: &mut Game, slot| {
        g.s.move_object(&mut Sink::off(), slot, GameZone::Exile, Place::Top)
            .unwrap();
        pt(g, stalker)
    };
    assert_eq!(leave(&mut g, hybrid), (3, 3));
}

/// Each creature gets the bonus of its own mana cost, and one with none gets nothing.
#[test]
fn each_creature_is_raised_by_the_symbols_of_its_own_cost() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let [knight, twobrid, plain, ogre] = ["Test Knight", "Test Twobrid", "Test Plain", "Test Ogre"]
        .map(|name| g.give(me, name, Zone::Battlefield));
    let copy = token(&mut g, "Test Knight");
    let theirs = g.give(them, "Test Knight", Zone::Battlefield);
    let light = g.give(me, "Test Light", Zone::Battlefield);
    assert_eq!(pt(&mut g, knight), (3, 3));
    assert_eq!(pt(&mut g, copy), (3, 3));
    assert_eq!(pt(&mut g, twobrid), (2, 2));
    assert_eq!(pt(&mut g, plain), (1, 1));
    assert_eq!(pt(&mut g, ogre), (1, 1));
    assert_eq!(pt(&mut g, theirs), (1, 1));
    g.s.move_object(&mut Sink::off(), light, GameZone::Graveyard, Place::Top)
        .unwrap();
    assert_eq!(pt(&mut g, knight), (1, 1));
}

/// An embalmed token is a copy "except ... it has no mana cost" (see CR 702.128a), so it has no
/// symbols, for chroma and for devotion alike.
#[test]
fn an_embalmed_token_has_no_symbols() {
    let mut g = game();
    let me = g.me;
    g.give(me, "Test Knight", Zone::Battlefield);
    let pale = g.give(me, "Test Pale", Zone::Battlefield);
    g.give(me, "Test Light", Zone::Battlefield);
    let mummy = g.give(me, "Test Mummy", Zone::Graveyard);
    g.pick(Opt::Activate {
        slot: mummy,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
    g.current();
    let token = *(g.s.battlefield().iter())
        .find(|&&slot| g.s.definition_name(&g.t, slot) == "Test Mummy")
        .expect("embalm made a token");
    assert_eq!(pt(&mut g, token), (1, 1));
    assert_eq!(pt(&mut g, pale), (2, 2));
}

/// Of a stack of equal tokens, a count over your permanents has every token's symbols, and each
/// token is raised by its own.
#[test]
fn a_stack_of_tokens_counts_each_and_raises_each_by_its_own() {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let me = Seat::P0;
    let put = |s: &mut _, def, n| put_token_stack_on_battlefield(&t, s, me, def, n);
    let knights = put(&mut s, &KNIGHT, 5);
    let pale = put(&mut s, &PALE, 1);
    refresh_and_decide(&t, &mut s);
    assert_eq!(s.power(&t, pale), 10);
    put(&mut s, &LIGHT, 1);
    refresh_and_decide(&t, &mut s);
    assert_eq!(s.power(&t, knights), 3);
}

/// See CR 608.2h: the sacrificed creature is read as it last was on the battlefield, so a token
/// copy has the mana cost it copied though it no longer exists.
#[test]
fn a_sacrificed_creature_keeps_the_symbols_of_its_mana_cost() {
    for (name, copied, gained) in [
        ("Test Ogre", false, 2),
        ("Test Ogre", true, 2),
        ("Test Knight", false, 0),
        ("Test Plain", true, 0),
    ] {
        let mut g = game();
        let me = g.me;
        let outlet = g.give(me, "Test Bombardment", Zone::Battlefield);
        let body = if copied {
            token(&mut g, name)
        } else {
            g.give(me, name, Zone::Battlefield)
        };
        g.pick(Opt::Activate {
            slot: outlet,
            ability: ObjectAbility::own(0),
        });
        if g.current().kind == DecisionKind::ChooseObject {
            g.pick_object(body);
        }
        assert_ne!(g.s.object(body).zone(), GameZone::Battlefield);
        g.pass_both();
        assert_eq!(
            g.s.player(me).life(),
            20 + gained,
            "{name}, copied: {copied}"
        );
    }
}
