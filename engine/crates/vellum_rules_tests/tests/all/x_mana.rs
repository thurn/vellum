//! A mana ability with {X} in its cost, "{X}, {T}, Sacrifice this artifact: Add X mana in any
//! combination of colors." ([`vellum_card::Term::any_combination`]), in payments, which announce
//! the least X they need, and "Mana of any type can be spent to activate this creature's
//! abilities." ([`Governed::SpendAnyTypeToActivate`]).

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::ObjectAbility;
use crate::facade::ids::Slot;
use crate::facade::{CardTable, DecisionKind, Opt, Profile, continuous, reference};

static ROCKETS: CardDef = card(
    "Test Rockets",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana_of(
            Cost::of(ManaCost::X, &[CostPart::TAP, CostPart::SACRIFICE]),
            &[Term::any_combination(Amount::X)],
        )])],
);

const fn enchantment(cost: &'static str) -> Face {
    Face {
        types: Types::ENCHANTMENT,
        cost: mana(cost),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

/// The lands make {G}.
static OFF_COLOR: CardDef = card("Test Off Color", &[enchantment("{U}{R}")]);
static THREE_COLORS: CardDef = card("Test Three Colors", &[enchantment("{1}{U}{B}{R}")]);
static COLORLESS: CardDef = card("Test Colorless", &[enchantment("{C}")]);

static ANY_TYPE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::SpendAnyTypeToActivate(Objects::This),
    when: When::AsUsual,
};
static GAIN: Effect = gain_life(you(), 1);

/// "{C}{U}: You gain 1 life." with mana of any type, and the same without.
static FREE_SPENDER: CardDef = card(
    "Test Free Spender",
    &[Face::EMPTY.types(Types::ENCHANTMENT).abilities(&[
        Ability::activated(Cost::mana(mana("{U}{C}"))).effect(&GAIN),
        Ability::rule_change(&ANY_TYPE),
    ])],
);
static SPENDER: CardDef = card(
    "Test Spender",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::mana(mana("{U}{C}"))).effect(&GAIN)])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &ROCKETS,
    &OFF_COLOR,
    &THREE_COLORS,
    &COLORLESS,
    &FREE_SPENDER,
    &SPENDER,
]);
const DECK: &[(u8, &str)] = &[
    (12, LAND.name),
    (2, ROCKETS.name),
    (1, OFF_COLOR.name),
    (1, THREE_COLORS.name),
    (1, COLORLESS.name),
    (1, FREE_SPENDER.name),
    (1, SPENDER.name),
];

fn game(lands: usize) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..lands {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g
}

/// Whether the priority decision offers `opt`, with every payment checked against the reference.
fn offers(g: &mut Game, opt: Opt) -> bool {
    continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    reference::check_references(&g.s, &g.t).unwrap();
    let d = g.current();
    d.kind == DecisionKind::Priority && index_of(&d, opt).is_some()
}

fn activate(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    }
}

#[test]
fn a_payment_announces_an_x_that_makes_each_color_it_lacks() {
    let mut g = game(2);
    let spell = g.give(g.me, OFF_COLOR.name, Zone::Hand);
    assert!(!offers(&mut g, cast(spell)), "two {{G}} pay no {{U}}{{R}}");
    let rockets = g.give(g.me, ROCKETS.name, Zone::Battlefield);
    assert!(offers(&mut g, cast(spell)));
    g.pick(cast(spell));
    assert_eq!(g.s.object(rockets).zone(), Zone::Graveyard);
    assert_eq!(g.s.player(g.me).mana().amounts(), [0; 6]);
    assert_eq!(g.s.stack().len(), 1);
}

/// The ability makes no more mana than X costs, so it never pays for one more.
#[test]
fn an_x_costs_as_much_mana_as_it_makes() {
    let mut g = game(3);
    let spell = g.give(g.me, THREE_COLORS.name, Zone::Hand);
    g.give(g.me, ROCKETS.name, Zone::Battlefield);
    assert!(!offers(&mut g, cast(spell)), "three lands and four mana");
    g.give(g.me, LAND.name, Zone::Battlefield);
    assert!(offers(&mut g, cast(spell)));
    g.pick(cast(spell));
    assert_eq!(g.s.player(g.me).mana().amounts(), [0; 6]);
}

#[test]
fn mana_in_any_combination_of_colors_is_never_colorless() {
    let mut g = game(2);
    let spell = g.give(g.me, COLORLESS.name, Zone::Hand);
    g.give(g.me, ROCKETS.name, Zone::Battlefield);
    assert!(!offers(&mut g, cast(spell)));
}

/// {C} takes colorless mana unless mana of any type can be spent (see CR 107.4c).
#[test]
fn mana_of_any_type_pays_a_colorless_symbol_of_the_permanents_own_ability_alone() {
    let mut g = game(2);
    let free = g.give(g.me, FREE_SPENDER.name, Zone::Battlefield);
    let printed = g.give(g.me, SPENDER.name, Zone::Battlefield);
    assert!(offers(&mut g, activate(free)));
    assert!(!offers(&mut g, activate(printed)));
    let life = g.s.player(g.me).life();
    g.pick(activate(free));
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), life + 1);
}
