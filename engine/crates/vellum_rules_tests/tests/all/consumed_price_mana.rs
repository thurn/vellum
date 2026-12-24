//! Mana abilities that cost mana and the sacrifice of their source, without {T}: "{3}, Sacrifice
//! this creature: Add {R}{R}{R}." The source may be tapped, and the price is paid before it goes.
//! The mana solver and the reference payer, which plays every sequence of mana abilities, must
//! agree on each.

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::bitboard::Bitboard;
use crate::facade::ids::Slot;
use crate::facade::mana::{self, Paying};
use crate::facade::replacement::event::Sink;
use crate::facade::{CardTable, Opt, Payment, Profile, reference};
use vellum_card::{
    Ability, AbilityIx, CardDef, Cost, CostPart, Face, ManaColor, ManaCost, ManaSet, ObjectAbility,
    Purpose, Term, Types, Zone, mana as cost,
};

const FACE: Face = Face {
    types: Types::ARTIFACT.union(Types::CREATURE),
    power: Some(3),
    toughness: Some(3),
    has_mana_cost: true,
    ..Face::EMPTY
};

/// "{3}, Sacrifice this creature: Add {R}{R}{R}."
static GOLEM: CardDef = vellum_card::definition::card(
    "Test Golem",
    &[FACE.abilities(&[Ability::mana(
        Cost::of(cost("{3}"), &[CostPart::SACRIFICE]),
        ManaSet::of(ManaColor::Red, 3),
    )])],
);

/// "{1}, Sacrifice this creature: Add {U}{B}{R}."
static ATTENDANT: CardDef = vellum_card::definition::card(
    "Test Attendant",
    &[FACE.abilities(&[Ability::mana_of(
        Cost::of(cost("{1}"), &[CostPart::SACRIFICE]),
        &[
            Term::one(ManaColor::Blue),
            Term::one(ManaColor::Black),
            Term::one(ManaColor::Red),
        ],
    )])],
);

static BLUE_BLACK_RED: CardDef = vellum_card::definition::card(
    "Test Blue Black Red",
    &[Face {
        types: Types::SORCERY,
        cost: cost("{U}{B}{R}"),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

fn game(payment: Payment) -> Game {
    static CARDS: CardTable = CardTable::new(&[&LAND, &GOLEM, &ATTENDANT, &BLUE_BLACK_RED]);
    let deck = &[
        (30, LAND.name),
        (4, GOLEM.name),
        (4, ATTENDANT.name),
        (2, BLUE_BLACK_RED.name),
    ];
    Game::with(
        &CARDS,
        deck,
        Profile {
            payment,
            ..Profile::EXACT
        },
    )
}

fn permanents(g: &mut Game, name: &str, n: usize) -> Vec<Slot> {
    (0..n)
        .map(|_| g.give(g.me, name, Zone::Battlefield))
        .collect()
}

/// Whether the solver finds a plan for `price`, having checked that the reference payer agrees.
fn payable(g: &mut Game, price: &'static str) -> bool {
    g.current();
    let price: ManaCost = cost(price);
    let plans = mana::plans(
        &g.s,
        &g.t,
        &mut Sink::off(),
        g.me,
        price,
        Bitboard::EMPTY,
        false,
        Paying::NOTHING,
    )
    .unwrap();
    let found = !plans.is_empty();
    assert_eq!(
        reference::reference_sequences(&g.s, &g.t, g.me, price),
        Some(found),
        "{price:?}"
    );
    found
}

#[test]
fn it_is_paid_once_whether_or_not_its_source_is_tapped() {
    for tapped in [false, true] {
        let mut g = game(Payment::KeepMostPayable);
        let golem = permanents(&mut g, GOLEM.name, 1)[0];
        g.s.board().set_tapped(golem, tapped);
        permanents(&mut g, LAND.name, 2);
        assert!(!payable(&mut g, "{R}"), "two lands do not pay {{3}}");
        permanents(&mut g, LAND.name, 1);
        assert!(payable(&mut g, "{R}{R}{R}"));
        assert!(!payable(&mut g, "{R}{R}{R}{R}"));
        assert!(!payable(&mut g, "{4}"), "the ability adds no mana in all");
    }
}

#[test]
fn a_payment_sacrifices_a_tapped_source_of_several_colors() {
    for payment in [Payment::KeepMostPayable, Payment::Greedy] {
        let mut g = game(payment);
        let attendant = permanents(&mut g, ATTENDANT.name, 1)[0];
        g.s.board().set_tapped(attendant, true);
        permanents(&mut g, LAND.name, 1);
        let spell = g.give(g.me, BLUE_BLACK_RED.name, Zone::Hand);
        g.pick(cast(spell));
        assert_eq!(g.s.object(spell).zone(), Zone::Stack, "{payment:?}");
        assert_eq!(g.s.object(attendant).zone(), Zone::Graveyard, "{payment:?}");
        assert_eq!(g.s.player(g.me).mana().amounts(), [0; 6], "{payment:?}");
    }
}

#[test]
fn it_is_offered_at_priority_only_while_its_price_can_be_paid() {
    let mut g = game(Payment::Manual);
    let attendant = permanents(&mut g, ATTENDANT.name, 1)[0];
    g.s.board().set_tapped(attendant, true);
    // A land to play keeps the player's priority.
    g.give(g.me, LAND.name, Zone::Hand);
    let activate = Opt::Activate {
        slot: attendant,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    };
    let d = g.current();
    assert!(index_of(&d, activate).is_none(), "nothing pays {{1}}");
    let mut g = game(Payment::Manual);
    let attendant = permanents(&mut g, ATTENDANT.name, 1)[0];
    g.s.board().set_tapped(attendant, true);
    g.give(g.me, LAND.name, Zone::Hand);
    permanents(&mut g, LAND.name, 1);
    g.pick(Opt::Activate {
        slot: attendant,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    });
    while g.current().prompt.purpose == Purpose::Mana {
        g.choose(crate::facade::Choice(0));
    }
    assert_eq!(g.s.object(attendant).zone(), Zone::Graveyard);
    let mana = g.s.player(g.me).mana();
    for color in [ManaColor::Blue, ManaColor::Black, ManaColor::Red] {
        assert_eq!(mana[color], 1, "{color:?}");
    }
}
