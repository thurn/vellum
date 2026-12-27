//! "Whenever a creature dealt damage by equipped creature this turn dies"
//! ([`Filter::DEALT_DAMAGE_BY_HOST`]), with test-only cards. The creature that dealt the damage is
//! the one the Equipment is attached to as the other dies, whatever it was attached to as the
//! damage was dealt. Both are read before either leaves (see CR 603.10a).

use vellum_card::prelude::*;
use vellum_card::{Subject, TriggerEvent};

use super::LAND;
use super::cast::Game;
use crate::facade::continuous::layers::refresh;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{self, Reason, Recipient};
use crate::facade::{CardTable, Decklist, Profile};

static BLADE: CardDef = card(
    "Test Blade",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .subtypes(Subtypes::of(&[Subtype::Equipment]))
        .abilities(&[Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::DEALT_DAMAGE_BY_HOST,
            ])),
        ))
        .effect(&gain_life(you(), 1))])],
);
static OGRE: CardDef = card(
    "Test Ogre",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(5),
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BLADE, &OGRE]);
const DECK: &Decklist = &[(30, LAND.name), (2, BLADE.name), (6, OGRE.name)];

struct Board {
    g: Game,
    blade: Slot,
    mine: [Slot; 2],
    theirs: [Slot; 2],
}

fn board() -> Board {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let blade = g.give(me, BLADE.name, Zone::Battlefield);
    let mine = [OGRE.name; 2].map(|name| g.give(me, name, Zone::Battlefield));
    let theirs = [OGRE.name; 2].map(|name| g.give(them, name, Zone::Battlefield));
    Board {
        g,
        blade,
        mine,
        theirs,
    }
}

impl Board {
    fn attach(&mut self, host: Slot) {
        let s = &mut self.g.s;
        let [blade, host] = [self.blade, host].map(|at| s.permanent(s.object_ref(at)).unwrap());
        s.attach(blade, host);
    }

    fn deal(&mut self, source: Slot, to: Slot, amount: u8, combat: bool) {
        let g = &mut self.g;
        refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
        let (source, to) = (g.s.object_ref(source), g.s.object_ref(to));
        let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
        let to = Recipient::Permanent(to);
        crate::facade::combat::damage::deal(&mut game, source, to, amount, combat).unwrap();
    }

    /// Destroys the creature, and says how many abilities triggered in all so far.
    fn dies(&mut self, slot: Slot) -> usize {
        let g = &mut self.g;
        refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
        let (to, reason) = (Zone::Graveyard, Reason::Destroy);
        event::move_one(&mut g.s, &g.t, &mut g.x.events, slot, to, reason).unwrap();
        g.s.triggers().len()
    }
}

#[test]
fn a_creature_the_host_damaged_in_combat_or_not_triggers_as_it_dies() {
    for combat in [false, true] {
        let mut b = board();
        b.attach(b.mine[0]);
        b.deal(b.mine[0], b.theirs[0], 1, combat);
        // One that something else damaged, and one that nothing did.
        b.deal(b.mine[1], b.theirs[1], 1, combat);
        assert_eq!(b.dies(b.theirs[1]), 0);
        assert_eq!(b.dies(b.mine[1]), 0);
        assert_eq!(b.dies(b.theirs[0]), 1);
    }
}

#[test]
fn only_what_it_is_attached_to_as_the_creature_dies_counts() {
    // Attached after the damage.
    let mut b = board();
    b.deal(b.mine[0], b.theirs[0], 1, false);
    b.deal(b.mine[0], b.theirs[1], 1, false);
    b.attach(b.mine[0]);
    assert_eq!(b.dies(b.theirs[0]), 1);
    // Moved to a creature that dealt none.
    b.attach(b.mine[1]);
    assert_eq!(b.dies(b.theirs[1]), 1);
}

#[test]
fn attached_to_nothing_it_never_triggers() {
    let mut b = board();
    b.deal(b.mine[0], b.theirs[0], 1, false);
    assert_eq!(b.dies(b.theirs[0]), 0);
    // Nor for a creature that the Equipment's own damage would name.
    b.deal(b.blade, b.theirs[1], 1, false);
    b.attach(b.mine[0]);
    assert_eq!(b.dies(b.theirs[1]), 0);
}

#[test]
fn the_host_and_the_creature_it_damaged_may_die_at_once() {
    let mut b = board();
    b.attach(b.mine[0]);
    b.deal(b.mine[0], b.theirs[0], 5, true);
    b.deal(b.theirs[0], b.mine[0], 5, true);
    // State-based actions destroy both, and the ability resolves, since nobody can respond.
    b.g.decide();
    for slot in [b.mine[0], b.theirs[0]] {
        assert_eq!(b.g.s.object(slot).zone(), Zone::Graveyard);
    }
    assert_eq!(b.g.s.player(b.g.me).life(), 21);
}

#[test]
fn a_host_that_dealt_itself_damage_triggers_as_it_dies() {
    let mut b = board();
    b.attach(b.mine[0]);
    b.deal(b.mine[0], b.mine[0], 1, false);
    assert_eq!(b.dies(b.mine[0]), 1);
}
