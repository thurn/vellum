//! Amplify and tribute, with test-only cards: the cards from the hand a creature reveals as it
//! enters for counters, and the counters an opponent may put on it, which its "if tribute
//! wasn't paid" ability reads.
//!
//! Implements: none. Exercises CR 702.38 (amplify) and CR 702.104 (tribute).

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use super::countdowns::settle;
use crate::facade::card::Purpose;
use crate::facade::{CardTable, Decision, DecisionKind, Decklist, Opt, Profile, Slot};

const fn creature(power: i8, toughness: i8, subtypes: &'static [Subtype]) -> Face {
    Face {
        types: Types::CREATURE,
        subtypes: vellum_card::SubtypeWords::new(Subtypes::of(subtypes)),
        power: Some(power),
        toughness: Some(toughness),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

/// A 2/2 Bird Soldier with amplify 1, the shape of Aven Warhawk.
static AMPLIFIER: CardDef = card(
    "Test Amplifier",
    &[Face {
        abilities: &[Ability::amplify(1)],
        ..creature(2, 2, &[Subtype::Bird, Subtype::Soldier])
    }],
);

static SOLDIER: CardDef = card("Test Soldier", &[creature(2, 1, &[Subtype::Soldier])]);

static ELK: CardDef = card("Test Elk", &[creature(2, 1, &[Subtype::Elk])]);

/// A changeling, which is every creature type (CR 702.73a).
static CHANGELING: CardDef = card(
    "Test Changeling",
    &[Face {
        keywords: Keywords::CHANGELING,
        subtypes: vellum_card::SubtypeWords::new(Subtypes::every(Types::CREATURE)),
        ..creature(2, 2, &[])
    }],
);

/// "If tribute wasn't paid, it gains haste until end of turn."
static TRIBUTE_HASTE: Effect = modify(
    Objects::This,
    &[Modification::AddKeywords(Keywords::HASTE)],
    Duration::EndOfTurn,
);

/// A 5/5 Cyclops with tribute 3 and a haste trigger, the shape of Thunder Brute.
static TRIBUTER: CardDef = card(
    "Test Tributer",
    &[Face {
        abilities: &[
            Ability::tribute(3),
            Ability::triggered(&Trigger::ENTERS)
                .only_if(&Condition::TributeNotPaid)
                .effect(&TRIBUTE_HASTE),
        ],
        ..creature(5, 5, &[Subtype::Cyclops])
    }],
);

static CARDS: CardTable =
    CardTable::new(&[&LAND, &AMPLIFIER, &SOLDIER, &ELK, &CHANGELING, &TRIBUTER]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (3, "Test Amplifier"),
    (4, "Test Soldier"),
    (4, "Test Elk"),
    (2, "Test Changeling"),
    (2, "Test Tributer"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Casts the card named `name` from `me`'s hand and passes until it resolves or asks.
fn cast_named(g: &mut Game, name: &str) -> Slot {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(cast(slot));
    g.pass_both();
    slot
}

fn plus_ones(g: &Game, slot: Slot) -> u32 {
    g.s.counters_of(slot, CounterKind::PlusOne).into()
}

fn hasty(g: &mut Game, slot: Slot) -> bool {
    let _ = g.current();
    g.s.derived(slot).keywords.contains(Keywords::HASTE)
}

/// The open amplify question.
fn reveal_question(g: &mut Game) -> Decision {
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::ChooseUpTo, "{d:?}");
    assert_eq!(d.prompt.purpose, Purpose::Amplify, "{d:?}");
    d
}

fn offers(d: &Decision, slot: Slot) -> bool {
    (0..d.len())
        .any(|i| d.candidates.option(crate::facade::Choice(i as u16)) == Some(Opt::Object(slot)))
}

/// The names of the cards the question offers. Identical cards are offered as one option, so a
/// test compares names rather than slots.
fn offered_names(g: &Game, d: &Decision) -> Vec<String> {
    (0..d.len())
        .filter_map(
            |i| match d.candidates.option(crate::facade::Choice(i as u16)) {
                Some(Opt::Object(slot)) => Some(slot),
                _ => None,
            },
        )
        .map(|slot| g.s.definition_name(&g.t, slot).to_owned())
        .collect()
}

fn hand_size(g: &Game) -> usize {
    g.s.zone(crate::facade::state::ZoneKey::Of(g.me, Zone::Hand))
        .count() as usize
}

#[test]
fn amplify_reveals_only_cards_that_share_a_creature_type() {
    let mut g = game();
    g.give(g.me, SOLDIER.name, Zone::Hand);
    g.give(g.me, ELK.name, Zone::Hand);
    g.give(g.me, CHANGELING.name, Zone::Hand);
    let amplifier = cast_named(&mut g, AMPLIFIER.name);
    let held = hand_size(&g);
    let d = reveal_question(&mut g);
    let names = offered_names(&g, &d);
    assert!(
        names.contains(&SOLDIER.name.to_owned()),
        "a Soldier shares a type: {names:?}"
    );
    assert!(
        names.contains(&CHANGELING.name.to_owned()),
        "a changeling shares every type: {names:?}"
    );
    assert!(
        !names.contains(&ELK.name.to_owned()),
        "an Elk shares none: {names:?}"
    );
    assert!(!offers(&d, amplifier), "it can't reveal itself: {d:?}");
    assert_eq!(d.prompt.count, 1, "N, the counters for each card: {d:?}");
    let soldier = (0..d.len())
        .filter_map(
            |i| match d.candidates.option(crate::facade::Choice(i as u16)) {
                Some(Opt::Object(slot)) => Some(slot),
                _ => None,
            },
        )
        .find(|&slot| g.s.definition_name(&g.t, slot) == SOLDIER.name)
        .expect("a Soldier offered");
    g.pick(Opt::Object(soldier));
    let d = reveal_question(&mut g);
    let changeling = (0..d.len())
        .filter_map(
            |i| match d.candidates.option(crate::facade::Choice(i as u16)) {
                Some(Opt::Object(slot)) => Some(slot),
                _ => None,
            },
        )
        .find(|&slot| g.s.definition_name(&g.t, slot) == CHANGELING.name)
        .expect("a changeling offered");
    g.pick(Opt::Object(changeling));
    if g.current().prompt.purpose == Purpose::Amplify {
        g.pick(Opt::Done);
    }
    settle(&mut g);
    assert_eq!(plus_ones(&g, amplifier), 2);
    assert_eq!(hand_size(&g), held, "revealed cards stay in the hand");
}

#[test]
fn amplify_revealing_nothing_adds_no_counters() {
    let mut g = game();
    g.give(g.me, SOLDIER.name, Zone::Hand);
    let amplifier = cast_named(&mut g, AMPLIFIER.name);
    reveal_question(&mut g);
    g.pick(Opt::Done);
    settle(&mut g);
    assert_eq!(plus_ones(&g, amplifier), 0);
}

/// Put onto the battlefield from the hand, the card is still in the hand as it chooses, and
/// it can't reveal itself (CR 702.38a). A second copy of it can be revealed.
#[test]
fn amplify_from_the_hand_cannot_reveal_itself() {
    let mut g = game();
    let other = g.give(g.me, AMPLIFIER.name, Zone::Hand);
    let amplifier = g.give(g.me, AMPLIFIER.name, Zone::Hand);
    let mut sink = crate::facade::replacement::event::Sink::off();
    sink.asking.begin(&[], true).unwrap();
    let stopped = crate::facade::replacement::event::move_one_by(
        &mut g.s,
        &g.t,
        &mut sink,
        g.me,
        amplifier,
        Zone::Battlefield,
        crate::facade::replacement::event::Reason::Effect,
    );
    assert!(stopped.is_err(), "the reveal is asked");
    let d = sink.asking.end().expect("the amplify question");
    assert_eq!(d.prompt.purpose, Purpose::Amplify, "{d:?}");
    assert!(!offers(&d, amplifier), "{d:?}");
    let _ = other;
    assert!(
        offered_names(&g, &d).contains(&AMPLIFIER.name.to_owned()),
        "another copy of it in the hand can be revealed: {:?} {d:?}",
        offered_names(&g, &d)
    );
}

#[test]
fn tribute_is_asked_of_the_opponent_and_paid() {
    let mut g = game();
    let tributer = cast_named(&mut g, TRIBUTER.name);
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::Tribute, "{d:?}");
    assert_eq!(d.kind, DecisionKind::YesNo, "{d:?}");
    assert_eq!(d.player, g.them, "the opponent decides: {d:?}");
    assert_eq!(d.prompt.count, 3, "{d:?}");
    g.pick(Opt::Yes);
    assert!(
        g.s.triggers().is_empty() && g.s.stack().is_empty(),
        "tribute was paid, so the ability does not trigger"
    );
    settle(&mut g);
    assert_eq!(plus_ones(&g, tributer), 3);
    assert!(g.s.tribute_paid(tributer));
    assert!(!hasty(&mut g, tributer));
}

#[test]
fn tribute_declined_triggers_and_gives_haste() {
    let mut g = game();
    let tributer = cast_named(&mut g, TRIBUTER.name);
    g.pick(Opt::No);
    settle(&mut g);
    assert_eq!(plus_ones(&g, tributer), 0);
    assert!(!g.s.tribute_paid(tributer));
    assert!(hasty(&mut g, tributer));
}

/// Fanatic of Xenagos's ruling: the triggered ability resolves even if the creature has left
/// the battlefield, and does nothing to it.
#[test]
fn tribute_trigger_resolves_after_the_creature_left() {
    let mut g = game();
    let tributer = cast_named(&mut g, TRIBUTER.name);
    g.pick(Opt::No);
    while g.s.stack().is_empty() {
        let _ = g.current();
        g.choose(crate::facade::Choice(0));
    }
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        tributer,
        Zone::Graveyard,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
    settle(&mut g);
    assert!(g.s.stack().is_empty() && g.s.triggers().is_empty());
}
