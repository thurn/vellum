//! Mana abilities whose whole cost is mana and that work once each turn: "{1}: Add one mana of
//! any color. Activate only once each turn." The source need not be untapped, and the limit
//! holds in a payment and at priority alike ([CR 602.5b]): "If an activated ability has a
//! restriction on its use (for example, 'Activate only once each turn'), the restriction
//! continues to apply to that object even if its controller changes." The mana solver and the
//! reference payer, which plays every sequence of mana abilities, must agree on each.
//!
//! [CR 602.5b]: https://yawgatog.com/resources/magic-rules/#R6025b

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::bitboard::Bitboard;
use crate::facade::ids::Slot;
use crate::facade::mana::{self, Paying};
use crate::facade::replacement::event::Sink;
use crate::facade::{CardTable, Opt, Payment, Profile, reference};
use vellum_card::{
    Ability, AbilityIx, CardDef, Cost, CostPart, Face, ManaColor, ManaCost, ManaSet, ObjectAbility,
    Purpose, Types, Zone, mana as cost,
};

const FACE: Face = Face {
    types: Types::ARTIFACT,
    has_mana_cost: true,
    ..Face::EMPTY
};

const FILTERS: Ability =
    Ability::mana(Cost::mana(cost("{1}")), ManaSet::any_color(1)).once_each_turn();

/// "{1}: Add one mana of any color. Activate only once each turn."
static BARRELS: CardDef =
    vellum_card::definition::card("Test Barrels", &[FACE.abilities(&[FILTERS])]);

/// The same beside "{T}: Add {C}."
static LANTERN: CardDef = vellum_card::definition::card(
    "Test Lantern",
    &[FACE.abilities(&[
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP]),
            ManaSet::one(ManaColor::Colorless),
        ),
        FILTERS,
    ])],
);

static BLUE_RED: CardDef = vellum_card::definition::card(
    "Test Blue Red",
    &[Face {
        types: Types::SORCERY,
        cost: cost("{U}{R}"),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

fn game(payment: Payment) -> Game {
    static CARDS: CardTable = CardTable::new(&[&LAND, &BARRELS, &LANTERN, &BLUE_RED]);
    let deck = &[
        (30, LAND.name),
        (4, BARRELS.name),
        (4, LANTERN.name),
        (2, BLUE_RED.name),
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
fn it_changes_one_mana_and_adds_none() {
    let mut g = game(Payment::KeepMostPayable);
    permanents(&mut g, BARRELS.name, 1);
    assert!(!payable(&mut g, "{1}"), "it cannot pay its own price");
    permanents(&mut g, LAND.name, 2);
    assert!(payable(&mut g, "{R}"));
    assert!(payable(&mut g, "{2}"));
    assert!(!payable(&mut g, "{3}"));
    assert!(!payable(&mut g, "{U}{R}"), "once each turn");
    permanents(&mut g, BARRELS.name, 1);
    assert!(payable(&mut g, "{U}{R}"), "each source has its own limit");
}

#[test]
fn a_tapped_source_and_one_tapped_for_its_other_mana_still_work() {
    let mut g = game(Payment::KeepMostPayable);
    permanents(&mut g, LANTERN.name, 1);
    assert!(payable(&mut g, "{R}"), "its own {{C}} pays the price");
    assert!(!payable(&mut g, "{2}"));
    let barrels = permanents(&mut g, BARRELS.name, 1)[0];
    g.s.board().set_tapped(barrels, true);
    assert!(payable(&mut g, "{R}"));
}

#[test]
fn a_payment_uses_up_the_turns_activation() {
    for payment in [Payment::KeepMostPayable, Payment::Greedy] {
        let mut g = game(payment);
        permanents(&mut g, LAND.name, 4);
        let barrels = permanents(&mut g, BARRELS.name, 2);
        let spell = g.give(g.me, BLUE_RED.name, Zone::Hand);
        g.pick(cast(spell));
        assert_eq!(g.s.object(spell).zone(), Zone::Stack, "{payment:?}");
        assert!(barrels.iter().all(|&slot| !g.s.object(slot).is_tapped()));
        assert_eq!(g.s.player(g.me).mana().amounts(), [0; 6], "{payment:?}");
        assert!(!payable(&mut g, "{R}"), "{payment:?}");
        assert!(payable(&mut g, "{2}"), "{payment:?}");
        let second = g.give(g.me, BLUE_RED.name, Zone::Hand);
        assert!(!g.offers_cast(second), "{payment:?}");
    }
}

#[test]
fn it_is_offered_at_priority_once() {
    let mut g = game(Payment::Manual);
    let barrels = permanents(&mut g, BARRELS.name, 1)[0];
    permanents(&mut g, LAND.name, 2);
    // A land to play keeps the player's priority.
    g.give(g.me, LAND.name, Zone::Hand);
    let activate = Opt::Activate {
        slot: barrels,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    };
    let d = g.current();
    assert!(index_of(&d, activate).is_some());
    g.pick(activate);
    while g.current().prompt.purpose == Purpose::Mana {
        g.choose(crate::facade::Choice(0));
    }
    assert_eq!(g.current().prompt.purpose, Purpose::ManaColor);
    g.pick(Opt::Number(ManaColor::Green.index() as u8));
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Green], 1);
    assert!(!g.s.object(barrels).is_tapped());
    let d = g.current();
    assert!(index_of(&d, activate).is_none());
}
