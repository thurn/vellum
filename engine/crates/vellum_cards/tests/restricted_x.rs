//! An activation with "Spend only black mana on X" in a game with two opponents.

use vellum_card::{ManaColor, ObjectAbility};
use vellum_cards::{CARDS, names};
use vellum_engine::{
    Choice, Decision, DecisionKind, Decklist, Format, GameTable, Large, LargeSlot, Opt, Payment,
    PlayerSet, Profile, Replay, Scratch, Seat, State, Step, Stops, TurnStep, Zone, apply, next,
    rederive,
};

const ME: Seat = Seat::P1;
const DECK: &Decklist = &[
    (1, names::CRYPT_RATS),
    (1, names::TITHE_TAKER),
    (1, names::TRAINING_GROUNDS),
    (37, names::ISLAND),
];

struct Game {
    table: GameTable,
    state: State<Large>,
    scratch: Scratch<Large>,
}

impl Game {
    fn new(payment: Payment) -> Self {
        let table =
            GameTable::for_seats(Format::constructed(), &CARDS, &[DECK; 3], &[&[], &[], &[]])
                .unwrap();
        let mut state = State::deal(
            &table,
            3,
            Profile {
                payment,
                full_control: PlayerSet::EVERYONE,
                stops: Stops::Forced,
                ..Profile::EXACT
            },
        )
        .unwrap();
        state.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
        state.board().set_priority(ME);
        Self {
            table,
            state,
            scratch: Scratch::new(),
        }
    }

    fn put(&mut self, player: Seat, name: &str) -> LargeSlot {
        let slot = self
            .state
            .library(player)
            .iter()
            .copied()
            .find(|&slot| self.state.definition_name(&self.table, slot) == name)
            .unwrap();
        self.state.board().place(slot, Zone::Battlefield).unwrap();
        slot
    }

    fn decision(&mut self) -> Decision<Large> {
        let Step::Decide(d) = next(&mut self.state, &self.table, &mut self.scratch, &mut Replay)
        else {
            panic!("game ended");
        };
        d
    }

    fn pick(&mut self, opt: Opt<Large>) {
        let d = self.decision();
        let at = d
            .candidates
            .options()
            .position(|o| o == opt)
            .unwrap_or_else(|| panic!("{opt:?} missing from {d:?}"));
        apply(
            &mut self.state,
            &self.table,
            &mut self.scratch,
            &mut Replay,
            Choice::at(at),
        );
    }

    fn activate(&mut self, black: u64, blue: u64) -> LargeSlot {
        let slot = self.put(ME, names::CRYPT_RATS);
        let mut pool = self.state.player(ME).mana();
        pool[ManaColor::Black] = black;
        pool[ManaColor::Blue] = blue;
        self.state.board().set_mana(ME, pool);
        rederive(&mut self.state, &self.table).unwrap();
        self.pick(Opt::Activate {
            slot,
            ability: ObjectAbility::own(0),
        });
        slot
    }

    fn announce(&mut self, maximum: u64, x: u64) {
        let d = self.decision();
        assert_eq!(d.kind, DecisionKind::X);
        assert!(d.candidates.options().eq((0..=maximum).map(Opt::Number)));
        self.pick(Opt::Number(x));
    }

    fn finish_payment(&mut self) {
        for _ in 0..6 {
            let d = self.decision();
            match d.kind {
                DecisionKind::Priority => return,
                DecisionKind::ManaPayment => {
                    assert!(d.candidates.options().eq([Opt::Pool(ManaColor::Black)]));
                    self.pick(Opt::Pool(ManaColor::Black));
                }
                DecisionKind::PaymentPlan => self.pick(Opt::Plan(0)),
                _ => panic!("unexpected decision {d:?}"),
            }
        }
        panic!("payment did not finish");
    }
}

#[test]
fn zero_needs_no_black_mana() {
    let mut g = Game::new(Payment::Manual);
    g.activate(0, 2);
    // The trace profile asks even when the only answer is zero.
    g.announce(0, 0);
    g.finish_payment();
    assert_eq!(g.state.player(ME).unspent_mana(), 2);
    assert_eq!(g.state.stack().last().unwrap().x, 0);
}

#[test]
fn mixed_pool_reserves_black_for_x_and_blue_can_pay_a_tax() {
    for payment in [Payment::Manual, Payment::Greedy, Payment::KeepMostPayable] {
        for taxed in [false, true] {
            let mut g = Game::new(payment);
            if taxed {
                g.put(Seat::P0, names::TITHE_TAKER);
            }
            g.activate(2, 2);
            g.announce(2, 2);
            if taxed && payment == Payment::Manual {
                g.pick(Opt::Pool(ManaColor::Blue));
            }
            g.finish_payment();
            let pool = g.state.player(ME).mana();
            assert_eq!(pool[ManaColor::Black], 0);
            assert_eq!(pool[ManaColor::Blue], if taxed { 1 } else { 2 });
        }
    }
}

#[test]
fn manual_payment_can_pay_the_tax_last() {
    let mut g = Game::new(Payment::Manual);
    g.put(Seat::P0, names::TITHE_TAKER);
    g.activate(2, 2);
    g.announce(2, 2);
    g.pick(Opt::Pool(ManaColor::Black));
    g.pick(Opt::Pool(ManaColor::Black));
    g.pick(Opt::Pool(ManaColor::Blue));
    g.finish_payment();
    assert_eq!(g.state.player(ME).mana()[ManaColor::Blue], 1);
}

#[test]
fn a_reduction_leaves_one_black_mana_and_the_announced_damage_survives_the_source() {
    let mut g = Game::new(Payment::Greedy);
    g.put(ME, names::TRAINING_GROUNDS);
    let rats = g.activate(1, 2);
    g.announce(3, 3);
    g.finish_payment();
    assert_eq!(g.state.player(ME).mana()[ManaColor::Blue], 2);
    g.state.board().set_controller(rats, Seat::P2);
    rederive(&mut g.state, &g.table).unwrap();
    assert_eq!(g.state.stack().last().unwrap().controller(), ME);
    g.state.board().place(rats, Zone::Graveyard).unwrap();
    rederive(&mut g.state, &g.table).unwrap();
    for _ in 0..3 {
        g.pick(Opt::Pass);
    }
    g.decision();
    for seat in [Seat::P0, ME, Seat::P2] {
        assert_eq!(g.state.player(seat).life(), 17);
    }
}
