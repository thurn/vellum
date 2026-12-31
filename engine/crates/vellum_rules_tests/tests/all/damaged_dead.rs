//! "At the beginning of each end step, if a creature dealt damage by this creature this turn died, put
//! that card onto the battlefield under your control. Sacrifice it when you lose control of this
//! creature." ([`Objects::DiedThisTurnDamagedByThis`], [`Trigger::NEXT_LOST`]), with test-only cards.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::continuous::layers::refresh;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::{self, Reason, Recipient};
use crate::facade::{CardTable, Choice, Decision, DecisionKind, Decklist, Opt, Profile};

static BITER: CardDef = card(
    "Test Biter",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(5),
        keywords: Keywords::DEFENDER,
        abilities: &[
            Ability::triggered(&const { Trigger::step(TurnStep::End, Players::EachPlayer) })
                .only_if(&Condition::Is(
                    Objects::DiedThisTurnDamagedByThis,
                    Filter::Any,
                ))
                .effect(&sequence(&[
                    put_onto_battlefield(&onto_battlefield_under(
                        Objects::DiedThisTurnDamagedByThis,
                        Players::You,
                    )),
                    delay_with(1, those()),
                ])),
            Ability::triggered(&Trigger::NEXT_LOST).effect(&sacrifice(Objects::CarriedYouControl)),
        ],
        ..Face::EMPTY
    }],
);
static OGRE: CardDef = card(
    "Test Ogre",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(5),
        keywords: Keywords::DEFENDER,
        ..Face::EMPTY
    }],
);
/// "Gain control of target creature."
static THEFT: CardDef = card(
    "Test Theft",
    &[Face {
        types: Types::INSTANT,
        has_mana_cost: true,
        abilities: &[Ability::spell()
            .target(&TargetSpec::permanent(Filter::Types(Types::CREATURE)))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::Indefinite,
            ))],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BITER, &OGRE, &THEFT]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (4, BITER.name),
    (6, OGRE.name),
    (4, THEFT.name),
];

struct Board {
    g: Game,
    biter: Slot,
    theirs: [Slot; 2],
}

fn board() -> Board {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let biter = g.give(me, BITER.name, Zone::Battlefield);
    let theirs = [OGRE.name; 2].map(|name| g.give(them, name, Zone::Battlefield));
    Board { g, biter, theirs }
}

impl Board {
    fn deal(&mut self, source: Slot, to: Slot) {
        let g = &mut self.g;
        refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
        let (source, to) = (g.s.object_ref(source), g.s.object_ref(to));
        let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
        let to = Recipient::Permanent(to);
        crate::facade::combat::damage::deal(&mut game, source, to, 1, false).unwrap();
    }

    fn put(&mut self, slot: Slot, to: Zone) {
        let g = &mut self.g;
        refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
        event::move_one(&mut g.s, &g.t, &mut g.x.events, slot, to, Reason::Destroy).unwrap();
    }

    /// Passes to the first priority of this turn's end step, or the next one in it, and says whether
    /// `on_stack` abilities wait there.
    fn reach_end(&mut self, on_stack: usize) -> bool {
        loop {
            let d = self.g.current();
            if d.kind != DecisionKind::Priority {
                assert_eq!((d.kind, d.len()), (DecisionKind::TriggerOrder, 1), "{d:?}");
                self.g.choose(Choice(0));
            } else if self.g.s.turn().step() == TurnStep::End {
                return self.g.s.stack().len() == on_stack;
            } else {
                self.pass(&d);
            }
        }
    }

    /// Goes on to the next turn.
    fn next_turn(&mut self) {
        let turn = self.g.s.turn().number();
        while self.g.s.turn().number() == turn {
            self.g.pick(Opt::Pass);
            self.g.decide();
        }
    }

    /// Passes, seeing each priority that a player would pass silently.
    fn pass(&mut self, d: &Decision) {
        let pass = index_of(d, Opt::Pass).expect("priority may be passed");
        self.g.choose(pass);
    }

    fn is_mine(&self, slot: Slot) -> bool {
        self.on_battlefield(slot) && self.g.s.controller(slot) == self.g.me
    }

    fn on_battlefield(&self, slot: Slot) -> bool {
        self.g.s.object(slot).zone() == Zone::Battlefield
    }

    fn steal(&mut self, player: Seat, of: Slot) {
        let theft = self.g.give(player, THEFT.name, Zone::Hand);
        loop {
            let d = self.g.current();
            if index_of(&d, cast(theft)).is_some() {
                break;
            }
            self.pass(&d);
        }
        self.g.pick(cast(theft));
        self.g.pick_object(of);
        self.g.pass_both();
    }
}

#[test]
fn every_creature_it_damaged_that_died_returns_under_your_control() {
    let mut b = board();
    let [first, second] = b.theirs;
    let own = b.g.give(b.g.me, OGRE.name, Zone::Battlefield);
    for slot in [first, second] {
        b.deal(b.biter, slot);
        b.put(slot, Zone::Graveyard);
    }
    // One that something else damaged stays dead.
    b.deal(first, own);
    b.put(own, Zone::Graveyard);
    assert!(b.reach_end(1));
    b.g.pass_both();
    assert!(b.is_mine(first) && b.is_mine(second));
    assert!(!b.on_battlefield(own));
}

#[test]
fn nothing_triggers_unless_one_died_after_the_damage() {
    let mut b = board();
    b.deal(b.biter, b.theirs[0]);
    assert!(!b.reach_end(1), "the creature is alive");

    // The Biter has left as the end step begins.
    let mut b = board();
    b.deal(b.biter, b.theirs[0]);
    b.put(b.theirs[0], Zone::Graveyard);
    b.put(b.biter, Zone::Graveyard);
    assert!(!b.reach_end(1), "the source is gone");
}

#[test]
fn a_card_that_left_the_graveyard_is_lost() {
    let mut b = board();
    let ogre = b.theirs[0];
    b.deal(b.biter, ogre);
    b.put(ogre, Zone::Graveyard);
    b.put(ogre, Zone::Exile);
    b.put(ogre, Zone::Graveyard);
    assert!(!b.reach_end(1));
}

#[test]
fn a_creature_that_dies_in_response_returns_too() {
    let mut b = board();
    let [first, second] = b.theirs;
    b.deal(b.biter, first);
    b.deal(b.biter, second);
    b.put(first, Zone::Graveyard);
    assert!(b.reach_end(1));
    b.put(second, Zone::Graveyard);
    b.g.pass_both();
    assert!(b.is_mine(first) && b.is_mine(second));
}

#[test]
fn the_damage_of_an_earlier_turn_does_not_count() {
    let mut b = board();
    b.deal(b.biter, b.theirs[0]);
    assert!(!b.reach_end(1));
    b.next_turn();
    b.put(b.theirs[0], Zone::Graveyard);
    assert!(!b.reach_end(1));
}

/// Returns both creatures and leaves the player at the end step with nothing on the stack.
fn returned() -> Board {
    let mut b = board();
    for slot in b.theirs {
        b.deal(b.biter, slot);
        b.put(slot, Zone::Graveyard);
    }
    assert!(b.reach_end(1));
    b.g.pass_both();
    b
}

#[test]
fn they_are_sacrificed_once_the_source_leaves() {
    let mut b = returned();
    // One of the two leaves first, and the other is still to be sacrificed.
    b.put(b.theirs[0], Zone::Exile);
    b.put(b.biter, Zone::Graveyard);
    assert!(b.reach_end(1), "the delayed ability triggers");
    b.g.pass_both();
    assert_eq!(b.g.s.object(b.theirs[1]).zone(), Zone::Graveyard);
    assert_eq!(b.g.s.object(b.theirs[0]).zone(), Zone::Exile);
}

#[test]
fn they_are_sacrificed_once_another_player_gains_the_source() {
    let mut b = returned();
    // They take one creature first: the player who loses the source can't sacrifice that one.
    b.steal(b.g.them, b.theirs[0]);
    b.steal(b.g.them, b.biter);
    assert!(b.reach_end(1), "the delayed ability triggers");
    b.g.pass_both();
    assert!(b.on_battlefield(b.theirs[0]) && !b.is_mine(b.theirs[0]));
    assert_eq!(b.g.s.object(b.theirs[1]).zone(), Zone::Graveyard);
}
