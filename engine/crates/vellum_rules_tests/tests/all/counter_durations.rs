//! "For as long as [it] has a [kind] counter on it" (`Duration::WhileAffectedHas`, see
//! CR 611.2b), shown with a test card that affects every creature: each creature's own counters
//! keep the effect on it going, an effect that ended does not start again, and one whose
//! duration never starts does nothing.

use super::cast::{Game, cast};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Profile};
use vellum_card::definition::card;
use vellum_card::effect::build::{modify, permanents};
use vellum_card::{Ability, CardDef, CounterKind, Duration, Face, Modification, Types};

/// "For as long as each creature has a luck counter on it, it gets +2/+0."
static CHARM: CardDef = card(
    "Test Charm",
    &[Face {
        types: Types::SORCERY,
        has_mana_cost: true,
        abilities: &[Ability::spell().effect(&modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::ModifyPt(2, 0)],
            Duration::WhileAffectedHas(CounterKind::Luck),
        ))],
        ..Face::EMPTY
    }],
);

static PLAIN: CardDef = card(
    "Test Plain",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&CHARM, &PLAIN]);

/// The state-based checks run, as before any player receives priority.
fn check(g: &mut Game) {
    while crate::facade::sba::check(&mut g.s, &g.t, &mut g.x.events).unwrap() {}
}

fn put(g: &mut Game, slot: Slot, n: u8) {
    let at = g.s.current(g.s.object_ref(slot)).unwrap();
    g.s.add_counters(at, CounterKind::Luck, n, false).unwrap();
    check(g);
}

fn take(g: &mut Game, slot: Slot, n: u8) {
    let at = g.s.current(g.s.object_ref(slot)).unwrap();
    let _ = g.s.remove_counters(at, CounterKind::Luck, n, false);
    check(g);
}

#[test]
fn each_permanents_own_counters_keep_the_effect_on_it_going() {
    let mut g = Game::with(
        &CARDS,
        &[(10, CHARM.name), (10, PLAIN.name)],
        Profile::EXACT,
    );
    let me = g.me;
    let charm = g.give(me, CHARM.name, Zone::Hand);
    let [a, b, bare] = [(); 3].map(|()| g.give(me, PLAIN.name, Zone::Battlefield));
    put(&mut g, a, 2);
    put(&mut g, b, 1);
    g.pick(cast(charm));
    g.pass_both();
    let powers = |g: &Game| [a, b, bare].map(|slot| g.s.power(&g.t, slot));
    // The one with no counter was never affected, and a counter it gets later changes nothing.
    assert_eq!(powers(&g), [3, 3, 1]);
    put(&mut g, bare, 1);
    assert_eq!(powers(&g), [3, 3, 1]);
    // One of two counters gone leaves the effect, and the last ends it on that creature alone.
    take(&mut g, a, 1);
    assert_eq!(powers(&g), [3, 3, 1]);
    take(&mut g, a, 1);
    assert_eq!(powers(&g), [1, 3, 1]);
    // It ended for good.
    put(&mut g, a, 1);
    assert_eq!(powers(&g), [1, 3, 1]);
}
