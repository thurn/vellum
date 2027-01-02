//! Mana abilities that cost life, as "{T}, Pay 1 life: Add one mana of any color." does, and
//! those that may be activated any number of times, as "{1}: Add one mana of any color." may.
//! A player pays life only from a life total at least as large ([CR 119.4]): "If a cost or
//! effect allows a player to pay an amount of life greater than 0, the player may do so only
//! if their life total is greater than or equal to the amount of the payment." The mana solver
//! and the reference payer, which plays every sequence of mana abilities, must agree on each.
//!
//! [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194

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
const TAP_AND_LIFE: Cost = Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]);
const RED: ManaSet = ManaSet::one(ManaColor::Red);

/// "{T}, Pay 1 life: Add one mana of any color."
static ALTAR: CardDef = vellum_card::definition::card(
    "Test Altar",
    &[FACE.abilities(&[Ability::mana(TAP_AND_LIFE, ManaSet::any_color(1))])],
);
/// "{T}: Add {C}." and "{T}, Pay 1 life: Add {R}."
static DESERT: CardDef = vellum_card::definition::card(
    "Test Desert",
    &[FACE.abilities(&[
        Ability::mana(TAP_AND_LIFE, RED),
        Ability::mana(Cost::TAP, ManaSet::one(ManaColor::Colorless)),
    ])],
);
/// "{1}: Add one mana of any color."
static ENVOY: CardDef = vellum_card::definition::card(
    "Test Envoy",
    &[FACE.abilities(&[Ability::mana(
        Cost::mana(cost("{1}")),
        ManaSet::any_color(1),
    )])],
);
/// "{2}: Add one mana of any color."
static PRISM: CardDef = vellum_card::definition::card(
    "Test Prism",
    &[FACE.abilities(&[Ability::mana(
        Cost::mana(cost("{2}")),
        ManaSet::any_color(1),
    )])],
);
/// {1}{W}{B}{G}
static THREE_COLORS: CardDef = vellum_card::definition::card(
    "Test Three Colors",
    &[Face {
        cost: cost("{1}{W}{B}{G}"),
        ..SPELL
    }],
);
/// "Pay 3 life: Add {R}."
static OGRE: CardDef = vellum_card::definition::card(
    "Test Ogre",
    &[FACE.abilities(&[Ability::mana(Cost::part(&CostPart::Life(3)), RED)])],
);
/// "{R}, Pay 1 life: Add {B}."
static CELEBRANT: CardDef = vellum_card::definition::card(
    "Test Celebrant",
    &[FACE.abilities(&[Ability::mana(
        Cost::of(cost("{R}"), &[CostPart::Life(1)]),
        ManaSet::one(ManaColor::Black),
    )])],
);

/// "{T}: Add {U}."
static SPRING: CardDef = vellum_card::definition::card(
    "Test Spring",
    &[FACE.abilities(&[Ability::mana(Cost::TAP, ManaSet::one(ManaColor::Blue))])],
);

const SPELL: Face = Face {
    types: Types::SORCERY,
    has_mana_cost: true,
    ..Face::EMPTY
};
static BLUE_RED: CardDef = vellum_card::definition::card(
    "Test Blue Red",
    &[Face {
        cost: cost("{U}{R}"),
        ..SPELL
    }],
);
/// {3}
static THREE: CardDef = vellum_card::definition::card(
    "Test Three",
    &[Face {
        cost: cost("{3}"),
        ..SPELL
    }],
);
/// {G}, "As an additional cost to cast this spell, pay 3 life."
static BARGAIN: CardDef = vellum_card::definition::card(
    "Test Bargain",
    &[Face {
        cost: cost("{G}"),
        additional_cost: &[CostPart::Life(3)],
        ..SPELL
    }],
);

fn game(payment: Payment) -> Game {
    static CARDS: CardTable = CardTable::new(&[
        &LAND,
        &ALTAR,
        &DESERT,
        &ENVOY,
        &OGRE,
        &CELEBRANT,
        &SPRING,
        &PRISM,
        &THREE_COLORS,
        &BLUE_RED,
        &THREE,
        &BARGAIN,
    ]);
    let deck = &[
        (30, LAND.name),
        (4, ALTAR.name),
        (4, DESERT.name),
        (4, ENVOY.name),
        (4, OGRE.name),
        (4, CELEBRANT.name),
        (8, SPRING.name),
        (4, PRISM.name),
        (4, THREE_COLORS.name),
        (4, BLUE_RED.name),
        (4, THREE.name),
        (4, BARGAIN.name),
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
fn life_pays_for_as_much_mana_as_there_is_life() {
    let mut g = game(Payment::KeepMostPayable);
    permanents(&mut g, ALTAR.name, 2);
    assert!(payable(&mut g, "{U}{R}"));
    assert!(!payable(&mut g, "{3}"));
    g.s.board().set_life(g.me, 1);
    assert!(payable(&mut g, "{U}"), "the last life can be paid");
    assert!(!payable(&mut g, "{2}"));
}

/// With 1 life, two sources that take life pay for one mana of either, never for both, and a
/// source's ability that takes none is still there beside it.
#[test]
fn sources_of_different_mana_share_the_life() {
    let mut g = game(Payment::KeepMostPayable);
    permanents(&mut g, ALTAR.name, 1);
    permanents(&mut g, DESERT.name, 1);
    assert!(payable(&mut g, "{U}{R}"));
    g.s.board().set_life(g.me, 1);
    assert!(!payable(&mut g, "{U}{R}"));
    assert!(payable(&mut g, "{R}{C}") && payable(&mut g, "{U}{C}"));
    assert!(payable(&mut g, "{R}") && payable(&mut g, "{2}"));
    assert!(!payable(&mut g, "{3}"));
}

#[test]
fn an_unlimited_ability_changes_every_mana_and_adds_none() {
    let mut g = game(Payment::KeepMostPayable);
    permanents(&mut g, ENVOY.name, 1);
    assert!(!payable(&mut g, "{1}"), "it cannot pay its own price");
    permanents(&mut g, LAND.name, 3);
    assert!(payable(&mut g, "{W}{B}{R}"));
    assert!(payable(&mut g, "{R}{R}{R}"));
    assert!(!payable(&mut g, "{4}"));
    // {1} for {R}, then {R} and 1 life for {B}.
    permanents(&mut g, CELEBRANT.name, 1);
    assert!(payable(&mut g, "{B}{B}{R}"));
}

#[test]
fn life_alone_makes_mana_until_it_runs_out() {
    let mut g = game(Payment::KeepMostPayable);
    permanents(&mut g, OGRE.name, 1);
    assert!(payable(&mut g, "{R}{R}"));
    assert!(payable(&mut g, "{6}"));
    assert!(!payable(&mut g, "{7}"), "20 life pays 3 six times");
    g.s.board().set_life(g.me, 5);
    permanents(&mut g, CELEBRANT.name, 1);
    assert!(payable(&mut g, "{B}"), "3 life for {{R}}, then 1 for {{B}}");
    assert!(!payable(&mut g, "{B}{R}"));
}

/// Every small board of these sources, at life totals that bind and one that does not: the
/// solver and the reference agree on whether each cost is payable, and every plan the solver
/// offers can be carried out, leaving no life total below 0.
#[test]
fn every_small_board_agrees_with_the_reference() {
    let kinds = [
        ALTAR.name,
        DESERT.name,
        ENVOY.name,
        OGRE.name,
        CELEBRANT.name,
        PRISM.name,
    ];
    let costs = [
        "{1}",
        "{2}",
        "{3}",
        "{R}",
        "{B}",
        "{U}{R}",
        "{B}{R}",
        "{1}{B}",
        "{C}{R}",
        "{G/W}{B/G}",
    ];
    let mut compared = 0;
    for board in 0..1 << kinds.len() {
        for springs in 0..=2 {
            let mut g = game(Payment::KeepMostPayable);
            for (i, name) in kinds.iter().enumerate() {
                permanents(&mut g, name, board >> i & 1);
            }
            permanents(&mut g, SPRING.name, springs);
            g.current();
            for life in [1, 2, 4, 20] {
                g.s.board().set_life(g.me, life);
                for price in costs.map(cost) {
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
                    let expected = reference::reference_sequences(&g.s, &g.t, g.me, price);
                    if let Some(expected) = expected {
                        compared += 1;
                        assert_eq!(
                            !plans.is_empty(),
                            expected,
                            "board {board:06b}, {springs} springs, {life} life, {price:?}"
                        );
                    }
                    for i in 0..plans.len() {
                        let mut after = g.s;
                        mana::pay(
                            &mut after,
                            &g.t,
                            &mut Sink::off(),
                            g.me,
                            price,
                            Bitboard::EMPTY,
                            plans.get(i).unwrap(),
                            Paying::NOTHING,
                        )
                        .unwrap();
                        assert!(after.player(g.me).life() >= 0);
                    }
                }
            }
        }
    }
    assert!(compared > 3000, "compared only {compared}");
}

/// A payment takes life only where the other sources cannot pay: {U} comes from the spring, and
/// {R} from one of the sources that take life, never both of them.
#[test]
fn a_payment_spends_life_last() {
    let mut g = game(Payment::KeepMostPayable);
    permanents(&mut g, SPRING.name, 1);
    permanents(&mut g, DESERT.name, 1);
    permanents(&mut g, ALTAR.name, 1);
    let spell = g.give(g.me, BLUE_RED.name, Zone::Hand);
    let life = g.s.player(g.me).life();
    g.pick(cast(spell));
    while g.current().prompt.purpose == Purpose::Mana {
        g.choose(crate::facade::Choice(0));
    }
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert_eq!(g.s.player(g.me).life(), life - 1);
}

/// Where lands pay for only part of a cost and an unlimited life-only mana ability pays the rest,
/// each plan taps the lands first instead of activating the life ability for the whole cost.
#[test]
fn lands_pay_before_unlimited_life_ability() {
    for payment in [Payment::KeepMostPayable, Payment::Greedy] {
        let mut g = game(payment);
        permanents(&mut g, OGRE.name, 1);
        let lands = permanents(&mut g, LAND.name, 2);
        let spell = g.give(g.me, THREE.name, Zone::Hand);
        g.s.board().set_life(g.me, 9);
        g.pick(cast(spell));
        while g.current().prompt.purpose == Purpose::Mana {
            g.choose(crate::facade::Choice(0));
        }
        assert_eq!(g.s.object(spell).zone(), Zone::Stack, "{payment:?}");
        assert!(
            lands.iter().all(|&land| g.s.object(land).is_tapped()),
            "{payment:?}"
        );
        assert_eq!(g.s.player(g.me).life(), 6, "{payment:?}");
    }
}

/// A human's payment weighs every plan by what it leaves for the rest of the turn. Two unlimited
/// abilities beside eleven sources of two kinds once made that search try each color, each order
/// and each way to pay each price, which took over a minute for one spell.
#[test]
fn a_humans_payment_through_unlimited_abilities_ends() {
    let mut g = game(Payment::KeepMostPayable);
    let mut profile = g.s.profile();
    profile.taps_mana.insert(g.me);
    g.s.set_profile(profile);
    for (name, n) in [
        (PRISM.name, 1),
        (ENVOY.name, 1),
        (SPRING.name, 7),
        (DESERT.name, 4),
    ] {
        permanents(&mut g, name, n);
    }
    let spell = g.give(g.me, THREE_COLORS.name, Zone::Hand);
    g.pick(cast(spell));
    while g.current().prompt.purpose == Purpose::Mana {
        g.choose(crate::facade::Choice(0));
    }
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
}

/// Beside many unlimited abilities a cost of hybrid symbols can be paid through them in more ways
/// than can be tried, so a payment makes as few exchanges as pay it.
#[test]
fn a_payment_exchanges_as_little_mana_as_it_can() {
    let mut g = game(Payment::KeepMostPayable);
    for (name, n) in [
        (PRISM.name, 3),
        (ENVOY.name, 3),
        (CELEBRANT.name, 2),
        (SPRING.name, 8),
        (DESERT.name, 4),
    ] {
        permanents(&mut g, name, n);
    }
    g.current();
    for price in ["{G/W}{G/U}{B/G}{R/G}", "{1}{W}{B}{G}", "{U}{U}{1}"].map(cost) {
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
        assert!(!plans.is_empty(), "{price:?}");
    }
}

/// The life a spell itself costs is not there to pay for its mana (see CR 601.2h).
#[test]
fn mana_leaves_the_life_the_spell_costs() {
    for payment in [Payment::KeepMostPayable, Payment::Greedy, Payment::Manual] {
        for (life, offered) in [(3, false), (4, true)] {
            let mut g = game(payment);
            permanents(&mut g, ALTAR.name, 1);
            let spell = g.give(g.me, BARGAIN.name, Zone::Hand);
            // A land to play keeps the player's priority.
            g.give(g.me, LAND.name, Zone::Hand);
            g.s.board().set_life(g.me, life);
            assert_eq!(g.offers_cast(spell), offered, "{payment:?} {life}");
            if offered {
                g.pick(cast(spell));
                while g.current().prompt.purpose == Purpose::Mana {
                    g.choose(crate::facade::Choice(0));
                }
                assert!(g.s.player(g.me).life() <= 0, "{payment:?}");
            }
        }
    }
}

#[test]
fn both_are_offered_at_priority() {
    let mut g = game(Payment::Manual);
    let altar = permanents(&mut g, ALTAR.name, 1)[0];
    let envoy = permanents(&mut g, ENVOY.name, 1)[0];
    // A land to play keeps the player's priority.
    g.give(g.me, LAND.name, Zone::Hand);
    let activate = |slot| Opt::Activate {
        slot,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    };
    g.current();
    let life = g.s.player(g.me).life();
    g.pick(activate(altar));
    g.pick(Opt::Number(ManaColor::Green.index() as u8));
    assert_eq!(g.s.player(g.me).life(), life - 1);
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Green], 1);
    assert!(g.s.object(altar).is_tapped());
    for color in [ManaColor::Red, ManaColor::Blue] {
        g.pick(activate(envoy));
        while g.current().prompt.purpose == Purpose::Mana {
            g.choose(crate::facade::Choice(0));
        }
        g.pick(Opt::Number(color.index() as u8));
        assert_eq!(g.s.player(g.me).mana()[color], 1);
        let d = g.current();
        assert!(index_of(&d, activate(envoy)).is_some(), "it has no limit");
    }
    assert!(!g.s.object(envoy).is_tapped());
}
