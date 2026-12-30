//! "Attacking creatures banded with this creature gain trample until end of turn.": the other
//! members of its band (see CR 702.22), fixed as the ability resolves (see CR 611.2c).

use vellum_card::{Cost, Effect, Keywords, Modification};

use super::chosen_hand_size::Table;
use crate::LAND;
use crate::facade::card::{Ability, CardDef, Face, Objects, Types};
use crate::facade::filter::Filter;
use crate::facade::ids::Seat;
use crate::facade::{CardTable, DecisionKind, Decklist, Large, Opt};

type Slot = <Large as crate::facade::Layout>::Slot;

static TRAMPLING: Effect = Effect::Modify {
    objects: Objects::Matching(&Objects::BandedWith(&Objects::This), Filter::Attacking),
    modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
    duration: vellum_card::Duration::EndOfTurn,
};
static TRAMPLE: Ability = Ability::activated(Cost::NONE).effect(&TRAMPLING);
static ENGINE: CardDef = vellum_card::card(
    "Test Engine",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .keywords(Keywords::BANDING)
        .abilities(&[TRAMPLE])
        .power_toughness(1, 5)],
);
static BEAR: CardDef = vellum_card::card(
    "Test Bear",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2)],
);
static SQUIRE: CardDef = vellum_card::card(
    "Test Squire",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .keywords(Keywords::BANDING)
        .power_toughness(1, 1)],
);

static CARDS: CardTable = CardTable::new(&[&ENGINE, &BEAR, &SQUIRE, &LAND]);
const DECK: &Decklist = &[
    (4, "Test Engine"),
    (4, "Test Bear"),
    (4, "Test Squire"),
    (28, "Test Land"),
];

/// Declares `creature` attacking in the band that `band` names, its first member, or in none. The
/// first of a band and one in none are asked whom they attack, and the others attack with the band.
fn declare(g: &mut Table, creature: Slot, band: Option<Slot>) {
    let d = g.pass_until(DecisionKind::Attacker);
    g.pick(
        &d,
        Opt::Attack {
            slot: creature,
            band,
        },
    );
    if band.is_none_or(|first| first == creature) {
        let aim = g.decide();
        assert_eq!(aim.kind, DecisionKind::AttackTarget);
        g.pick(&aim, Opt::AttackPlayer(Seat::P1));
    }
}

fn finish(g: &mut Table) {
    let d = g.decide();
    if d.kind == DecisionKind::Attacker {
        g.pick(&d, Opt::Done);
    }
}

fn tramples(g: &Table, slot: Slot) -> bool {
    g.s.derived(slot).keywords.contains(Keywords::TRAMPLE)
}

#[test]
fn the_others_of_the_band_gain_trample_and_the_creature_itself_does_not() {
    let mut g = Table::new(&CARDS, DECK, 3);
    let engine = g.put(Seat::P0, "Test Engine");
    let squire = g.put(Seat::P0, "Test Squire");
    let bear = g.put(Seat::P0, "Test Bear");
    let apart = g.put(Seat::P0, "Test Bear");
    declare(&mut g, engine, Some(engine));
    declare(&mut g, squire, Some(engine));
    declare(&mut g, bear, Some(engine));
    declare(&mut g, apart, None);
    finish(&mut g);
    g.resolve(engine, &TRAMPLE, None);
    assert_eq!(
        [engine, squire, bear, apart].map(|slot| tramples(&g, slot)),
        [false, true, true, false]
    );
}

#[test]
fn without_a_band_nothing_happens() {
    let mut g = Table::new(&CARDS, DECK, 3);
    let engine = g.put(Seat::P0, "Test Engine");
    let bear = g.put(Seat::P0, "Test Bear");
    declare(&mut g, engine, None);
    declare(&mut g, bear, None);
    finish(&mut g);
    g.resolve(engine, &TRAMPLE, None);
    assert!(!tramples(&g, engine) && !tramples(&g, bear));
}
