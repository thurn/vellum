//! What the condition of "it enters with counters" reads of the spell that becomes the permanent:
//! the X chosen for it ("If X is 5 or more, it enters with an additional X +1/+1 counters on it"),
//! and whether it was cast from a graveyard for the cost printed for that ("You may cast this card
//! from your graveyard by paying [cost] rather than paying its mana cost. If you do, it enters
//! with two +1/+1 counters on it").

use vellum_card::mana::mana;
use vellum_card::{
    Amount, CastingKind, CastingOption, Castings, Comparison, Condition, CounterKind, FaceIx,
    Filter, ManaCost, Replacement,
};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{Ability, CardDef, Face, Types};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{self, Reason};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

static X_COUNTERS: Replacement = Replacement::enters_with_counters(CounterKind::Charge, &Amount::X);
static ONE_COUNTER: Replacement =
    Replacement::enters_with_counters(CounterKind::Time, &Amount::Fixed(1));
static TWO_OR_MORE: Condition =
    Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(2));

/// {X}: "This artifact enters with X charge counters on it. If X is 2 or more, it enters with an
/// additional X charge counters on it. If X isn't 2 or more, it enters with a time counter on it."
static DOUBLED: CardDef = vellum_card::card(
    "Test Doubled",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        cost: ManaCost::X,
        abilities: &[
            Ability::replacing(&X_COUNTERS),
            Ability::replacing(&X_COUNTERS).only_if(&TWO_OR_MORE),
            Ability::replacing(&ONE_COUNTER).only_if(&Condition::Not(&TWO_OR_MORE)),
        ],
        ..Face::EMPTY
    }],
);

/// {1}: "You may cast this card from your graveyard by paying {2} rather than paying its mana
/// cost. If you do, it enters with a time counter on it."
static RISING: CardDef = vellum_card::card(
    "Test Rising",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        cost: ManaCost::generic(1),
        casting: &[CastingOption::FromGraveyardAlt {
            cost: mana("{2}"),
            parts: &[],
        }],
        abilities: &[
            Ability::replacing(&ONE_COUNTER).only_if(&Condition::Paid(CastingKind::FromGraveyard))
        ],
        ..Face::EMPTY
    }],
);

/// "Once during each of your turns, you may cast a spell from your graveyard."
static PERMISSION: CardDef = vellum_card::card(
    "Test Graveyard Permission",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::cast_from_graveyard_each_turn(&Filter::Any)])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &DOUBLED, &RISING, &PERMISSION]);
const DECK: &Decklist = &[
    (37, LAND.name),
    (1, DOUBLED.name),
    (1, RISING.name),
    (1, PERMISSION.name),
];

const FROM_GRAVEYARD: Castings = Castings::only(0);

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..3 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g
}

fn cast_with(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

/// The condition reads the X of the entering permanent's spell, under "not" too (see CR 107.3m).
#[test]
fn a_condition_on_x_reads_the_x_of_the_spell_that_enters() {
    for (x, charge, time) in [(0_u8, 0, 1), (1, 1, 1), (2, 4, 0), (3, 6, 0)] {
        let mut g = game();
        let slot = g.give(g.me, DOUBLED.name, Zone::Hand);
        g.pick(cast(slot));
        g.pick(Opt::Number(x));
        g.pass_both();
        assert_eq!(g.s.object(slot).zone(), Zone::Battlefield, "X = {x}");
        assert_eq!(
            g.s.counters_of(slot, CounterKind::Charge),
            charge,
            "X = {x}"
        );
        assert_eq!(g.s.counters_of(slot, CounterKind::Time), time, "X = {x}");
    }
}

/// A permanent that was not cast has an X of 0 (see CR 107.3m).
#[test]
fn a_condition_on_x_reads_zero_for_a_permanent_that_was_not_cast() {
    let mut g = game();
    let slot = g.give(g.me, DOUBLED.name, Zone::Hand);
    event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        slot,
        Zone::Battlefield,
        Reason::Effect,
    )
    .unwrap();
    assert_eq!(g.s.counters_of(slot, CounterKind::Charge), 0);
    assert_eq!(g.s.counters_of(slot, CounterKind::Time), 1);
}

#[test]
fn a_card_cast_from_the_graveyard_for_its_other_cost_remembers_that() {
    let mut g = game();
    let slot = g.give(g.me, RISING.name, Zone::Graveyard);
    assert!(index_of(&g.current(), cast_with(slot, Castings::NONE)).is_none());
    g.pick(cast_with(slot, FROM_GRAVEYARD));
    g.pass_both();
    assert_eq!(g.s.counters_of(slot, CounterKind::Time), 1);
    assert!(g.s.memos(slot).paid(CastingKind::FromGraveyard));
}

/// From hand the other cost is not offered. Another permission to cast the card from the graveyard
/// for its mana cost is not the one the counters ask about.
#[test]
fn a_card_cast_for_its_mana_cost_enters_without_the_counters() {
    for zone in [Zone::Hand, Zone::Graveyard] {
        let mut g = game();
        g.give(g.me, PERMISSION.name, Zone::Battlefield);
        let slot = g.give(g.me, RISING.name, zone);
        let offered = index_of(&g.current(), cast_with(slot, FROM_GRAVEYARD)).is_some();
        assert_eq!(offered, zone == Zone::Graveyard);
        g.pick(cast_with(slot, Castings::NONE));
        g.pass_both();
        assert_eq!(g.s.object(slot).zone(), Zone::Battlefield, "{zone:?}");
        assert_eq!(g.s.counters_of(slot, CounterKind::Time), 0, "{zone:?}");
        assert!(!g.s.memos(slot).paid(CastingKind::FromGraveyard));
    }
}
