//! A player leaves while another pays to stop a delayed triggered ability from triggering
//! (CR 116.2c): the abilities of the player who left go with them, which moves the others up.

use vellum_card::{AbilityIx, FaceIx};
use vellum_kernel::state::{AbilityRef, TriggeredAbility};

use super::*;
use crate::cancel_delayed::{FIRE, SPIRIT};
use crate::cast::ISLAND;
use crate::facade::profile::Payment;

static CARDS: CardTable = CardTable::new(&[&LAND, &ISLAND, &FIRE, &SPIRIT]);
const DECK: &Decklist = &[
    (40, "Test Land"),
    (10, "Test Island"),
    (5, "Test Fire"),
    (5, "Test Spirit"),
];

#[test]
fn a_payment_goes_on_only_while_its_ability_still_waits() {
    for leaver in [Seat::P0, Seat::P2] {
        let mut g = Table::with(&CARDS, DECK, TurnStep::PostcombatMain);
        let mut profile = Profile::EXACT;
        profile.payment = Payment::Manual;
        g.s = State::<Large>::deal(&g.t, 3, profile).unwrap();
        (g.s.board()).begin_at(1, Seat::P0, TurnStep::PostcombatMain);
        // Two sources that differ, so that the player is asked which one pays.
        g.put(Seat::P1, "Test Island", 1, Zone::Battlefield);
        g.put(Seat::P1, "Test Spirit", 1, Zone::Battlefield);
        let card = g.t.index_named("Test Fire").unwrap();
        for controller in [Seat::P0, Seat::P2] {
            let of = AbilityRef {
                source: None,
                card,
                face: FaceIx::FRONT,
                ability: TriggeredAbility::own(AbilityIx::new(1)),
                controller: controller.into(),
            };
            (g.s.delay_trigger_carrying_player(of, None, Seat::P1, 0, None)).unwrap();
        }
        g.s.board().set_priority(Seat::P1);
        // P1 pays for the second ability, which is P2's.
        let d = g.decide();
        let second = (0..d.len())
            .map(Choice::at)
            .filter(|&c| matches!(d.candidates.option(c), Some(Opt::CancelDelayed(_))))
            .nth(1)
            .expect("both are offered");
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, second);
        assert!(matches!(
            g.s.pending(),
            Pending::CancelDelayedPayment { .. }
        ));
        g.concede(leaver);
        assert_eq!(g.s.delayed().len(), 1);
        if leaver == Seat::P0 {
            assert_eq!(g.decide().player, Seat::P1, "still paying");
            while matches!(g.s.pending(), Pending::CancelDelayedPayment { .. }) {
                g.decide();
                g.answer_first();
            }
            assert!(g.s.delayed().is_empty(), "P2's was stopped");
        } else {
            assert_eq!(*g.s.pending(), Pending::None);
            let left = g.s.delayed()[0].of.controller.seat();
            assert_eq!(left, Seat::P0, "P0's still waits");
        }
        assert_eq!(g.s.check_invariants(&g.t), Ok(()));
    }
}
