//! Rampage N, a trigger on becoming blocked whose bonus counts the creatures blocking its
//! creature as it resolves, shown with test cards. Provoke's blocking requirement is played
//! by the rules library's provoke scenarios, which the two oracles also play.

use super::LAND;
use super::begin;
use super::events::{put, resolve_all};
use crate::Other as _;
use crate::facade::card::{Ability, CardDef, Face, Keywords, Types};
use crate::facade::continuous::layers;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, GameTable, Profile, Scratch, Seat, State};
use vellum_kernel::format::Format;

static RAMPAGER: CardDef = vellum_card::definition::card(
    "Test Rampager",
    &[Face {
        types: Types::CREATURE,
        power: Some(6),
        toughness: Some(4),
        abilities: &[Ability::rampage(2)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static BEAR: CardDef = vellum_card::definition::card(
    "Test Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        keywords: Keywords::NONE,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &RAMPAGER, &BEAR]);

const DECK: &Decklist = &[(30, LAND.name), (4, RAMPAGER.name), (6, BEAR.name)];

fn game() -> (GameTable, State, Seat, Scratch) {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let mut s = State::new(&t, 7, Profile::EXACT).unwrap();
    begin(&t, &mut s);
    let p = s.turn().active();
    (t, s, p, Scratch::new())
}

/// The Rampager attacks and `blockers` Bears block it, and the declaration of blockers is
/// complete. Returns the attacker and the blockers.
fn blocked_by(t: &GameTable, s: &mut State, x: &mut Scratch, blockers: usize) -> (Slot, Vec<Slot>) {
    let me = s.turn().active();
    let them = me.other();
    let slot = put(t, s, x, me, RAMPAGER.name);
    let attacker = s.permanent_at(slot).unwrap();
    s.declare_attacker(attacker, them);
    let mut slots = Vec::new();
    for _ in 0..blockers {
        let blocker = put(t, s, x, them, BEAR.name);
        slots.push(blocker);
        let blocker = s.permanent_at(blocker).unwrap();
        s.declare_blocker(blocker);
        s.block(blocker, attacker).unwrap();
    }
    crate::facade::combat::finish_blocks(s, t, &mut Sink::off()).unwrap();
    (slot, slots)
}

fn pt(t: &GameTable, s: &State, slot: Slot) -> (i64, i64) {
    (i64::from(s.power(t, slot)), i64::from(s.toughness(t, slot)))
}

#[test]
fn rampage_gives_nothing_for_one_blocker() {
    let (t, mut s, _, mut x) = game();
    let (rampager, _) = blocked_by(&t, &mut s, &mut x, 1);
    assert_eq!(s.triggers().len(), 1, "it triggers on becoming blocked");
    resolve_all(&t, &mut s, &mut x);
    assert_eq!(pt(&t, &s, rampager), (6, 4));
}

#[test]
fn rampage_gives_n_for_each_blocker_beyond_the_first() {
    let (t, mut s, _, mut x) = game();
    let (rampager, _) = blocked_by(&t, &mut s, &mut x, 3);
    assert_eq!(
        s.triggers().len(),
        1,
        "once however many creatures block it"
    );
    resolve_all(&t, &mut s, &mut x);
    assert_eq!(pt(&t, &s, rampager), (10, 8));
}

/// CR 702.23b: "The rampage bonus is calculated only once per combat, when the triggered
/// ability resolves."
#[test]
fn a_blocker_removed_before_rampage_resolves_lowers_the_bonus() {
    let (t, mut s, _, mut x) = game();
    let (rampager, blockers) = blocked_by(&t, &mut s, &mut x, 3);
    s.move_object(&mut Sink::off(), blockers[0], Zone::Hand, Place::Top)
        .unwrap();
    resolve_all(&t, &mut s, &mut x);
    assert_eq!(pt(&t, &s, rampager), (8, 6));
    // Removing another afterwards leaves the bonus as it was.
    s.move_object(&mut Sink::off(), blockers[1], Zone::Hand, Place::Top)
        .unwrap();
    layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
    assert_eq!(pt(&t, &s, rampager), (8, 6));
}
