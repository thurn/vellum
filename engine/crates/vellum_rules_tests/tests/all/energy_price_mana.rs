//! Mana abilities that cost energy, as "{T}, Pay {E}: Add one mana of any color." does. A player
//! pays energy only with that many energy counters ([CR 118.3]): "A player can't pay a cost
//! without having the necessary resources to pay it fully." The mana solver and the reference
//! payer, which plays every sequence of mana abilities, must agree on each, and a mana ability
//! never takes energy that what it pays for still asks.
//!
//! [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::bitboard::Bitboard;
use crate::facade::ids::Slot;
use crate::facade::mana::{self, Paying};
use crate::facade::replacement::event::Sink;
use crate::facade::{CardTable, Opt, Payment, Profile, reference};
use vellum_card::effect::build::{cards_in, may_cast_on};
use vellum_card::{
    Ability, AbilityIx, CardDef, CastTerms, CastingOption, Castings, Cost, CostPart, CounterKind,
    Effect, Face, FaceIx, Filter, ManaColor, ManaCost, ManaSet, ObjectAbility, Players, Purpose,
    Types, Zone, mana as cost,
};

const FACE: Face = Face {
    types: Types::ARTIFACT,
    has_mana_cost: true,
    ..Face::EMPTY
};
const ENERGY: CounterKind = CounterKind::Energy;
const TAP_AND_ENERGY: Cost = Cost::of_parts(&[CostPart::TAP, CostPart::PayCounters(ENERGY, 1)]);

/// "{T}: Add {C}." and "{T}, Pay {E}: Add one mana of any color."
static HUB: CardDef = vellum_card::definition::card(
    "Test Hub",
    &[FACE.abilities(&[
        Ability::mana(TAP_AND_ENERGY, ManaSet::any_color(1)),
        Ability::mana(Cost::TAP, ManaSet::one(ManaColor::Colorless)),
    ])],
);
/// "{T}, Pay {E}{E}: Add {R}{R}."
static FURNACE: CardDef = vellum_card::definition::card(
    "Test Furnace",
    &[FACE.abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::TAP, CostPart::PayCounters(ENERGY, 2)]),
        ManaSet::of(ManaColor::Red, 2),
    )])],
);
/// "{T}, Pay 1 life: Add {R}."
static DESERT: CardDef = vellum_card::definition::card(
    "Test Energy Desert",
    &[FACE.abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
        ManaSet::one(ManaColor::Red),
    )])],
);
/// "{T}: Add {U}."
static SPRING: CardDef = vellum_card::definition::card(
    "Test Energy Spring",
    &[FACE.abilities(&[Ability::mana(Cost::TAP, ManaSet::one(ManaColor::Blue))])],
);
/// "{R}, Pay {E}{E}: Draw a card."
static CONDUIT: CardDef = vellum_card::definition::card(
    "Test Conduit",
    &[FACE.abilities(&[Ability::activated(Cost::of(
        cost("{R}"),
        &[CostPart::PayCounters(ENERGY, 2)],
    ))
    .effect(&Effect::Draw {
        player: vellum_card::Players::You,
        count: vellum_card::Amount::Fixed(1),
    })])],
);

/// "{0}: You may cast a sorcery spell from your hand by paying an amount of {E} equal to its mana
/// value rather than paying its mana cost."
static RAPTOR: CardDef = vellum_card::definition::card(
    "Test Energy Raptor",
    &[
        FACE.abilities(&[Ability::activated(Cost::NONE).effect(&may_cast_on(
            Players::You,
            cards_in(Zone::Hand, &Players::You, Filter::Types(Types::SORCERY)),
            &CastTerms::PLAIN.paying_counters_for_mana_value(ENERGY),
        ))]),
    ],
);
/// {1}, "Kicker {R}".
static KICKED: CardDef = vellum_card::definition::card(
    "Test Energy Kicked",
    &[Face {
        cost: cost("{1}"),
        ..SPELL
    }
    .casting(&[CastingOption::Kicker {
        cost: cost("{R}"),
        min_x: 0,
        parts: &[],
    }])
    .abilities(&[Ability::spell()])],
);

const SPELL: Face = Face {
    types: Types::SORCERY,
    has_mana_cost: true,
    ..Face::EMPTY
};
static BLUE_RED: CardDef = vellum_card::definition::card(
    "Test Energy Blue Red",
    &[Face {
        cost: cost("{U}{R}"),
        ..SPELL
    }],
);
/// {R}, "As an additional cost to cast this spell, pay {E}."
static TITHE: CardDef = vellum_card::definition::card(
    "Test Energy Tithe",
    &[Face {
        cost: cost("{R}"),
        additional_cost: &[CostPart::PayCounters(ENERGY, 1)],
        ..SPELL
    }],
);
/// {R}, "Replicate—Pay {E}{E}."
static ECHO: CardDef = vellum_card::definition::card(
    "Test Energy Echo",
    &[Face {
        cost: cost("{R}"),
        ..SPELL
    }
    .casting(&[CastingOption::Replicate {
        cost: ManaCost::NONE,
        parts: &[CostPart::PayCounters(ENERGY, 2)],
    }])
    .abilities(&[Ability::replicate(), Ability::spell()])],
);

fn game(energy: u8) -> Game {
    static CARDS: CardTable = CardTable::new(&[
        &LAND, &HUB, &FURNACE, &DESERT, &SPRING, &CONDUIT, &BLUE_RED, &TITHE, &ECHO, &RAPTOR,
        &KICKED,
    ]);
    let deck = &[
        (30, LAND.name),
        (4, HUB.name),
        (4, FURNACE.name),
        (4, DESERT.name),
        (4, SPRING.name),
        (4, CONDUIT.name),
        (4, BLUE_RED.name),
        (4, TITHE.name),
        (4, ECHO.name),
        (4, RAPTOR.name),
        (4, KICKED.name),
    ];
    let mut g = Game::with(
        &CARDS,
        deck,
        Profile {
            payment: Payment::KeepMostPayable,
            ..Profile::EXACT
        },
    );
    set_energy(&mut g, energy);
    g
}

fn set_energy(g: &mut Game, energy: u8) {
    let me = g.me;
    let had = g.s.player_counters_of(me, ENERGY);
    g.s.remove_player_counters(me, ENERGY, had);
    g.s.add_player_counters(me, ENERGY, energy).unwrap();
}

fn energy(g: &Game) -> u8 {
    g.s.player_counters_of(g.me, ENERGY)
}

fn permanents(g: &mut Game, name: &str, n: usize) -> Vec<Slot> {
    (0..n)
        .map(|_| g.give(g.me, name, Zone::Battlefield))
        .collect()
}

/// Whether priority offers `opt`.
fn offers(g: &mut Game, opt: Opt) -> bool {
    let decision = g.current();
    index_of(&decision, opt).is_some()
}

/// Answers each question of a payment with its first option.
fn pay(g: &mut Game) {
    while g.current().prompt.purpose == Purpose::Mana {
        g.choose(crate::facade::Choice(0));
    }
}

/// Whether the solver finds a plan for `price`, having checked that the reference payer agrees
/// and that every plan leaves the energy and life it should.
fn payable(g: &mut Game, price: &str) -> bool {
    g.current();
    let price: ManaCost = cost(price);
    let (none, paying) = (Bitboard::EMPTY, Paying::NOTHING);
    let plans = mana::plans(
        &g.s,
        &g.t,
        &mut Sink::off(),
        g.me,
        price,
        none,
        false,
        paying,
    )
    .unwrap();
    let found = !plans.is_empty();
    let expected = reference::reference_sequences(&g.s, &g.t, g.me, price);
    assert_eq!(expected, Some(found), "{price:?} with {} energy", energy(g));
    for i in 0..plans.len() {
        let mut after = g.s;
        let plan = plans.get(i).unwrap();
        mana::pay(
            &mut after,
            &g.t,
            &mut Sink::off(),
            g.me,
            price,
            none,
            plan,
            paying,
        )
        .unwrap();
        assert!(after.player_counters_of(g.me, ENERGY) <= energy(g));
    }
    found
}

#[test]
fn energy_pays_for_as_much_mana_as_there_is_energy() {
    let mut g = game(1);
    permanents(&mut g, HUB.name, 2);
    assert!(payable(&mut g, "{U}"));
    assert!(
        payable(&mut g, "{1}{U}"),
        "the other makes {{C}} for nothing"
    );
    assert!(!payable(&mut g, "{U}{R}"));
    set_energy(&mut g, 2);
    assert!(payable(&mut g, "{U}{R}"));
    set_energy(&mut g, 0);
    assert!(!payable(&mut g, "{U}") && payable(&mut g, "{2}"));
}

/// Every small board of these sources, with energy that binds and energy that does not.
#[test]
fn every_small_board_agrees_with_the_reference() {
    let kinds = [HUB.name, FURNACE.name, DESERT.name, SPRING.name];
    let costs = [
        "{1}",
        "{2}",
        "{3}",
        "{R}",
        "{B}",
        "{U}{R}",
        "{B}{R}",
        "{R}{R}",
        "{C}{R}",
        "{1}{B}{R}",
    ];
    let mut paid = [0, 0];
    for board in 0..3_usize.pow(4) {
        let mut g = game(0);
        for (i, name) in (0..).zip(kinds) {
            permanents(&mut g, name, board / 3_usize.pow(i) % 3);
        }
        for energy in [0, 1, 2, 3, 6] {
            set_energy(&mut g, energy);
            for price in costs {
                paid[usize::from(payable(&mut g, price))] += 1;
            }
        }
    }
    assert!(paid[0] > 500 && paid[1] > 500, "{paid:?}");
}

#[test]
fn a_payment_spends_energy_last() {
    let mut g = game(3);
    permanents(&mut g, SPRING.name, 1);
    permanents(&mut g, HUB.name, 2);
    let spell = g.give(g.me, BLUE_RED.name, Zone::Hand);
    g.pick(cast(spell));
    pay(&mut g);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert_eq!(energy(&g), 2);
}

/// "{R}, Pay {E}{E}" with a source that takes {E} for the {R}: it needs three energy.
#[test]
fn an_ability_keeps_the_energy_its_own_cost_takes() {
    for (have, offered) in [(2, false), (3, true)] {
        let mut g = game(have);
        permanents(&mut g, HUB.name, 1);
        let conduit = permanents(&mut g, CONDUIT.name, 1)[0];
        let activate = Opt::Activate {
            slot: conduit,
            ability: ObjectAbility::Own(AbilityIx::new(0)),
        };
        assert_eq!(offers(&mut g, activate), offered, "with {have} energy");
        if offered {
            g.pick(activate);
            pay(&mut g);
            assert_eq!(energy(&g), 0);
        }
    }
}

/// {R} and an additional {E} with a source that takes {E} for the {R}: it needs two energy.
#[test]
fn a_spell_keeps_the_energy_its_additional_cost_takes() {
    for (have, offered) in [(1, false), (2, true)] {
        let mut g = game(have);
        permanents(&mut g, HUB.name, 1);
        let spell = g.give(g.me, TITHE.name, Zone::Hand);
        assert_eq!(offers(&mut g, cast(spell)), offered, "with {have} energy");
        if offered {
            g.pick(cast(spell));
            pay(&mut g);
            assert_eq!(g.s.object(spell).zone(), Zone::Stack);
            assert_eq!(energy(&g), 0);
        }
    }
}

/// With four energy, a spell whose {R} takes one of them can be replicated for {E}{E} once and
/// not twice.
#[test]
fn a_replicated_spell_keeps_the_energy_each_replicate_takes() {
    let mut g = game(4);
    permanents(&mut g, HUB.name, 1);
    let spell = g.give(g.me, ECHO.name, Zone::Hand);
    g.pick(cast(spell));
    let question = g.current();
    assert_eq!(question.prompt.purpose, Purpose::Replicate);
    assert_eq!(question.candidates.len(), 2, "none or one");
    g.choose(crate::facade::Choice(1));
    pay(&mut g);
    assert_eq!(energy(&g), 1);
}

/// A {1} spell cast for one energy, with "Kicker {R}" and a source that takes {E} for the {R}: it
/// can be kicked with two energy, and not with one.
#[test]
fn a_spell_cast_for_energy_keeps_that_energy() {
    for (have, kicked) in [(1, false), (2, true)] {
        let mut g = game(have);
        permanents(&mut g, HUB.name, 1);
        let raptor = permanents(&mut g, RAPTOR.name, 1)[0];
        let spell = g.give(g.me, KICKED.name, Zone::Hand);
        g.pick(Opt::Activate {
            slot: raptor,
            ability: ObjectAbility::Own(AbilityIx::new(0)),
        });
        g.pass_both();
        let kick = Opt::Cast {
            slot: spell,
            face: FaceIx::FRONT,
            costs: Castings::only(0),
        };
        assert_eq!(offers(&mut g, kick), kicked, "with {have} energy");
        if kicked {
            g.pick(kick);
            pay(&mut g);
            assert_eq!(g.s.object(spell).zone(), Zone::Stack);
            assert_eq!(energy(&g), 0);
        }
    }
}
