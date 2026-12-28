//! Mana for each other land with the same name as the one tapped
//! ([`Added::TypeProducedPerNamesake`]), with test-only cards.

use vellum_card::effect::build::{land, yours};
use vellum_card::{
    Added, Cost, CostPart, Filter, ManaChange, ManaColor, ManaSet, Subtype, SubtypeWords, Subtypes,
    Tapped, Term, mana,
};

use crate::cast::{Game, ISLAND, cast};
use crate::facade::card::{Ability, CardDef, Face, Types};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Payment, Profile};

static LAND_YOU_CONTROL: Filter = Filter::All(&[land(), yours()]);

/// "Whenever a land you control is tapped for mana, add an additional one mana of any type that
/// land produced for each other land you control with the same name as it."
static ESSENCE: CardDef = vellum_card::card(
    "Test Essence",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::mana_change(&ManaChange::adds(
            Tapped::Your(land()),
            Added::TypeProducedPerNamesake(&LAND_YOU_CONTROL),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "{T}, Sacrifice this land: Add {C}{C}."
static VEIN: CardDef = vellum_card::card(
    "Test Vein",
    &[Face {
        types: Types::LAND,
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]),
            ManaSet {
                amount: 2,
                ..ManaSet::one(ManaColor::Colorless)
            },
        )],
        ..Face::EMPTY
    }],
);

/// "{T}, Sacrifice this land: Add {R}{W}."
static FARM: CardDef = vellum_card::card(
    "Test Farm",
    &[Face {
        types: Types::LAND,
        abilities: &[Ability::mana_of(
            Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]),
            &[Term::one(ManaColor::Red), Term::one(ManaColor::White)],
        )],
        ..Face::EMPTY
    }],
);

/// "{T}: Add {C}. {T}, Sacrifice this land: Add {C}{C}."
static CRYSTAL: CardDef = vellum_card::card(
    "Test Crystal",
    &[Face {
        types: Types::LAND,
        abilities: &[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
            Ability::mana(
                Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]),
                ManaSet {
                    amount: 2,
                    ..ManaSet::one(ManaColor::Colorless)
                },
            ),
        ],
        ..Face::EMPTY
    }],
);

/// A land that makes {U} by its land type alone, with no printed ability.
static LAKE: CardDef = vellum_card::card(
    "Test Lake",
    &[Face {
        types: Types::LAND,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Island])),
        ..Face::EMPTY
    }],
);

const fn spell(name: &'static str, faces: &'static [Face]) -> CardDef {
    vellum_card::card(name, faces)
}

const fn sorcery(cost: vellum_card::ManaCost) -> Face {
    Face {
        types: Types::SORCERY,
        cost,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static NINE: CardDef = spell("Test Nine", &[sorcery(mana("{9}"))]);
static TEN: CardDef = spell("Test Ten", &[sorcery(vellum_card::ManaCost::generic(10))]);
static FOUR_BLUE: CardDef = spell("Test Four Blue", &[sorcery(mana("{U}{U}{U}{U}"))]);
static FIVE_BLUE: CardDef = spell("Test Five Blue", &[sorcery(mana("{U}{U}{U}{U}{U}"))]);

static THREE_RED: CardDef = spell("Test Three Red", &[sorcery(mana("{R}{R}{R}{W}{W}"))]);
static FOUR_RED: CardDef = spell("Test Four Red", &[sorcery(mana("{R}{R}{R}{R}{W}"))]);
static FIVE: CardDef = spell("Test Five", &[sorcery(mana("{5}"))]);

static CARDS: CardTable = CardTable::new(&[
    &ISLAND, &ESSENCE, &VEIN, &NINE, &TEN, &FOUR_BLUE, &FIVE_BLUE, &FARM, &CRYSTAL, &THREE_RED,
    &FOUR_RED, &FIVE, &LAKE,
]);

fn game() -> Game {
    let deck = &[
        (24, ISLAND.name),
        (2, ESSENCE.name),
        (4, VEIN.name),
        (1, NINE.name),
        (1, TEN.name),
        (1, FOUR_BLUE.name),
        (1, FIVE_BLUE.name),
        (2, FARM.name),
        (2, CRYSTAL.name),
        (1, THREE_RED.name),
        (1, FOUR_RED.name),
        (1, FIVE.name),
        (2, LAKE.name),
    ];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    g.give(g.me, ESSENCE.name, Zone::Battlefield);
    g
}

/// Two Islands make {U}{U} each, one of them for the other. The opponent's Island and a land with
/// another name add nothing.
#[test]
fn each_tap_counts_your_other_lands_of_the_name() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, ISLAND.name, Zone::Battlefield);
    g.give(me, ISLAND.name, Zone::Battlefield);
    g.give(them, ISLAND.name, Zone::Battlefield);
    let four = g.give(me, FOUR_BLUE.name, Zone::Hand);
    let five = g.give(me, FIVE_BLUE.name, Zone::Hand);
    assert!(!g.offers_cast(five));
    assert!(g.offers_cast(four));
    g.pick(cast(four));
    assert_eq!(g.s.object(four).zone(), Zone::Stack);
    assert_eq!(g.s.player(me).mana().amounts(), [0; 6]);
}

/// Each land that is sacrificed for its mana leaves one fewer for the next: three make 2 + 2,
/// 2 + 1 and 2 + 0 mana, nine in all, and never the twelve that the board counts before the first.
#[test]
fn lands_sacrificed_for_their_mana_are_counted_as_each_is_tapped() {
    let mut g = game();
    let me = g.me;
    for _ in 0..3 {
        g.give(me, VEIN.name, Zone::Battlefield);
    }
    let nine = g.give(me, NINE.name, Zone::Hand);
    assert!(g.offers_cast(nine));
    g.pick(cast(nine));
    assert_eq!(g.s.object(nine).zone(), Zone::Stack);
    assert_eq!(g.s.player(me).mana().amounts(), [0; 6]);
}

/// Ten mana is more than the three lands make, so the spell is never offered.
#[test]
fn a_cost_that_only_the_first_count_would_pay_is_refused() {
    let mut g = game();
    let me = g.me;
    for _ in 0..3 {
        g.give(me, VEIN.name, Zone::Battlefield);
    }
    let ten = g.give(me, TEN.name, Zone::Hand);
    assert!(!g.offers_cast(ten));
}

/// Two of the enchantments each add their mana to one tap.
#[test]
fn two_of_the_ability_both_add() {
    let mut g = game();
    let me = g.me;
    g.give(me, ESSENCE.name, Zone::Battlefield);
    let island = g.give(me, ISLAND.name, Zone::Battlefield);
    g.give(me, ISLAND.name, Zone::Battlefield);
    g.give(me, FOUR_BLUE.name, Zone::Hand);
    g.s.set_profile(Profile {
        taps_mana: crate::facade::PlayerSet::only(me),
        ..g.s.profile()
    });
    g.pick(Opt::Mana {
        slot: island,
        color: ManaColor::Blue,
    });
    assert_eq!(g.s.player(me).mana()[ManaColor::Blue], 3);
}

/// Two lands that each make {R}{W} make one more mana of either color together: the second has no
/// other land left to count, and still makes both of its own colors.
#[test]
fn a_smaller_count_takes_nothing_from_what_the_land_makes_itself() {
    let mut g = game();
    let me = g.me;
    g.give(me, FARM.name, Zone::Battlefield);
    g.give(me, FARM.name, Zone::Battlefield);
    let three = g.give(me, THREE_RED.name, Zone::Hand);
    let four = g.give(me, FOUR_RED.name, Zone::Hand);
    assert!(!g.offers_cast(four));
    assert!(g.offers_cast(three));
    g.pick(cast(three));
    assert_eq!(g.s.object(three).zone(), Zone::Stack);
    assert_eq!(g.s.player(me).mana().amounts(), [0; 6]);
}

/// Five mana needs one land tapped while the other is still there, and then that one sacrificed. A
/// player who pays by hand is never offered a first step that leaves the cost unpaid.
#[test]
fn a_payment_by_hand_offers_no_step_that_cannot_be_completed() {
    for last in [false, true] {
        let mut g = game();
        let me = g.me;
        g.give(me, CRYSTAL.name, Zone::Battlefield);
        g.give(me, CRYSTAL.name, Zone::Battlefield);
        let five = g.give(me, FIVE.name, Zone::Hand);
        g.s.set_profile(Profile {
            payment: Payment::Manual,
            full_control: crate::facade::PlayerSet::only(me),
            ..g.s.profile()
        });
        g.pick(cast(five));
        for _ in 0..8 {
            let d = g.current();
            if d.kind == DecisionKind::Priority {
                break;
            }
            let n = if last { d.len() - 1 } else { 0 };
            g.choose(Choice(n as u16));
        }
        assert_eq!(g.current().kind, DecisionKind::Priority, "last: {last}");
        assert_eq!(g.s.object(five).zone(), Zone::Stack);
    }
}

/// Two lands that are Islands make {U}{U} each, and a land that sacrifices itself makes the fifth mana. Each of
/// the two makes its mana by its land type and not by a printed ability, and still counts the other one when
/// the payment sacrifices something.
#[test]
fn a_basic_land_type_makes_its_mana_beside_a_sacrifice() {
    let mut g = game();
    let me = g.me;
    g.give(me, LAKE.name, Zone::Battlefield);
    g.give(me, LAKE.name, Zone::Battlefield);
    g.give(me, VEIN.name, Zone::Battlefield);
    let five = g.give(me, FIVE.name, Zone::Hand);
    assert!(g.offers_cast(five));
    g.pick(cast(five));
    assert_eq!(g.s.object(five).zone(), Zone::Stack);
}
