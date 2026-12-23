//! "Whenever you tap a land for {C}, add an additional {C}": a triggered mana ability that asks
//! which type of mana the tap produced (CR 106.12a). It adds once for a tap, however much of the
//! type it made, and only where the player's choice of kinds makes some. The mana solver and
//! the reference payer, which plays every sequence of mana abilities, must agree on each.

use super::cast::Game;
use crate::facade::bitboard::Bitboard;
use crate::facade::ids::Slot;
use crate::facade::mana::{self, Paying};
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decision, Opt, Profile, reference};
use vellum_card::definition::card;
use vellum_card::{
    Ability, Added, Amount, CardDef, Cost, Face, Filter, Kinds, ManaChange, ManaColor, ManaCost,
    ManaSet, Tapped, Term, Types,
};

const COLORLESS: u8 = 1 << ManaColor::Colorless.index();
const GREEN: u8 = 1 << ManaColor::Green.index();

static EXTRA: ManaChange = ManaChange::Adds {
    tapped: Tapped::Your(Filter::Types(Types::LAND)),
    added: Added::Of(ManaSet::one(ManaColor::Colorless)),
    produced: Some(ManaColor::Colorless),
};

/// "Whenever you tap a land for {C}, add an additional {C}."
static MONUMENT: CardDef = card(
    "Test Monument",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana_change(&EXTRA)])],
);

static DOUBLING: ManaChange = ManaChange::Multiplies {
    tapped: Filter::Types(Types::LAND),
    by: 2,
};

/// "If you tap a land for mana, it produces twice as much of that mana instead."
static DOUBLER: CardDef = card(
    "Test Doubler",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana_change(&DOUBLING)])],
);

/// A land whose one ability is `$ability`.
macro_rules! land {
    ($name:expr, $ability:expr) => {
        card(
            $name,
            &[Face::EMPTY.types(Types::LAND).abilities(&[$ability])],
        )
    };
}

/// "{T}: Add {C}{C}."
static TOMB: CardDef = land!("Test Tomb", one_kind(COLORLESS, 2));
/// "{T}: Add {G}."
static GROVE: CardDef = land!("Test Grove", one_kind(GREEN, 1));
/// "{T}: Add {C} or {G}."
static EITHER: CardDef = land!("Test Either", one_kind(COLORLESS | GREEN, 1));
/// "{T}: Add two mana in any combination of {C} and {G}."
static MIX: CardDef = land!(
    "Test Mix",
    Ability::mana_of(
        Cost::TAP,
        &[Term {
            kinds: Kinds::Fixed(COLORLESS | GREEN),
            amount: Amount::Fixed(2),
            uniform: false,
        }]
    )
);
/// "{T}: Add {C}{C} or {G}{G}."
static PAIR: CardDef = land!("Test Pair", one_kind(COLORLESS | GREEN, 2));

/// "{T}: Add `amount` mana of one of `colors`."
const fn one_kind(colors: u8, amount: u8) -> Ability {
    Ability::mana(Cost::TAP, ManaSet { colors, amount })
}

static CARDS: CardTable =
    CardTable::new(&[&MONUMENT, &DOUBLER, &TOMB, &GROVE, &EITHER, &MIX, &PAIR]);

fn game(board: &[&CardDef]) -> (Game, Vec<Slot>) {
    let deck: Vec<_> = [&MONUMENT, &DOUBLER, &TOMB, &GROVE, &EITHER, &MIX, &PAIR]
        .map(|def| (6, def.name))
        .to_vec();
    let mut g = Game::with(&CARDS, &deck, Profile::EXACT);
    let me = g.me;
    // The player may tap for mana at priority with nothing to spend it on.
    g.s.set_profile(Profile {
        taps_mana: crate::facade::PlayerSet::only(me),
        ..Profile::EXACT
    });
    let slots = (board.iter())
        .map(|def| g.give(me, def.name, Zone::Battlefield))
        .collect();
    g.current();
    (g, slots)
}

/// `generic`, `green` and `colorless` mana.
fn cost(generic: u8, green: u8, colorless: u8) -> ManaCost {
    ManaCost::new(generic, [0, 0, 0, 0, green, colorless])
}

/// Whether the solver finds a plan for `cost`, having checked that the reference agrees.
fn payable(g: &mut Game, cost: ManaCost) -> bool {
    g.current();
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
    let found = !plans.is_empty();
    assert_eq!(
        reference::reference_sequences(&g.s, &g.t, g.me, cost),
        Some(found),
        "{cost:?}"
    );
    found
}

#[test]
fn the_type_a_tap_produced_decides_whether_more_is_added() {
    // The most of {G} and of {C} each land makes beside the Monument.
    for (land, green, colorless) in [
        (&TOMB, 0, 3),
        (&GROVE, 1, 0),
        (&EITHER, 1, 2),
        (&MIX, 2, 3),
        (&PAIR, 2, 3),
    ] {
        let (mut g, _) = game(&[&MONUMENT, land]);
        for n in 0..5 {
            assert_eq!(
                payable(&mut g, cost(0, n, 0)),
                n <= green,
                "{} {n}G",
                land.name
            );
            let made = payable(&mut g, cost(0, 0, n));
            assert_eq!(made, n <= colorless, "{} {n}C", land.name);
        }
    }
    // One of each from the mixture still adds one {C}.
    let (mut g, _) = game(&[&MONUMENT, &MIX]);
    assert!(payable(&mut g, cost(0, 1, 2)));
    assert!(!payable(&mut g, cost(0, 2, 1)));
    let (mut g, _) = game(&[&MONUMENT, &PAIR]);
    assert!(!payable(&mut g, cost(0, 1, 1)));
}

#[test]
fn the_solver_agrees_with_the_reference_on_every_small_cost() {
    let boards: &[&[&CardDef]] = &[
        &[&MONUMENT, &EITHER, &GROVE],
        &[&MONUMENT, &MIX, &EITHER],
        &[&MONUMENT, &MONUMENT, &PAIR],
        &[&MONUMENT, &DOUBLER, &EITHER],
        &[&MONUMENT, &DOUBLER, &MIX],
        &[&MONUMENT, &DOUBLER, &TOMB],
    ];
    for board in boards {
        let (mut g, _) = game(board);
        for generic in 0..4 {
            for green in 0..4 {
                for colorless in 0..5 {
                    payable(&mut g, cost(generic, green, colorless));
                }
            }
        }
    }
}

#[test]
fn a_tap_at_priority_adds_more_only_for_the_type_chosen() {
    for (color, green, colorless) in [(ManaColor::Green, 1, 0), (ManaColor::Colorless, 0, 2)] {
        let (mut g, slots) = game(&[&MONUMENT, &EITHER]);
        // The land is offered once for each kind, or once with the kind chosen as it resolves.
        for _ in 0..2 {
            let d = g.current();
            if let Some(at) = mana_option(&d, slots[1], color) {
                g.choose(at);
            }
        }
        let made = g.s.player(g.me).mana().amounts();
        assert_eq!(made, [0, 0, 0, 0, green, colorless], "{color:?}");
    }
}

/// The candidate that taps `land`, or that chooses `color` as what it makes.
fn mana_option(d: &Decision, land: Slot, color: ManaColor) -> Option<crate::facade::Choice> {
    let options: Vec<Opt> = d.candidates.options().collect();
    let exact = options
        .iter()
        .position(|o| matches!(o, Opt::Mana { color: made, .. } if *made == color));
    let taps = || {
        options
            .iter()
            .position(|o| matches!(o, Opt::Activate { slot, .. } if *slot == land))
    };
    exact.or_else(taps).map(crate::facade::Choice::at)
}
