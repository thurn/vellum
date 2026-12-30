//! Spells that cost less for each +1/+1 counter their caster removes from among creatures they
//! control as an additional cost (see CR 601.2b, CR 601.2f and CR 601.2h): the number is announced
//! before the cost is known, the counters are picked as it is paid, and the mana abilities that pay
//! for the rest must leave them.

use vellum_card::prelude::*;

use super::cast::{Game, index_of};
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Decision, Decklist, Opt, Payment, Profile};
use vellum_card::{Castings, FaceIx};

const PLUS: CounterKind = CounterKind::PlusOne;

static FOREST: CardDef = card(
    "Test Forest",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])],
);

static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY
        .cost(mana("{G}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);

/// "{T}: Add {G}."
static ELF: CardDef = card(
    "Test Elf",
    &[Face::EMPTY
        .cost(mana("{G}"))
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])],
);

/// "Remove a +1/+1 counter from this creature: Add {G}."
static WELL: CardDef = card(
    "Test Well",
    &[Face::EMPTY
        .cost(mana("{G}"))
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::mana(
            Cost::of_parts(&[CostPart::remove(PLUS)]),
            ManaSet::one(ManaColor::Green),
        )])],
);

static CHARM: CardDef = card(
    "Test Charm",
    &[Face::EMPTY.cost(mana("{G}")).types(Types::ARTIFACT)],
);

/// "{4}{G}: each counter takes {2} off."
static TITAN: CardDef = card(
    "Test Titan",
    &[Face::EMPTY
        .cost(mana("{4}{G}"))
        .types(Types::CREATURE)
        .power_toughness(5, 5)
        .casting(&[CastingOption::RemoveCountersForReduction {
            counter: &Cost::of_parts(&[CostPart::remove_counter_from(PLUS, creature())]),
            generic: 2,
        }])],
);

/// [`TITAN`] with convoke.
static CHOIR: CardDef = card(
    "Test Choir",
    &[Face::EMPTY
        .cost(mana("{4}{G}"))
        .types(Types::CREATURE)
        .power_toughness(5, 5)
        .keywords(Keywords::CONVOKE)
        .casting(&[CastingOption::RemoveCountersForReduction {
            counter: &Cost::of_parts(&[CostPart::remove_counter_from(PLUS, creature())]),
            generic: 2,
        }])],
);

/// "Creature spells you cast have emerge. The emerge cost is equal to their mana cost."
static HERALD: CardDef = card(
    "Test Herald",
    &[Face::EMPTY
        .cost(mana("{2}"))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spells_have_emerge(
            Players::You,
            creature(),
        ))])],
);

static CARDS: CardTable =
    CardTable::new(&[&FOREST, &BEAR, &ELF, &WELL, &CHARM, &TITAN, &CHOIR, &HERALD]);

const DECK: &Decklist = &[
    (10, "Test Forest"),
    (8, "Test Bear"),
    (4, "Test Elf"),
    (4, "Test Well"),
    (4, "Test Charm"),
    (4, "Test Titan"),
    (4, "Test Choir"),
    (2, "Test Herald"),
];

/// A game with `forests` lands and the `permanents` with that many +1/+1 counters each, and a
/// Titan in hand.
fn with(forests: usize, permanents: &[(&CardDef, u8)]) -> (Game, Vec<Slot>, Slot) {
    let profile = Profile {
        payment: Payment::KeepMostPayable,
        ..Profile::EXACT
    };
    let mut g = Game::with(&CARDS, DECK, profile);
    for _ in 0..forests {
        g.give(g.me, FOREST.name, Zone::Battlefield);
    }
    let slots = (permanents.iter())
        .map(|&(def, counters)| {
            let slot = g.give(g.me, def.name, Zone::Battlefield);
            put(&mut g, slot, counters);
            slot
        })
        .collect();
    let titan = g.give(g.me, TITAN.name, Zone::Hand);
    (g, slots, titan)
}

fn put(g: &mut Game, slot: Slot, counters: u8) {
    if counters > 0 {
        g.s.board().set_counters(slot, PLUS, counters).unwrap();
    }
}

fn cast(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    }
}

fn numbers(d: &Decision) -> Vec<u8> {
    assert_eq!(d.prompt.purpose, Purpose::RemoveCountersForReduction);
    assert_eq!(d.prompt.counter_kind(), Some(PLUS));
    (0..=u8::MAX)
        .filter(|&n| index_of(d, Opt::Number(n)).is_some())
        .collect()
}

fn castable(forests: usize, permanents: &[(&CardDef, u8)]) -> bool {
    let (mut g, _, titan) = with(forests, permanents);
    index_of(&g.current(), cast(titan)).is_some()
}

#[test]
fn the_counters_make_the_spell_castable() {
    assert!(castable(5, &[]));
    assert!(!castable(4, &[]));
    assert!(!castable(4, &[(&BEAR, 0)]));
    assert!(castable(3, &[(&BEAR, 1)]));
    assert!(!castable(2, &[(&BEAR, 1)]));
    assert!(castable(1, &[(&BEAR, 2)]));
    // Only the generic mana comes off.
    assert!(!castable(0, &[(&BEAR, 9)]));
}

#[test]
fn only_counters_on_your_creatures_count() {
    assert!(!castable(3, &[(&CHARM, 2)]));
    let (mut g, _, titan) = with(3, &[]);
    let theirs = g.give(g.them, BEAR.name, Zone::Battlefield);
    put(&mut g, theirs, 3);
    assert!(index_of(&g.current(), cast(titan)).is_none());
}

#[test]
fn only_numbers_that_leave_it_payable_are_offered() {
    let (mut g, slots, titan) = with(3, &[(&BEAR, 4)]);
    g.pick(cast(titan));
    // {4}{G} from three lands needs one counter, and more than the generic mana may go too.
    assert_eq!(numbers(&g.current()), [1, 2, 3, 4]);
    g.pick(Opt::Number(4));
    assert_eq!(g.s.counters_of(slots[0], PLUS), 0);
    assert_eq!(g.s.object(titan).zone(), Zone::Stack);
    let tapped =
        g.s.battlefield()
            .iter()
            .filter(|&&slot| g.s.object(slot).is_tapped());
    assert_eq!(tapped.count(), 1, "only the {{G}} is left to pay");
}

#[test]
fn no_counter_need_be_removed() {
    let (mut g, slots, titan) = with(5, &[(&BEAR, 2)]);
    g.pick(cast(titan));
    assert_eq!(numbers(&g.current()), [0, 1, 2]);
    g.pick(Opt::Number(0));
    assert_eq!(g.s.counters_of(slots[0], PLUS), 2);
    assert_eq!(g.s.object(titan).zone(), Zone::Stack);
}

#[test]
fn the_caster_picks_where_each_counter_comes_from() {
    let (mut g, slots, titan) = with(1, &[(&BEAR, 2), (&ELF, 1), (&BEAR, 1)]);
    g.pick(cast(titan));
    g.pick(Opt::Number(2));
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::RemoveCountersAmong);
    assert_eq!(d.len(), 3, "{d:?}");
    g.pick_object(slots[0]);
    g.pick_object(slots[2]);
    let left: Vec<_> = slots.iter().map(|&s| g.s.counters_of(s, PLUS)).collect();
    assert_eq!(left, [1, 1, 0]);
    assert_eq!(g.current().prompt.purpose, Purpose::Priority);
    g.pass_both();
    assert_eq!(g.s.object(titan).zone(), Zone::Battlefield);
}

/// A creature that taps for mana gives up its counter all the same, as removing it needs no
/// untapped creature.
#[test]
fn a_creature_that_taps_for_the_spell_still_gives_its_counter() {
    let (mut g, slots, titan) = with(2, &[(&ELF, 1)]);
    g.pick(cast(titan));
    // One counter is the only number that pays, so it is not asked for.
    assert!(g.s.object(slots[0]).is_tapped());
    assert_eq!(g.s.counters_of(slots[0], PLUS), 0);
}

/// "A player can't pay a cost without having the necessary resources to pay it fully" (see CR
/// 118.3): a counter removed for mana is not there to lower the cost.
#[test]
fn a_counter_spent_for_mana_is_not_also_removed_for_the_cost() {
    assert!(!castable(0, &[(&WELL, 2)]));
    let (mut g, slots, titan) = with(0, &[(&WELL, 3)]);
    g.pick(cast(titan));
    // Two take {4} off, and the third makes the {G}: three would leave none for it.
    let d = g.current();
    if d.prompt.purpose == Purpose::RemoveCountersForReduction {
        assert_eq!(numbers(&d), [2]);
        g.pick(Opt::Number(2));
    }
    assert_eq!(g.s.counters_of(slots[0], PLUS), 0);
    assert_eq!(g.s.object(titan).zone(), Zone::Stack);
}

/// The creatures tapped for convoke keep their counters, and a creature elsewhere that could spend
/// its own counter for mana changes nothing.
#[test]
fn convoke_and_counters_pay_together() {
    let bears: [(&CardDef, u8); 3] = [(&BEAR, 1), (&BEAR, 1), (&BEAR, 0)];
    for well in [false, true] {
        let (mut g, _, _) = with(1, &bears);
        if well {
            g.give(g.them, WELL.name, Zone::Battlefield);
        }
        let choir = g.give(g.me, CHOIR.name, Zone::Hand);
        // {4}{G}: a Forest, two or three Bears and at least one counter.
        g.pick(cast(choir));
        assert_eq!(numbers(&g.current()), [1, 2], "with a Well: {well}");
    }
}

/// The emerge cast sacrifices a creature of mana value 1, which takes {1} off beside the counters.
#[test]
fn a_given_emerge_cost_and_counters_lower_the_cost_together() {
    let emerges = |forests: usize, permanents: &[(&CardDef, u8)]| {
        let mut with_herald = vec![(&HERALD, 0)];
        with_herald.extend_from_slice(permanents);
        let (mut g, _, titan) = with(forests, &with_herald);
        let d = g.current();
        let emerge = d.candidates.options().find(|option| {
            matches!(option, Opt::Cast { slot, costs, .. }
                if *slot == titan && *costs != Castings::NONE)
        });
        (g, emerge)
    };
    // {4}{G} less {1} for the Bear and {2} for each counter.
    assert!(emerges(1, &[(&BEAR, 1)]).1.is_none());
    let (mut g, emerge) = emerges(2, &[(&BEAR, 1)]);
    g.pick(emerge.expect("two Forests, the Bear and its counter"));
    assert_eq!(g.current().prompt.purpose, Purpose::Priority);
    assert_eq!(g.s.stack().len(), 1);
    // With emerge alone enough, no counter need go.
    let (mut g, emerge) = emerges(4, &[(&BEAR, 1)]);
    g.pick(emerge.expect("four Forests and the Bear"));
    assert_eq!(numbers(&g.current()), [0, 1]);
}
