//! Extort ([CR 702.101a]) and squad ([CR 702.157a]), each on test-only cards: extort's payment
//! as its controller casts a spell, and squad's count paid as its creature is cast and the
//! token copies it makes as the creature enters.
//!
//! [CR 702.101a]: https://yawgatog.com/resources/magic-rules/#R702101a
//! [CR 702.157a]: https://yawgatog.com/resources/magic-rules/#R702157a

use vellum_card::effect::build::{counter, target};
use vellum_card::{CastingKind, CastingOption, mana};

use super::cast::{Game, ISLAND, cast, index_of};
use crate::facade::card::{
    Ability, CardDef, Face, ManaColor, ManaCost, Purpose, TargetKind, TargetSpec, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

/// A 2/2 for {1}{W} with extort (as Syndic of Tithes).
static EXTORTER: CardDef = vellum_card::card(
    "Test Extorter",
    &[Face {
        cost: mana("{1}{W}"),
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::EXTORT],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 1/1 for {1} with "Squad {1}" (as Powder Ganger).
static SQUADDIE: CardDef = vellum_card::card(
    "Test Squaddie",
    &[Face {
        cost: mana("{1}"),
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        casting: &[CastingOption::squad(mana("{1}"))],
        abilities: &[Ability::SQUAD],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A sorcery for {0} that does nothing.
static NOTHING: CardDef = vellum_card::card(
    "Test Copies Nothing",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Counter target spell." for {0}.
static COUNTER: CardDef = vellum_card::card(
    "Test Copies Counter",
    &[Face {
        types: Types::INSTANT,
        cost: ManaCost::NONE,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one(TargetKind::Spell, Filter::Any)])
            .effect(&counter(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&ISLAND, &EXTORTER, &SQUADDIE, &NOTHING, &COUNTER]);

const DECK: &Decklist = &[
    (20, "Test Island"),
    (3, EXTORTER.name),
    (3, SQUADDIE.name),
    (3, NOTHING.name),
    (2, COUNTER.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Adds `n` mana of `color` to my pool.
fn add(g: &mut Game, color: ManaColor, n: u8) {
    let me = g.me;
    let _ = g.s.add_mana(me, None, color, n).unwrap();
}

fn life(g: &Game, seat: Seat) -> i64 {
    g.s.player(seat).life().into()
}

/// The permanents named `name` on `seat`'s battlefield.
fn named(g: &Game, seat: Seat, name: &str) -> Vec<Slot> {
    crate::fixture_slots(g.s.zone(ZoneKey::Of(seat, Zone::Battlefield)))
        .into_iter()
        .filter(|&slot| g.s.definition_name(&g.t, slot) == name)
        .collect()
}

/// Lets the stack resolve, both players passing, answering every extort payment with `pay`,
/// and stops at the first priority after it is empty.
fn resolve(g: &mut Game, pay: bool) {
    while !g.s.stack().is_empty() {
        let d = g.current();
        match d.kind {
            DecisionKind::Priority => {
                let pass = index_of(&d, Opt::Pass).expect("a pass");
                g.choose(pass);
            }
            DecisionKind::YesNo => {
                assert_eq!(d.prompt.purpose, Purpose::MayPay, "{d:?}");
                g.pick(if pay { Opt::Yes } else { Opt::No });
            }
            _ => panic!("unexpected {d:?}"),
        }
    }
}

/// Casts a squad creature and answers the count with `times`, which must be offered.
fn cast_squad(g: &mut Game, times: u8) -> Slot {
    let slot = g.give(g.me, SQUADDIE.name, Zone::Hand);
    g.pick(cast(slot));
    let d = g.current();
    if d.kind == DecisionKind::Mode {
        assert_eq!(d.prompt.purpose, Purpose::Squad, "{d:?}");
        g.pick(Opt::Number(times));
    } else {
        assert_eq!(times, 0, "no squad count was asked");
    }
    slot
}

#[test]
fn extort_drains_each_opponent_before_the_spell_resolves() {
    let mut g = game();
    g.give(g.me, EXTORTER.name, Zone::Battlefield);
    add(&mut g, ManaColor::White, 1);
    let spell = g.give(g.me, NOTHING.name, Zone::Hand);
    g.pick(cast(spell));
    // The trigger is above the spell, so it resolves first.
    assert_eq!(g.s.stack().len(), 2);
    g.pass_both();
    let d = g.current();
    assert_eq!(
        (d.kind, d.prompt.purpose),
        (DecisionKind::YesNo, Purpose::MayPay)
    );
    assert_eq!(d.player, g.me);
    g.pick(Opt::Yes);
    assert_eq!(life(&g, g.them), 19);
    assert_eq!(life(&g, g.me), 21);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
}

#[test]
fn extort_declined_or_unaffordable_changes_no_life() {
    for (mana, pay) in [(1, false), (0, true)] {
        let mut g = game();
        g.give(g.me, EXTORTER.name, Zone::Battlefield);
        add(&mut g, ManaColor::White, mana);
        let spell = g.give(g.me, NOTHING.name, Zone::Hand);
        g.pick(cast(spell));
        resolve(&mut g, pay);
        assert_eq!((life(&g, g.me), life(&g, g.them)), (20, 20), "mana {mana}");
    }
}

#[test]
fn extort_pays_with_black_mana_too() {
    let mut g = game();
    g.give(g.me, EXTORTER.name, Zone::Battlefield);
    add(&mut g, ManaColor::Black, 1);
    let spell = g.give(g.me, NOTHING.name, Zone::Hand);
    g.pick(cast(spell));
    resolve(&mut g, true);
    assert_eq!((life(&g, g.me), life(&g, g.them)), (21, 19));
}

#[test]
fn extort_ignores_the_opponents_spells() {
    let mut g = game();
    g.give(g.me, EXTORTER.name, Zone::Battlefield);
    add(&mut g, ManaColor::White, 1);
    g.main(g.them);
    let spell = g.give(g.them, NOTHING.name, Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(g.s.stack().len(), 1);
    resolve(&mut g, true);
    assert_eq!((life(&g, g.me), life(&g, g.them)), (20, 20));
}

#[test]
fn two_extorts_trigger_and_are_paid_separately() {
    let mut g = game();
    g.give(g.me, EXTORTER.name, Zone::Battlefield);
    g.give(g.me, EXTORTER.name, Zone::Battlefield);
    add(&mut g, ManaColor::White, 2);
    let spell = g.give(g.me, NOTHING.name, Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(g.s.stack().len(), 3);
    resolve(&mut g, true);
    assert_eq!((life(&g, g.me), life(&g, g.them)), (22, 18));
}

#[test]
fn squad_makes_a_token_copy_for_each_payment() {
    for times in 0u8..=2 {
        let mut g = game();
        add(&mut g, ManaColor::Colorless, 3);
        let squaddie = cast_squad(&mut g, times);
        // "If it was kicked" does not see squad: its cost is no kicker cost.
        resolve(&mut g, true);
        let all = named(&g, g.me, SQUADDIE.name);
        assert_eq!(all.len(), usize::from(times) + 1, "paid {times} times");
        assert!(all.contains(&squaddie));
        let tokens: Vec<Slot> = all
            .iter()
            .copied()
            .filter(|&slot| g.s.object(slot).is_token())
            .collect();
        assert_eq!(tokens.len(), usize::from(times));
        assert!(!g.s.paid(squaddie, CastingKind::Kicker));
        // A token was not cast and remembers no payment, so its squad trigger makes nothing.
        for token in tokens {
            assert_eq!(g.s.times_kicked(token), 0);
        }
    }
}

#[test]
fn squad_asks_only_what_mana_can_pay() {
    let mut g = game();
    add(&mut g, ManaColor::Colorless, 3);
    let slot = g.give(g.me, SQUADDIE.name, Zone::Hand);
    g.pick(cast(slot));
    let d = g.current();
    assert_eq!(
        (d.kind, d.prompt.purpose),
        (DecisionKind::Mode, Purpose::Squad)
    );
    let offered: Vec<Opt> = d.candidates.options().collect();
    assert_eq!(
        offered,
        vec![Opt::Number(0), Opt::Number(1), Opt::Number(2)]
    );
}

#[test]
fn a_countered_squad_spell_makes_no_tokens() {
    let mut g = game();
    add(&mut g, ManaColor::Colorless, 3);
    let squaddie = cast_squad(&mut g, 2);
    let counterspell = g.give(g.them, COUNTER.name, Zone::Hand);
    let pass = index_of(&g.current(), Opt::Pass).expect("a pass");
    g.choose(pass);
    g.pick(cast(counterspell));
    resolve(&mut g, true);
    assert_eq!(g.s.object(squaddie).zone(), Zone::Graveyard);
    assert!(named(&g, g.me, SQUADDIE.name).is_empty());
}

#[test]
fn squad_tokens_are_not_cast() {
    let mut g = game();
    g.give(g.me, EXTORTER.name, Zone::Battlefield);
    add(&mut g, ManaColor::Colorless, 3);
    cast_squad(&mut g, 2);
    add(&mut g, ManaColor::White, 1);
    // Only the squad spell triggers extort; its two tokens enter uncast.
    resolve(&mut g, true);
    assert_eq!(named(&g, g.me, SQUADDIE.name).len(), 3);
    assert_eq!((life(&g, g.me), life(&g, g.them)), (21, 19));
}
