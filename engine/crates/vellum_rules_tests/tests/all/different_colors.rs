//! "{T}: Add two mana of different colors.": what it can pay for, what tapping it asks, and what
//! doubling it makes ([CR 106.1]): "Mana is the primary resource in the game."
//!
//! [CR 106.1]: https://yawgatog.com/resources/magic-rules/#R1061

use vellum_card::effect::build::{gain_life, you};
use vellum_card::{
    Ability, AbilityIx, CardDef, Cost, Face, Filter, ManaChange, ManaColor, ObjectAbility, Term,
    Types, mana as cost,
};

use super::cast::{Game, index_of};
use crate::facade::decision::DecisionKind;
use crate::facade::ids::Slot;
use crate::facade::mana::{self, Keyworded, Paying};
use crate::facade::state::Zone;
use crate::facade::{Bitboard, CardTable, Decklist, Opt, Payment, Profile};

static VESSEL: CardDef = vellum_card::card(
    "Test Vessel",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana_of(Cost::TAP, &[Term::different_colors(2)])])],
);
/// "{W}{U}: You gain 1 life." and "{2}: You gain 1 life."
static SINK: CardDef = vellum_card::card(
    "Test Sink",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::activated(Cost::mana(cost("{W}{U}"))).effect(&gain_life(you(), 1)),
            Ability::activated(Cost::mana(cost("{2}"))).effect(&gain_life(you(), 1)),
        ])],
);
static DOUBLER: CardDef = vellum_card::card(
    "Test Artifact Doubler",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::mana_change(&ManaChange::Multiplies {
            tapped: Filter::Types(Types::ARTIFACT),
            by: 2,
        })])],
);

/// Gives the opening hands something to play, so that the game waits for them.
static LAND: CardDef = vellum_card::card("Test Land", &[Face::EMPTY.types(Types::LAND)]);

static CARDS: CardTable = CardTable::new(&[&VESSEL, &SINK, &DOUBLER, &LAND]);
const DECK: &Decklist = &[
    (20, "Test Vessel"),
    (20, "Test Sink"),
    (20, "Test Artifact Doubler"),
    (40, "Test Land"),
];

fn game(payment: Payment) -> Game {
    Game::with(
        &CARDS,
        DECK,
        Profile {
            payment,
            ..Profile::EXACT
        },
    )
}

fn pays(g: &mut Game, slot: Slot, price: &'static str) -> bool {
    g.current();
    let paying = Paying::activating(&g.s, &g.t, slot, Keyworded::No);
    mana::payable(&g.s, &g.t, g.me, cost(price), Bitboard::EMPTY, paying).unwrap()
}

const fn first(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    }
}

const fn color(color: ManaColor) -> Opt {
    Opt::Number(color.index() as u8)
}

#[test]
fn one_pays_any_two_colors_but_never_one_twice() {
    let mut g = game(Payment::KeepMostPayable);
    let sink = g.give(g.me, SINK.name, Zone::Battlefield);
    g.give(g.me, VESSEL.name, Zone::Battlefield);
    for price in ["{W}{U}", "{B}{R}", "{G}{W}", "{1}{G}"] {
        assert!(pays(&mut g, sink, price), "{price}");
    }
    for price in ["{W}{W}", "{G}{G}", "{C}", "{3}"] {
        assert!(!pays(&mut g, sink, price), "{price}");
    }
}

/// Two of them may repeat a color between them, and three of one color take three.
#[test]
fn two_make_each_color_at_most_twice() {
    let mut g = game(Payment::KeepMostPayable);
    let sink = g.give(g.me, SINK.name, Zone::Battlefield);
    g.give(g.me, VESSEL.name, Zone::Battlefield);
    g.give(g.me, VESSEL.name, Zone::Battlefield);
    assert!(pays(&mut g, sink, "{W}{W}{U}{U}"));
    assert!(!pays(&mut g, sink, "{W}{W}{W}"));
}

#[test]
fn a_doubled_tap_doubles_each_of_its_two_colors() {
    let mut g = game(Payment::KeepMostPayable);
    let sink = g.give(g.me, SINK.name, Zone::Battlefield);
    g.give(g.me, VESSEL.name, Zone::Battlefield);
    g.give(g.me, DOUBLER.name, Zone::Battlefield);
    assert!(pays(&mut g, sink, "{W}{W}{U}{U}"));
    assert!(!pays(&mut g, sink, "{W}{W}{W}"));
}

#[test]
fn a_tap_at_priority_asks_for_a_second_color_without_the_first() {
    let mut g = game(Payment::Manual);
    let vessel = g.give(g.me, VESSEL.name, Zone::Battlefield);
    g.give(g.me, SINK.name, Zone::Battlefield);
    g.pick(first(vessel));
    g.pick(color(ManaColor::Blue));
    let d = g.current();
    assert!(index_of(&d, color(ManaColor::Blue)).is_none());
    g.pick(color(ManaColor::Red));
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Blue], 1);
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Red], 1);
}

/// Paying a cost taps it and makes the two colors the cost asks for.
#[test]
fn paying_a_cost_makes_the_two_colors_it_needs() {
    let mut g = game(Payment::KeepMostPayable);
    let sink = g.give(g.me, SINK.name, Zone::Battlefield);
    let vessel = g.give(g.me, VESSEL.name, Zone::Battlefield);
    let life = g.s.player(g.me).life();
    g.pick(first(sink));
    if g.current().kind == DecisionKind::PaymentPlan {
        g.pick(Opt::Plan(0));
    }
    assert!(g.s.object(vessel).is_tapped());
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), life + 1);
    assert_eq!(g.s.player(g.me).mana().amounts(), [0; 6]);
}

/// Tapping it by hand while paying asks for both colors, where the cost takes any two, even
/// where it is the only source.
#[test]
fn a_tap_during_a_payment_asks_for_both_colors() {
    for vessels in [1, 2] {
        let mut g = game(Payment::Manual);
        let sink = g.give(g.me, SINK.name, Zone::Battlefield);
        for _ in 0..vessels {
            g.give(g.me, VESSEL.name, Zone::Battlefield);
        }
        g.pick(Opt::Activate {
            slot: sink,
            ability: ObjectAbility::Own(AbilityIx::new(1)),
        });
        g.pick(color(ManaColor::Black));
        let d = g.current();
        assert!(
            index_of(&d, color(ManaColor::Black)).is_none(),
            "{vessels}: {d:?}"
        );
        g.pick(color(ManaColor::Green));
    }
}
