//! Craft with one or more materials, and the permanent it returns as reading them (see
//! CR 702.167c), with test-only cards: "power is equal to the total power of the exiled cards
//! used to craft it", "the number of colors among" them, and one mana of each of those colors.

use vellum_card::ManaColor::{Blue, Green, Red};
use vellum_card::definition::Shape;
use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, index_of, object_index};
use crate::facade::bitboard::Bitboard;
use crate::facade::card::Purpose;
use crate::facade::mana::{self, Paying};
use crate::facade::replacement::event::Sink;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Opt, PlayerSet, Profile, Slot, reference,
};

const ANY_NUMBER: Ability = Ability::craft(Cost::of(
    mana("{1}"),
    &CostPart::craft(Chosen::materials(Filter::Any, Measure::AtLeast(1))),
));

const fn crafts(name: &'static str, faces: &'static [Face]) -> CardDef {
    CardDef {
        name,
        shape: Shape::Transforming,
        faces,
        tokens: &[],
    }
}

const FRONT: Face = Face {
    types: Types::ARTIFACT,
    abilities: &[ANY_NUMBER],
    ..Face::EMPTY
};

const POWER: Amount = Amount::Power(Objects::ExiledWithThis);
const COLORS: Amount = Amount::Distinct(Quality::Color, &Objects::ExiledWithThis);

/// Its enters ability reads the power that its materials give it.
static BRUTE: CardDef = crafts(
    "Test Brute",
    &[
        FRONT.cost(mana("{1}")),
        Face {
            name: "Test Crafted Brute",
            types: Types::ARTIFACT.union(Types::CREATURE),
            toughness: Some(4),
            abilities: &[
                Ability::static_ability(&LayerSpec {
                    affected: Objects::This,
                    condition: None,
                    modifications: &[power_is(&POWER)],
                }),
                when_enters(&Effect::GainLife {
                    player: Players::You,
                    amount: Amount::Power(Objects::This),
                }),
            ],
            ..Face::EMPTY
        },
    ],
);

static PRISM: CardDef = crafts(
    "Test Prism",
    &[
        FRONT.cost(mana("{1}")),
        Face {
            name: "Test Crafted Prism",
            types: Types::ARTIFACT.union(Types::CREATURE),
            keywords: Keywords::HASTE,
            abilities: &[
                Ability::static_ability(&LayerSpec {
                    affected: Objects::This,
                    condition: None,
                    modifications: &[pt_are(&COLORS, &COLORS)],
                }),
                Ability::mana_of(Cost::TAP, &Term::EACH_EXILED_COLOR),
            ],
            ..Face::EMPTY
        },
    ],
);

const fn creature(power: i8, colors: Colors) -> Face {
    Face {
        types: Types::CREATURE,
        colors,
        power: Some(power),
        toughness: Some(2),
        ..Face::EMPTY
    }
}

static GRUUL: CardDef = card(
    "Test Gruul",
    &[creature(3, Colors(Colors::RED.0 | Colors::GREEN.0)).cost(mana("{1}"))],
);
static GREEN: CardDef = card(
    "Test Green",
    &[creature(2, Colors::GREEN).cost(mana("{1}"))],
);
static WEAK: CardDef = card("Test Weak", &[creature(-3, Colors::NONE).cost(mana("{1}"))]);

/// "Test Tally's power is equal to the number of cards in your graveyard", in every zone (see
/// CR 604.3).
static TALLY: CardDef = card(
    "Test Tally",
    &[Face {
        types: Types::CREATURE,
        toughness: Some(2),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: &Players::You,
                filter: Filter::Any,
            }))],
        })],
        ..Face::EMPTY
    }
    .cost(mana("{1}"))],
);

/// "Test Hoard's power is equal to the total power of the cards exiled with it."
static HOARD: CardDef = card(
    "Test Hoard",
    &[Face {
        types: Types::CREATURE,
        toughness: Some(2),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&POWER)],
        })],
        ..Face::EMPTY
    }
    .cost(mana("{1}"))],
);

static BLUE_TOKEN: CardDef = CardDef {
    name: "Test Blue Token",
    shape: Shape::Single,
    faces: &[creature(5, Colors::BLUE)],
    tokens: &[],
};

/// "{0}: Create a 5/2 blue token."
static MAKER: CardDef = CardDef {
    name: "Test Maker",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::activated(Cost::NONE).effect(&create_tokens(you(), &BLUE_TOKEN, 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[&BLUE_TOKEN],
};

static CARDS: CardTable = CardTable::new(&[
    &LAND, &BRUTE, &PRISM, &GRUUL, &GREEN, &WEAK, &TALLY, &HOARD, &MAKER,
]);
const DECK: &Decklist = &[
    (27, "Test Land"),
    (2, "Test Brute"),
    (2, "Test Prism"),
    (2, "Test Gruul"),
    (2, "Test Green"),
    (1, "Test Weak"),
    (2, "Test Tally"),
    (1, "Test Hoard"),
    (1, "Test Maker"),
];

/// A game in `g.me`'s main phase, with a land to pay for craft and the craft card `name` on the
/// battlefield.
fn game(name: &str) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.s.set_profile(Profile {
        taps_mana: PlayerSet::only(g.me),
        ..Profile::EXACT
    });
    g.main(g.me);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let crafter = g.give(g.me, name, Zone::Battlefield);
    (g, crafter)
}

/// Activates the first ability offered of the permanent in `slot`.
fn activate(g: &mut Game, slot: Slot) {
    let d = g.current();
    let option = (0..d.len())
        .filter_map(|i| d.candidates.option(Choice(i as u16)))
        .find(|opt| matches!(opt, Opt::Activate { slot: s, .. } if *s == slot))
        .unwrap_or_else(|| panic!("no ability of the permanent is offered in {d:?}"));
    g.choose(index_of(&d, option).expect("the option just found"));
}

/// Activates craft of the permanent in `slot` with `materials`, stops choosing, and resolves the
/// ability. "Done" is offered after the first material and not before.
fn craft(g: &mut Game, slot: Slot, materials: &[Slot]) {
    activate(g, slot);
    let mut picked = 0;
    while g.current().kind != DecisionKind::Priority {
        let d = g.current();
        if d.prompt.purpose != Purpose::ExileCost {
            g.choose(Choice(0));
            continue;
        }
        assert_eq!(index_of(&d, Opt::Done).is_some(), picked > 0, "{d:?}");
        match materials.get(picked) {
            Some(&material) => {
                let offered =
                    object_index(&d, material).or_else(|| index_of(&d, Opt::Object(material)));
                g.choose(offered.expect("the material is offered"));
                picked += 1;
            }
            None => g.choose(index_of(&d, Opt::Done).expect("the player may stop")),
        }
    }
    assert_eq!(picked, materials.len());
    assert_eq!(g.s.stack().len(), 1, "craft is on the stack");
    g.pass_both();
}

fn power(g: &mut Game, slot: Slot) -> i64 {
    g.current();
    reference::check_references(&g.s, &g.t).unwrap();
    i64::from(g.s.power(&g.t, slot))
}

fn life(g: &Game) -> i64 {
    i64::from(g.s.player(g.me).life())
}

/// The enters ability reads the power, so the materials are the permanent's own before it
/// checks anything.
#[test]
fn power_is_the_total_of_the_materials_as_it_enters() {
    let (mut g, brute) = game(BRUTE.name);
    let permanent = g.give(g.me, GRUUL.name, Zone::Battlefield);
    let card = g.give(g.me, GREEN.name, Zone::Graveyard);
    let before = life(&g);
    craft(&mut g, brute, &[permanent, card]);
    assert_eq!(power(&mut g, brute), 5);
    g.pass_both();
    assert_eq!(life(&g) - before, 5, "the enters ability read the power");
}

/// See CR 604.3: a characteristic-defining ability works in exile, so the power follows what
/// that ability counts.
#[test]
fn a_materials_own_ability_defines_its_power_in_exile() {
    let (mut g, brute) = game(BRUTE.name);
    let tally = g.give(g.me, TALLY.name, Zone::Battlefield);
    let green = g.give(g.me, GREEN.name, Zone::Battlefield);
    craft(&mut g, brute, &[tally, green]);
    assert_eq!(power(&mut g, brute), 2);
    g.give(g.me, LAND.name, Zone::Graveyard);
    assert_eq!(power(&mut g, brute), 3);
    g.give(g.me, LAND.name, Zone::Graveyard);
    assert_eq!(power(&mut g, brute), 4);
}

/// A material that counts the cards exiled with itself has none in exile, where it is a new
/// object (see CR 400.7), so it adds nothing.
#[test]
fn a_material_that_counts_its_own_exiled_cards_has_none() {
    let (mut g, brute) = game(BRUTE.name);
    let hoard = g.give(g.me, HOARD.name, Zone::Battlefield);
    let green = g.give(g.me, GREEN.name, Zone::Graveyard);
    craft(&mut g, brute, &[hoard, green]);
    assert_eq!(power(&mut g, brute), 2);
}

/// See CR 111.7: a token exiled as a material ceases to exist, so it is no card used to craft
/// the permanent.
#[test]
fn a_token_is_a_material_but_no_card() {
    for name in [BRUTE.name, PRISM.name] {
        let (mut g, crafter) = game(name);
        let maker = g.give(g.me, MAKER.name, Zone::Battlefield);
        activate(&mut g, maker);
        g.pass_both();
        let token = (g.s.battlefield().iter().copied())
            .find(|&slot| g.s.object(slot).is_token())
            .expect("the token");
        let green = g.give(g.me, GREEN.name, Zone::Graveyard);
        craft(&mut g, crafter, &[token, green]);
        assert_eq!(
            power(&mut g, crafter),
            if name == BRUTE.name { 2 } else { 1 }
        );
    }
}

/// A total below 0 counts as 0 (see CR 107.1b), after each card's own power is added.
#[test]
fn a_negative_power_lowers_the_total() {
    let (mut g, brute) = game(BRUTE.name);
    let weak = g.give(g.me, WEAK.name, Zone::Graveyard);
    let gruul = g.give(g.me, GRUUL.name, Zone::Graveyard);
    let green = g.give(g.me, GREEN.name, Zone::Graveyard);
    craft(&mut g, brute, &[weak, gruul, green]);
    assert_eq!(power(&mut g, brute), 2);
}

/// Each permanent reads the cards used to craft it, and not those of the other.
#[test]
fn two_crafted_permanents_read_their_own_materials() {
    let (mut g, first) = game(BRUTE.name);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let second = g.give(g.me, BRUTE.name, Zone::Battlefield);
    let gruul = g.give(g.me, GRUUL.name, Zone::Graveyard);
    let green = g.give(g.me, GREEN.name, Zone::Graveyard);
    craft(&mut g, first, &[gruul]);
    g.pass_both();
    craft(&mut g, second, &[green]);
    assert_eq!(power(&mut g, first), 3);
    assert_eq!(power(&mut g, second), 2);
}

/// One activation pays with all of its mana, one of each color among the cards, and the
/// planner agrees with the reference about every cost.
#[test]
fn one_tap_makes_a_mana_of_each_exiled_color() {
    let (mut g, prism) = game(PRISM.name);
    let gruul = g.give(g.me, GRUUL.name, Zone::Graveyard);
    let green = g.give(g.me, GREEN.name, Zone::Graveyard);
    craft(&mut g, prism, &[gruul, green]);
    assert_eq!(power(&mut g, prism), 2);
    let cost = |colors: &[ManaColor], generic| {
        let mut symbols = [0; 6];
        for color in colors {
            symbols[color.index()] += 1;
        }
        ManaCost::new(generic, symbols)
    };
    for (cost, payable) in [
        (cost(&[Red], 0), true),
        (cost(&[Red, Green], 0), true),
        (cost(&[Red], 1), true),
        (cost(&[], 2), true),
        (cost(&[], 3), false),
        (cost(&[Red, Red], 0), false),
        (cost(&[Blue], 0), false),
    ] {
        assert_eq!(
            reference::reference_sequences(&g.s, &g.t, g.me, cost),
            Some(payable),
            "{cost:?}"
        );
        let plans = mana::plans(
            &g.s,
            &g.t,
            &mut Sink::off(),
            g.me,
            cost,
            Bitboard::EMPTY,
            false,
            Paying::NOTHING,
        )
        .unwrap();
        assert_eq!(!plans.is_empty(), payable, "{cost:?}");
    }
    activate(&mut g, prism);
    assert_eq!(g.s.player(g.me).mana().amounts(), [0, 0, 0, 1, 1, 0]);
}

/// With no color among the materials, the permanent is 0/0 and dies (see CR 704.5f).
#[test]
fn a_permanent_crafted_with_no_color_dies() {
    let (mut g, prism) = game(PRISM.name);
    let weak = g.give(g.me, WEAK.name, Zone::Graveyard);
    craft(&mut g, prism, &[weak]);
    g.decide();
    assert_eq!(g.s.object(prism).zone(), Zone::Graveyard);
}
