//! "Activate no more than three times each turn" (`Limit::ThriceEachTurn`), on a mana ability,
//! "{1}: Add {B} or {R}.", and on an ability that uses the stack. The limit holds in a payment
//! and at priority alike ([CR 602.5b]): "If an activated ability has a restriction on its use
//! (for example, 'Activate only once each turn'), the restriction continues to apply to that
//! object even if its controller changes." The mana solver and the reference payer must agree.
//!
//! [CR 602.5b]: https://yawgatog.com/resources/magic-rules/#R6025b

use vellum_card::prelude::*;

use super::cast::{Game, cast, index_of};
use super::events::with_game;
use crate::facade::bitboard::Bitboard;
use crate::facade::card::ObjectAbility;
use crate::facade::continuous;
use crate::facade::ids::{Seat, Slot};
use crate::facade::mana::{self, Paying};
use crate::facade::replacement::event::Sink;
use crate::facade::state::Duration;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Opt, Payment, Profile, reference};

/// "{1}: Add {B} or {R}. Activate no more than three times each turn."
static CINDER: CardDef = card(
    "Test Cinder",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana(
            Cost::mana(vellum_card::mana("{1}")),
            ManaSet {
                colors: 1 << ManaColor::Black.index() | 1 << ManaColor::Red.index(),
                amount: 1,
            },
        )
        .activate_three_times_each_turn()])],
);

/// "{T}: Add {C}."
static WASTE: CardDef = card(
    "Test Waste",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])],
);

/// "{0}: You gain 1 life. Activate no more than three times each turn."
static OUTLET: CardDef = card(
    "Test Thrice Outlet",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE)
            .effect(&gain_life(you(), 1))
            .activate_three_times_each_turn()])],
);

const fn instant(cost: ManaCost) -> Face {
    Face {
        types: Types::INSTANT,
        cost,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static TWO_BLACK: CardDef = card("Test Two Black", &[instant(vellum_card::mana("{B}{B}"))]);
static THREE_BLACK: CardDef = card(
    "Test Three Black",
    &[instant(vellum_card::mana("{B}{B}{B}"))],
);
static FOUR_MANA: CardDef = card(
    "Test Three Black One Red",
    &[instant(vellum_card::mana("{B}{B}{B}{R}"))],
);

static CARDS: CardTable = CardTable::new(&[
    &CINDER,
    &WASTE,
    &OUTLET,
    &TWO_BLACK,
    &THREE_BLACK,
    &FOUR_MANA,
]);

fn game(payment: Payment) -> Game {
    let deck = &[
        (30, WASTE.name),
        (4, CINDER.name),
        (2, OUTLET.name),
        (2, TWO_BLACK.name),
        (2, THREE_BLACK.name),
        (2, FOUR_MANA.name),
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

/// Whether the solver finds a plan for `price` for `player`, having checked that the reference
/// payer agrees.
fn payable(g: &mut Game, player: Seat, price: &'static str) -> bool {
    g.current();
    let price: ManaCost = vellum_card::mana(price);
    let plans = mana::plans(
        &g.s,
        &g.t,
        &mut Sink::off(),
        player,
        price,
        Bitboard::EMPTY,
        false,
        Paying::NOTHING,
    )
    .unwrap();
    let found = !plans.is_empty();
    assert_eq!(
        reference::reference_sequences(&g.s, &g.t, player, price),
        Some(found),
        "{price:?}"
    );
    found
}

fn untap(g: &mut Game, slots: &[Slot]) {
    for &slot in slots {
        g.s.board().set_tapped(slot, false);
    }
}

#[test]
fn one_payment_uses_it_up_to_three_times() {
    let mut g = game(Payment::KeepMostPayable);
    permanents(&mut g, CINDER.name, 1);
    permanents(&mut g, WASTE.name, 3);
    let me = g.me;
    assert!(payable(&mut g, me, "{B}{B}{B}"));
    assert!(payable(&mut g, me, "{B}{R}{B}"));
    permanents(&mut g, WASTE.name, 1);
    assert!(!payable(&mut g, me, "{B}{B}{B}{R}"), "three times at most");
    let four = g.give(g.me, FOUR_MANA.name, Zone::Hand);
    assert!(!g.offers_cast(four));
    let three = g.give(g.me, THREE_BLACK.name, Zone::Hand);
    g.pick(cast(three));
    assert_eq!(g.s.object(three).zone(), Zone::Stack);
    assert!(!payable(&mut g, me, "{B}"), "used up");
}

#[test]
fn two_uses_in_a_payment_leave_one() {
    let mut g = game(Payment::KeepMostPayable);
    permanents(&mut g, CINDER.name, 1);
    permanents(&mut g, WASTE.name, 4);
    let me = g.me;
    let spell = g.give(g.me, TWO_BLACK.name, Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert!(payable(&mut g, me, "{B}"));
    assert!(!payable(&mut g, me, "{B}{B}"));
}

#[test]
fn a_use_at_priority_counts_against_a_payment() {
    let mut g = game(Payment::Manual);
    let cinder = permanents(&mut g, CINDER.name, 1)[0];
    permanents(&mut g, WASTE.name, 4);
    // A land to play keeps the player's priority.
    g.give(g.me, WASTE.name, Zone::Hand);
    let me = g.me;
    g.pick(Opt::Activate {
        slot: cinder,
        ability: ObjectAbility::own(0),
    });
    while g.current().prompt.purpose == Purpose::Mana {
        g.choose(crate::facade::Choice(0));
    }
    assert_eq!(g.current().prompt.purpose, Purpose::ManaColor);
    g.pick(Opt::Number(ManaColor::Black.index() as u8));
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Black], 1);
    // The black mana in the pool and the two uses that are left.
    assert!(payable(&mut g, me, "{B}{B}{B}"));
    assert!(!payable(&mut g, me, "{B}{B}{B}{B}"));
}

#[test]
fn each_permanent_has_its_own_three_uses() {
    let mut g = game(Payment::KeepMostPayable);
    permanents(&mut g, CINDER.name, 2);
    permanents(&mut g, WASTE.name, 7);
    let me = g.me;
    assert!(payable(&mut g, me, "{B}{B}{B}{B}{B}{B}"));
    assert!(!payable(&mut g, me, "{B}{B}{B}{B}{B}{B}{B}"));
}

#[test]
fn it_works_again_on_the_next_turn_also_the_opponents() {
    let mut g = game(Payment::KeepMostPayable);
    permanents(&mut g, CINDER.name, 1);
    let wastes = permanents(&mut g, WASTE.name, 3);
    let me = g.me;
    let spell = g.give(g.me, THREE_BLACK.name, Zone::Hand);
    g.pick(cast(spell));
    untap(&mut g, &wastes);
    assert!(!payable(&mut g, me, "{B}"));
    g.pass_both();
    g.s.begin_turn(&g.t).unwrap();
    g.main(g.them);
    assert!(payable(&mut g, me, "{B}{B}{B}"));
}

#[test]
fn a_cinder_that_leaves_and_returns_has_three_new_uses() {
    let mut g = game(Payment::KeepMostPayable);
    let cinder = permanents(&mut g, CINDER.name, 1)[0];
    let wastes = permanents(&mut g, WASTE.name, 3);
    let me = g.me;
    let spell = g.give(g.me, THREE_BLACK.name, Zone::Hand);
    g.pick(cast(spell));
    untap(&mut g, &wastes);
    for zone in [Zone::Hand, Zone::Battlefield] {
        g.s.move_object(&mut Sink::off(), cinder, zone, Place::Top)
            .unwrap();
    }
    assert!(payable(&mut g, me, "{B}{B}{B}"));
}

#[test]
fn another_controller_gets_only_the_uses_that_are_left() {
    let mut g = game(Payment::KeepMostPayable);
    let cinder = permanents(&mut g, CINDER.name, 1)[0];
    permanents(&mut g, WASTE.name, 2);
    let them = g.them;
    let thief = g.give(them, WASTE.name, Zone::Battlefield);
    g.give(them, WASTE.name, Zone::Battlefield);
    let spell = g.give(g.me, TWO_BLACK.name, Zone::Hand);
    g.pick(cast(spell));
    let stolen = g.s.object_ref(cinder);
    with_game(&g.t, &mut g.s, &mut g.x, thief, |game, resolution| {
        let stolen = game.state().permanent(stolen).unwrap();
        continuous::gain_control(game, resolution, stolen, Duration::Indefinite).unwrap();
    });
    continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    assert!(payable(&mut g, them, "{B}"));
    assert!(!payable(&mut g, them, "{B}{B}"));
}

#[test]
fn an_ability_that_uses_the_stack_is_offered_three_times() {
    let mut g = game(Payment::KeepMostPayable);
    let outlet = permanents(&mut g, OUTLET.name, 1)[0];
    let activate = Opt::Activate {
        slot: outlet,
        ability: ObjectAbility::own(0),
    };
    let before = g.s.player(g.me).life();
    for _ in 0..3 {
        g.pick(activate);
        g.pass_both();
    }
    assert_eq!(g.s.player(g.me).life(), before + 3);
    assert!(index_of(&g.current(), activate).is_none());
    g.s.begin_turn(&g.t).unwrap();
    g.main(g.me);
    assert!(index_of(&g.current(), activate).is_some());
}
