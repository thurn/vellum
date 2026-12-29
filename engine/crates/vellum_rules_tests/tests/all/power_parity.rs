//! `Stat::PowerParity` (zero for even power, one for odd) compared against `ChosenKind::Parity`,
//! `Duration::WhileAffectedHas(CounterKind::Saurian)` for type/color/base-stats, and study
//! counters counted on resolution across separate copies of an enchantment.

use super::cast::{Game, cast};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Opt, Profile};
use vellum_card::definition::card;
use vellum_card::effect::build::{
    choose_value, creature, modify, permanents, return_to_hand, sequence, this, you,
};
use vellum_card::{
    Ability, Amount, CardDef, ChosenKind, Colors, Cost, CounterKind, Duration, Face, LayerSpec,
    Modification, Stat, Subtype, SubtypeWords, Subtypes, Types,
};

/// Instant that chooses odd or even and returns each creature with power of that quality.
static BOUNCE_PARITY: CardDef = card(
    "Test Bounce Parity",
    &[Face {
        types: Types::INSTANT,
        has_mana_cost: true,
        abilities: &[Ability::spell().effect(&sequence(&[
            choose_value(you(), ChosenKind::Parity),
            return_to_hand(permanents(Filter::All(&[
                creature(),
                Filter::ChosenNumberIs(&[Stat::PowerParity]),
            ]))),
        ]))],
        ..Face::EMPTY
    }],
);

/// Instant that tries to filter by `Stat::PowerParity` without choosing a parity first.
static BOUNCE_NO_CHOICE: CardDef = card(
    "Test Bounce No Choice",
    &[Face {
        types: Types::INSTANT,
        has_mana_cost: true,
        abilities: &[
            Ability::spell().effect(&return_to_hand(permanents(Filter::All(&[
                creature(),
                Filter::ChosenNumberIs(&[Stat::PowerParity]),
            ])))),
        ],
        ..Face::EMPTY
    }],
);

/// Enchantment that shrinks all creatures by -2/-0 to test negative power parity.
static SHRINK_TWO: CardDef = card(
    "Test Shrink Two",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: permanents(creature()),
            condition: None,
            modifications: &[Modification::ModifyPt(-2, 0)],
        })],
        ..Face::EMPTY
    }],
);

/// Sorcery that puts a saurian counter on every creature and makes it a green 5/5 Dinosaur for as
/// long as it has a saurian counter on it.
static SAURIAN_SHIFT: CardDef = card(
    "Test Saurian Shift",
    &[Face {
        types: Types::SORCERY,
        has_mana_cost: true,
        abilities: &[Ability::spell().effect(&modify(
            permanents(creature()),
            &[
                Modification::SetColors(Colors::GREEN),
                Modification::SetSubtype(Subtype::Dinosaur),
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
            ],
            Duration::WhileAffectedHas(CounterKind::Saurian),
        ))],
        ..Face::EMPTY
    }],
);

/// Enchantment whose activated ability puts a number of +1/+1 counters on every creature equal to
/// the number of study counters on itself at resolution time.
static STUDY_GRANT: CardDef = card(
    "Test Study Grant",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::activated(Cost::NONE).effect(&vellum_card::Effect::AddCounters {
                objects: permanents(creature()),
                kind: CounterKind::PlusOne,
                count: Amount::Counters(this(), CounterKind::Study),
            }),
        ],
        ..Face::EMPTY
    }],
);

static ZERO: CardDef = card(
    "Test Zero",
    &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(2),
        ..Face::EMPTY
    }],
);

static ONE: CardDef = card(
    "Test One",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(3),
        ..Face::EMPTY
    }],
);

static TWO: CardDef = card(
    "Test Two",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        ..Face::EMPTY
    }],
);

static WIZARD: CardDef = card(
    "Test Wizard",
    &[Face {
        types: Types::CREATURE,
        colors: Colors::BLUE.union(Colors::WHITE),
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Human, Subtype::Wizard])),
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &super::LAND,
    &BOUNCE_PARITY,
    &BOUNCE_NO_CHOICE,
    &SHRINK_TWO,
    &SAURIAN_SHIFT,
    &STUDY_GRANT,
    &ZERO,
    &ONE,
    &TWO,
    &WIZARD,
]);

fn check(g: &mut Game) {
    while crate::facade::sba::check(&mut g.s, &g.t, &mut g.x.events).unwrap() {}
}

fn put(g: &mut Game, slot: Slot, kind: CounterKind, n: u8) {
    let at = g.s.current(g.s.object_ref(slot)).unwrap();
    g.s.add_counters(at, kind, n, false).unwrap();
    check(g);
}

fn take(g: &mut Game, slot: Slot, kind: CounterKind, n: u8) {
    let at = g.s.current(g.s.object_ref(slot)).unwrap();
    let _ = g.s.remove_counters(at, kind, n, false);
    check(g);
}

#[test]
fn power_parity_even_matches_zero_negative_even_and_changed_power() {
    let mut g = Game::with(
        &CARDS,
        &[
            (4, BOUNCE_PARITY.name),
            (4, SHRINK_TWO.name),
            (4, ZERO.name),
            (4, ONE.name),
            (4, TWO.name),
        ],
        Profile::EXACT,
    );
    let me = g.me;
    let spell = g.give(me, BOUNCE_PARITY.name, Zone::Hand);
    let zero_to_neg_two = g.give(me, ZERO.name, Zone::Battlefield);
    let one_to_neg_one = g.give(me, ONE.name, Zone::Battlefield);
    let two_to_zero = g.give(me, TWO.name, Zone::Battlefield);
    let one_plus_one = g.give(me, ONE.name, Zone::Battlefield);
    put(&mut g, one_plus_one, CounterKind::PlusOne, 2); // 1 - 2 + 2 = 1 (odd)
    g.give(me, SHRINK_TWO.name, Zone::Battlefield);
    g.current();
    assert_eq!(g.s.power(&g.t, zero_to_neg_two), -2);
    assert_eq!(g.s.power(&g.t, one_to_neg_one), -1);
    assert_eq!(g.s.power(&g.t, two_to_zero), 0);
    assert_eq!(g.s.power(&g.t, one_plus_one), 1);

    g.pick(cast(spell));
    g.pass_both();
    // Choose Even (catalog index 1 in PARITIES = ["Odd", "Even"]).
    g.pick(Opt::Number(1));
    g.pass_both();
    // -2 and 0 are even (bounced); -1 and 1 are odd (stay).
    assert_eq!(g.s.object(zero_to_neg_two).zone(), Zone::Hand);
    assert_eq!(g.s.object(two_to_zero).zone(), Zone::Hand);
    assert_eq!(g.s.object(one_to_neg_one).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(one_plus_one).zone(), Zone::Battlefield);
}

#[test]
fn power_parity_odd_matches_negative_odd_and_no_choice_matches_nothing() {
    let mut g = Game::with(
        &CARDS,
        &[
            (4, BOUNCE_PARITY.name),
            (4, BOUNCE_NO_CHOICE.name),
            (4, SHRINK_TWO.name),
            (4, ZERO.name),
            (4, ONE.name),
            (4, TWO.name),
        ],
        Profile::EXACT,
    );
    let me = g.me;
    let no_choice = g.give(me, BOUNCE_NO_CHOICE.name, Zone::Hand);
    let spell = g.give(me, BOUNCE_PARITY.name, Zone::Hand);
    let zero_to_neg_two = g.give(me, ZERO.name, Zone::Battlefield);
    let one_to_neg_one = g.give(me, ONE.name, Zone::Battlefield);
    let two_to_zero = g.give(me, TWO.name, Zone::Battlefield);
    g.give(me, SHRINK_TWO.name, Zone::Battlefield);
    g.current();

    // Without choosing a parity, there is no default: nothing is returned.
    g.pick(cast(no_choice));
    g.pass_both();
    assert_eq!(g.s.object(zero_to_neg_two).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(one_to_neg_one).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(two_to_zero).zone(), Zone::Battlefield);

    // Choose Odd (catalog index 0 in PARITIES = ["Odd", "Even"]).
    g.pick(cast(spell));
    g.pass_both();
    g.pick(Opt::Number(0));
    g.pass_both();
    assert_eq!(g.s.object(one_to_neg_one).zone(), Zone::Hand);
    assert_eq!(g.s.object(zero_to_neg_two).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(two_to_zero).zone(), Zone::Battlefield);
}

#[test]
fn saurian_counter_duration_sets_type_color_stats_and_ends_permanently() {
    let mut g = Game::with(
        &CARDS,
        &[(4, SAURIAN_SHIFT.name), (4, WIZARD.name)],
        Profile::EXACT,
    );
    let me = g.me;
    let shift = g.give(me, SAURIAN_SHIFT.name, Zone::Hand);
    let shifted = g.give(me, WIZARD.name, Zone::Battlefield);
    let bare = g.give(me, WIZARD.name, Zone::Battlefield);
    put(&mut g, shifted, CounterKind::Saurian, 2);

    g.pick(cast(shift));
    g.pass_both();
    g.current();

    // Shifted is green only, Dinosaur (not Human/Wizard), 5/5. Bare is untouched.
    assert_eq!(g.s.colors(&g.t, shifted), Colors::GREEN);
    assert!(g.s.has_subtype(&g.t, shifted, Subtype::Dinosaur));
    assert!(!g.s.has_subtype(&g.t, shifted, Subtype::Human));
    assert!(!g.s.has_subtype(&g.t, shifted, Subtype::Wizard));
    assert_eq!(
        (g.s.power(&g.t, shifted), g.s.toughness(&g.t, shifted)),
        (5, 5)
    );
    assert_eq!(g.s.colors(&g.t, bare), Colors::BLUE.union(Colors::WHITE));
    assert_eq!((g.s.power(&g.t, bare), g.s.toughness(&g.t, bare)), (1, 1));

    // Removing one of two counters keeps the effect; removing the last ends it.
    take(&mut g, shifted, CounterKind::Saurian, 1);
    assert_eq!(
        (g.s.power(&g.t, shifted), g.s.toughness(&g.t, shifted)),
        (5, 5)
    );
    take(&mut g, shifted, CounterKind::Saurian, 1);
    g.current();
    assert_eq!(g.s.colors(&g.t, shifted), Colors::BLUE.union(Colors::WHITE));
    assert!(g.s.has_subtype(&g.t, shifted, Subtype::Human));
    assert!(g.s.has_subtype(&g.t, shifted, Subtype::Wizard));
    assert!(!g.s.has_subtype(&g.t, shifted, Subtype::Dinosaur));
    assert_eq!(
        (g.s.power(&g.t, shifted), g.s.toughness(&g.t, shifted)),
        (1, 1)
    );

    // Putting a saurian counter back later does not restart the ended effect.
    put(&mut g, shifted, CounterKind::Saurian, 1);
    g.current();
    assert_eq!(g.s.colors(&g.t, shifted), Colors::BLUE.union(Colors::WHITE));
    assert!(!g.s.has_subtype(&g.t, shifted, Subtype::Dinosaur));
    assert_eq!(
        (g.s.power(&g.t, shifted), g.s.toughness(&g.t, shifted)),
        (1, 1)
    );
}

#[test]
fn study_counters_are_counted_on_resolution_for_each_copy() {
    let mut g = Game::with(
        &CARDS,
        &[(20, super::LAND.name), (4, STUDY_GRANT.name), (4, ONE.name)],
        Profile::EXACT,
    );
    let me = g.me;
    let body = g.give(me, ONE.name, Zone::Battlefield);
    let first = g.give(me, STUDY_GRANT.name, Zone::Battlefield);
    let second = g.give(me, STUDY_GRANT.name, Zone::Battlefield);
    put(&mut g, first, CounterKind::Study, 3);
    put(&mut g, second, CounterKind::Study, 1);
    g.main(me);

    // Put the first copy's ability on the stack, then remove a study counter before it resolves.
    let d = g.current();
    let first_idx = (0..d.len())
        .map(|i| crate::facade::Choice(i as u16))
        .find(|&c| {
            matches!(
                d.candidates.option(c),
                Some(Opt::Activate { slot, .. }) if slot == first
            )
        })
        .unwrap_or_else(|| panic!("activate first not offered in {d:?}"));
    g.choose(first_idx);
    take(&mut g, first, CounterKind::Study, 1);
    g.pass_both();
    assert_eq!(g.s.counters_of(body, CounterKind::PlusOne), 2);

    // The second copy counts its own study counters independently (1 more, total 3).
    let d = g.current();
    let second_idx = (0..d.len())
        .map(|i| crate::facade::Choice(i as u16))
        .find(|&c| {
            matches!(
                d.candidates.option(c),
                Some(Opt::Activate { slot, .. }) if slot == second
            )
        })
        .unwrap_or_else(|| panic!("activate second not offered in {d:?}"));
    g.choose(second_idx);
    g.pass_both();
    assert_eq!(g.s.counters_of(body, CounterKind::PlusOne), 3);
}
