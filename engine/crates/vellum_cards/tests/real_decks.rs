//! Rules interactions between printed cards, in a game of two seats that a test sets up card by
//! card. They are here and not in `vellum_rules_tests`, which would otherwise compile the crate of
//! every set their decks draw on each time the card vocabulary changed.

mod aimed_abilities;
mod costs;

use vellum_card::{Castings, FaceIx};
use vellum_cards::CARDS;
use vellum_engine::event::Sink;
use vellum_engine::small::{apply, next};
use vellum_engine::zone::Place;
use vellum_engine::{
    Choice, Decision, DecisionKind, Decklist, Format, GameTable, Opt, Profile, Replay, Scratch,
    Seat, Slot, State, Step, TurnStep, Zone, compute_decision, rederive,
};

struct Game {
    t: GameTable,
    s: State,
    x: Scratch,
    /// The starting player.
    me: Seat,
    them: Seat,
}

impl Game {
    /// A game of `deck` mirrors past the mulligans, with empty hands, in the starting player's
    /// main phase.
    fn with(deck: &Decklist) -> Game {
        let t = GameTable::new(Format::constructed(), &CARDS, [deck, deck]).unwrap();
        let s = State::new(&t, 5, Profile::EXACT).unwrap();
        let mut g = Game {
            t,
            s,
            x: Scratch::new(),
            me: Seat::P0,
            them: Seat::P1,
        };
        while matches!(
            g.decide().kind,
            DecisionKind::PlayOrDraw | DecisionKind::KeepOrMulligan
        ) {
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
        }
        if g.s.turn().starting_player() == Seat::P1 {
            (g.me, g.them) = (g.them, g.me);
        }
        let hands = g.s.in_zone(Zone::Hand);
        for slot in Slot::all().filter(|&slot| hands.contains(slot)) {
            g.put(slot, Zone::Library, Place::Bottom);
        }
        g.main(g.me);
        g
    }

    fn put(&mut self, slot: Slot, zone: Zone, place: Place) {
        self.s
            .move_object(&mut Sink::off(), slot, zone, place)
            .unwrap();
    }

    /// Puts a card of `player`'s from their library into a zone, returning its slot.
    fn give(&mut self, player: Seat, name: &str, zone: Zone) -> Slot {
        let slot = *self
            .s
            .library(player)
            .iter()
            .find(|&&slot| self.s.definition_name(&self.t, slot) == name)
            .unwrap_or_else(|| panic!("no {name} left in the library"));
        self.put(slot, zone, Place::Top);
        if zone == Zone::Battlefield {
            self.s.board().set_sick(slot, false);
        }
        slot
    }

    /// Makes it `player`'s precombat main phase with priority.
    fn main(&mut self, player: Seat) {
        let mut board = self.s.board();
        board.set_active(player);
        board.set_step(TurnStep::PrecombatMain);
        board.set_priority(player);
    }

    fn decide(&mut self) -> Decision {
        match next(&mut self.s, &self.t, &mut self.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(outcome) => panic!("the game ended: {outcome:?}"),
        }
    }

    /// The open decision as it stands, without advancing past a silent pass.
    fn current(&mut self) -> Decision {
        rederive(&mut self.s, &self.t).unwrap();
        compute_decision(&self.s, &self.t, &mut self.x.events).unwrap()
    }

    /// Answers the open decision, then settles what follows with a single answer, as `next`
    /// would, but for priority: a pass is left to the test to count.
    fn choose(&mut self, c: Choice) {
        apply(&mut self.s, &self.t, &mut self.x, &mut Replay, c);
        while self.s.outcome().is_none() {
            let d = self.current();
            if d.kind == DecisionKind::Priority || d.len() != 1 {
                break;
            }
            apply(&mut self.s, &self.t, &mut self.x, &mut Replay, Choice(0));
        }
    }

    /// The open decision, which must offer `opt`, answered with it.
    fn pick(&mut self, opt: Opt) {
        let d = self.decide();
        let c = index_of(&d, opt).unwrap_or_else(|| panic!("{opt:?} not offered in {d:?}"));
        self.choose(c);
    }

    /// The open decision, which must offer object `slot`, answered with it.
    fn pick_object(&mut self, slot: Slot) {
        let d = self.decide();
        let c = object_index(&d, slot).unwrap_or_else(|| panic!("{slot} not offered in {d:?}"));
        self.choose(c);
    }

    /// Both players pass priority once, silently or not.
    fn pass_both(&mut self) {
        for _ in 0..2 {
            let d = self.current();
            assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
            self.choose(Choice(0));
        }
    }

    /// Whether the open priority decision offers casting the card in `slot`.
    fn offers_cast(&mut self, slot: Slot) -> bool {
        let d = self.current();
        d.kind == DecisionKind::Priority
            && d.candidates
                .options()
                .any(|opt| matches!(opt, Opt::Cast { slot: s, .. } if s == slot))
    }
}

fn index_of(d: &Decision, opt: Opt) -> Option<Choice> {
    (0..d.len())
        .map(Choice::at)
        .find(|&c| d.candidates.option(c) == Some(opt))
}

fn object_index(d: &Decision, slot: Slot) -> Option<Choice> {
    (0..d.len())
        .map(Choice::at)
        .find(|&c| d.candidates.object(c) == Some(slot))
}

/// Casting `slot` with its front face and no casting options.
fn cast(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    }
}
