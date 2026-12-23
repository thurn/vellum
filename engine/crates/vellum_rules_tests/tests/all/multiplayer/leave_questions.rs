//! A player who leaves a game that goes on (CR 800.4) while they are asked a question their
//! own cards were the only answers to: the cleanup discard and the legend rule. Each game
//! seats four players, P0 to P3, and P0 is the active player who leaves.

use crate::LAND;
use crate::facade::card::{CardDef, Face, Supertypes, Types};
use crate::facade::ids::Seat;
use crate::facade::replacement::event::Event;
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Profile, Replay,
    Scratch, State, Step, apply, concede, next,
};
use vellum_card::Purpose;
use vellum_kernel::format::Format;

static LEGEND: CardDef = CardDef {
    name: "Test Legend",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        supertypes: Supertypes::LEGENDARY,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &LEGEND]);

const DECK: &Decklist = &[(30, "Test Land"), (10, "Test Legend")];

struct Table {
    t: GameTable,
    s: State<Large>,
    x: Scratch<Large>,
}

impl Table {
    /// A game of four at P0's postcombat main phase, P0 holding priority.
    fn new() -> Table {
        let sideboards: [&Decklist; 4] = [&[]; 4];
        let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &[DECK; 4], &sideboards).unwrap();
        let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
        s.board().begin_at(1, Seat::P0, TurnStep::PostcombatMain);
        Table {
            t,
            s,
            x: Scratch::recording(),
        }
    }

    /// Puts two legendary permanents of one name onto the battlefield under `owner`, one of
    /// them tapped: the engine keeps one of two permanents that are alike without asking.
    fn put_legends(&mut self, owner: Seat) {
        self.put(owner, "Test Legend", 2, Zone::Battlefield);
        let last = *self.s.battlefield().last().unwrap();
        self.s.board().set_tapped(last, true);
    }

    /// Moves `count` cards named `name` from `owner`'s library to `zone`.
    fn put(&mut self, owner: Seat, name: &str, count: usize, zone: Zone) {
        let library = self.s.zone(ZoneKey::Of(owner, Zone::Library));
        let slots: Vec<_> = crate::fixture_slots(library)
            .filter(|&slot| self.s.definition_name(&self.t, slot) == name)
            .take(count)
            .collect();
        assert_eq!(slots.len(), count, "{count} of {name} in the library");
        for slot in slots {
            self.s.board().place(slot, zone).unwrap();
        }
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
    }

    fn decide(&mut self) -> Decision<Large> {
        match next(&mut self.s, &self.t, &mut self.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }

    fn answer_first(&mut self) {
        apply(&mut self.s, &self.t, &mut self.x, &mut Replay, Choice(0));
    }

    /// Passes priority until a player is asked for `purpose`, and returns that decision.
    fn until(&mut self, purpose: Purpose) -> Decision<Large> {
        for _ in 0..100 {
            let d = self.decide();
            if d.prompt.purpose == purpose {
                return d;
            }
            assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
            self.answer_first();
        }
        panic!("nobody was asked for {purpose:?}");
    }

    fn concede(&mut self, player: Seat) {
        concede(&mut self.s, &self.t, &mut self.x, player);
    }

    /// Plays on into the second turn, which is P1's, with no decision for P0. A turn in which
    /// nobody has anything to do asks nothing, so the events say whose it was.
    fn reaches_the_next_turn(&mut self) {
        let mut turns = Vec::new();
        for _ in 0..100 {
            let d = self.decide();
            assert_ne!(d.player, Seat::P0, "a decision for the player who left");
            turns.extend(self.x.events.drain().filter_map(|e| match e {
                Event::StepBegins { turn, active, .. } => Some((turn, active)),
                _ => None,
            }));
            if let Some(&(_, active)) = turns.iter().find(|&&(turn, _)| turn == 2) {
                assert_eq!(active, Seat::P1);
                return;
            }
            self.answer_first();
        }
        panic!(
            "the next turn never began: {:?}, {:?}",
            self.s.turn(),
            self.s.pending()
        );
    }
}

/// CR 800.4j: the active player leaves as they are asked for a cleanup discard, before the
/// first one and between two. Their hand leaves with them, so nobody discards, and the turn
/// goes on to its end.
#[test]
fn the_active_player_leaves_during_their_cleanup_discard() {
    for discarded in 0..=1 {
        let mut g = Table::new();
        // Two different cards to choose between, or the engine discards without asking.
        g.put(Seat::P0, "Test Land", 2, Zone::Hand);
        g.put(Seat::P0, "Test Legend", 2, Zone::Hand);
        for _ in 0..discarded {
            g.until(Purpose::Cleanup);
            g.answer_first();
        }
        assert_eq!(g.until(Purpose::Cleanup).player, Seat::P0);
        g.concede(Seat::P0);
        g.reaches_the_next_turn();
    }
}

/// CR 704.5j: the active player leaves as they are asked which of two legendary permanents to
/// keep. Both leave with them, so nobody is asked, and the turn goes on to its end.
#[test]
fn a_player_leaves_during_their_legend_rule_choice() {
    let mut g = Table::new();
    g.put_legends(Seat::P0);
    assert_eq!(g.until(Purpose::LegendRule).player, Seat::P0);
    g.concede(Seat::P0);
    g.reaches_the_next_turn();
}

/// CR 704.5j: P0 has chosen which legendary permanent to keep when P1, asked next, leaves. P0's
/// choice stands: they keep one, and are not asked again.
#[test]
fn a_legend_rule_choice_stands_when_the_next_player_asked_leaves() {
    let mut g = Table::new();
    g.put_legends(Seat::P0);
    g.put_legends(Seat::P1);
    assert_eq!(g.until(Purpose::LegendRule).player, Seat::P0);
    g.answer_first();
    assert_eq!(g.until(Purpose::LegendRule).player, Seat::P1);
    g.concede(Seat::P1);
    assert_ne!(g.decide().prompt.purpose, Purpose::LegendRule);
    assert_eq!(g.s.battlefield().len(), 1, "P0 keeps one of their two");
}
