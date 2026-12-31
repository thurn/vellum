//! Games between teams (CR 805, CR 808 to 811), dealt with the options of a format alone. With four
//! seats the teams are P0 and P1 against P2 and P3, unless a test says otherwise.

use crate::facade::ids::Seat;
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay,
    Scratch, State, Step, apply, concede, next,
};
use vellum_kernel::format::Format;

mod attack;
mod block;
mod hands;
mod totals;
mod turns;

type Slot = <Large as crate::facade::Layout>::Slot;

/// A game between teams that a test plays from both sides.
struct Table {
    t: GameTable,
    s: State<Large>,
    x: Scratch<Large>,
}

/// `format` dealt to `seats` players with the same `deck` of `cards`, in the main phase of turn
/// `turn`, which is that of the team of `active`.
fn deal(
    format: Format,
    seats: usize,
    cards: &'static CardTable,
    deck: &Decklist,
    (turn, active): (u16, Seat),
) -> Table {
    let sideboards: Vec<&Decklist> = vec![&[]; seats];
    let t = GameTable::for_seats(format, cards, &vec![deck; seats], &sideboards).unwrap();
    let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(turn, active, TurnStep::PrecombatMain);
    Table {
        t,
        s,
        x: Scratch::recording(),
    }
}

impl Table {
    /// Moves a card named `name` of `owner`'s from their library to `zone`.
    fn put(&mut self, owner: Seat, name: &str, zone: Zone) -> Slot {
        let from = self.s.zone(ZoneKey::Of(owner, Zone::Library));
        let slot = (crate::fixture_slots(from))
            .find(|&slot| self.s.definition_name(&self.t, slot) == name)
            .expect("a card of that name");
        self.s.board().place(slot, zone).unwrap();
        self.refresh();
        slot
    }

    fn refresh(&mut self) {
        crate::facade::continuous::layers::refresh(&mut self.s, &self.t, &mut self.x.events)
            .unwrap();
    }

    fn tap(&mut self, slot: Slot) {
        self.s.board().set_tapped(slot, true);
    }

    /// The next decision, with state-based actions performed.
    fn decide(&mut self) -> Decision<Large> {
        match next(&mut self.s, &self.t, &mut self.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }

    fn concede(&mut self, player: Seat) {
        concede(&mut self.s, &self.t, &mut self.x, player);
    }

    /// Answers `d` with the first option that `is_it` accepts.
    fn pick(&mut self, d: &Decision<Large>, is_it: impl Fn(Opt<Large>) -> bool) {
        let choice = (0..d.len())
            .map(Choice::at)
            .find(|&choice| d.candidates.option(choice).is_some_and(&is_it))
            .unwrap_or_else(|| panic!("no such option in {d:?}"));
        apply(&mut self.s, &self.t, &mut self.x, &mut Replay, choice);
    }

    /// Answers `d` with its first option: a pass, the end of a declaration, or the first card.
    fn first(&mut self) {
        apply(&mut self.s, &self.t, &mut self.x, &mut Replay, Choice(0));
    }

    fn pass(&mut self) {
        let d = self.decide();
        assert_eq!(d.kind, DecisionKind::Priority);
        self.pick(&d, |opt| opt == Opt::Pass);
    }

    /// Gives the first answer to every question until `until` holds of one, and returns it.
    fn play_until(
        &mut self,
        until: impl Fn(&State<Large>, &Decision<Large>) -> bool,
    ) -> Decision<Large> {
        for _ in 0..800 {
            let d = self.decide();
            if until(&self.s, &d) {
                return d;
            }
            self.first();
        }
        panic!("the game never got there");
    }

    /// Plays on to `step` of the turn numbered `turn`, where the active team has priority.
    fn play_to(&mut self, turn: u16, step: TurnStep) -> Decision<Large> {
        self.play_until(|s, d| {
            let now = s.turn();
            (now.number(), now.step(), d.kind) == (turn, step, DecisionKind::Priority)
        })
    }

    /// Passes once for each player asked until the stack or the step changes, and returns who was
    /// asked, in order.
    fn passes(&mut self) -> Vec<Seat> {
        let at = |s: &State<Large>| (s.turn().number(), s.turn().step(), s.stack().len());
        let before = at(&self.s);
        let mut asked = Vec::new();
        loop {
            let d = self.decide();
            if at(&self.s) != before {
                return asked;
            }
            assert_eq!(d.kind, DecisionKind::Priority);
            asked.push(d.player);
            self.pick(&d, |opt| opt == Opt::Pass);
        }
    }

    fn hand(&self, player: Seat) -> u32 {
        self.s.hand_size(player)
    }

    fn is_tapped(&self, slot: Slot) -> bool {
        self.s.object(slot).is_tapped()
    }
}
