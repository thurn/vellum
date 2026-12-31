//! Phasing ([CR 702.26]): what phases out with a permanent, what an Equipment attached to a
//! permanent that left the battlefield phases in attached to, and whose untap step phases a
//! permanent in.
//!
//! [CR 702.26]: https://yawgatog.com/resources/magic-rules/#R70226

use super::cast::Game;
use crate::facade::bitboard::Bitboard;
use crate::facade::ids::{CardId, CardIx};
use crate::facade::profile::Profile;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{
    Continuous, CounterKind, Duration, LayerChange, State, TurnStep, Zone, ZoneKey,
};
use crate::facade::table::GameTable;
use crate::facade::turn;

use crate::facade::zone::Place;
use vellum_card::FaceIx;

/// Brings the layer results up to date and checks every invariant of the state.
fn settled(g: &mut Game) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    check(&g.s, &g.t);
}

fn check<L: crate::facade::layout::Layout>(s: &State<L>, t: &GameTable) {
    if let Err(violation) = s.check_invariants(t) {
        panic!("{violation:?}");
    }
}

/// The rule [CR 702.26g]: "When a permanent phases out, any Auras, Equipment, or Fortifications attached
/// to that permanent phase out at the same time. ... An Aura, Equipment, or Fortification that
/// phased out indirectly won't phase in by itself, but instead phases in along with the
/// permanent it's attached to." The artifact P1 controls phases out with P0's creature, and
/// phases in at P0's untap step, attached, not at P1's.
///
/// [CR 702.26g]: https://yawgatog.com/resources/magic-rules/#R70226g
#[test]
fn what_is_attached_phases_out_and_in_with_its_permanent() {
    let mut g = Game::new(Profile::EXACT);
    let bear = g.give(g.me, "Test Bear", Zone::Battlefield);
    let crypt = g.give(g.them, "Test Crypt", Zone::Battlefield);
    g.s.board().attach(crypt, bear);
    settled(&mut g);

    g.s.phase_out(&g.t, g.s.permanents_in(Bitboard::single(bear)))
        .unwrap();
    settled(&mut g);
    let both = Bitboard::single(bear) | Bitboard::single(crypt);
    assert_eq!(g.s.phased_out(), both);
    assert!(g.s.in_zone(Zone::Battlefield).is_empty());
    assert_eq!(g.s.object(bear).zone(), Zone::Battlefield);
    assert!(g.s.phasing_in_for(g.them).is_empty());
    assert_eq!(g.s.phasing_in_for(g.me).slots(), both);

    g.s.phase_in(g.s.phasing_in_for(g.me)).unwrap();
    settled(&mut g);
    assert_eq!(
        g.s.zone(ZoneKey::Of(g.me, Zone::Battlefield)),
        Bitboard::single(bear)
    );
    assert_eq!(g.s.object(crypt).attached_to(), Some(bear));
}

/// The rule [CR 702.26i]: "An Aura, Equipment, or Fortification that phased out directly will phase in
/// attached to the object or player it was attached to when it phased out, if that object is
/// still in the same zone or that player is still in the game. If not, that Aura, Equipment, or
/// Fortification phases in unattached." The phased-out artifact is unattached as the creature
/// it was on leaves the battlefield, before the slot can hold another object.
///
/// [CR 702.26i]: https://yawgatog.com/resources/magic-rules/#R70226i
#[test]
fn what_phased_out_alone_phases_in_unattached_once_its_permanent_left() {
    let mut g = Game::new(Profile::EXACT);
    let bear = g.give(g.them, "Test Bear", Zone::Battlefield);
    let crypt = g.give(g.me, "Test Crypt", Zone::Battlefield);
    g.s.board().attach(crypt, bear);
    settled(&mut g);

    g.s.phase_out(&g.t, g.s.permanents_in(Bitboard::single(crypt)))
        .unwrap();
    settled(&mut g);
    assert_eq!(g.s.phased_out(), Bitboard::single(crypt));
    assert_eq!(g.s.object(crypt).attached_to(), Some(bear));

    g.s.move_object(&mut Sink::off(), bear, Zone::Graveyard, Place::Top)
        .unwrap();
    settled(&mut g);
    assert_eq!(g.s.object(crypt).attached_to(), None);

    g.s.phase_in(g.s.phasing_in_for(g.me)).unwrap();
    settled(&mut g);
    assert!(g.s.phased_out().is_empty());
    assert!(
        g.s.zone(ZoneKey::Of(g.me, Zone::Battlefield))
            .contains(crypt)
    );
}

/// The rule [CR 502.1]: "all phased-out permanents that the active player controlled when they phased
/// out phase in." P0 controls P1's creature through a control-changing effect as it phases out;
/// with the effect ended, it still phases in at P0's untap step (the ruling of Teferi's
/// Protection: "if the duration of the control-change effect expires before it phases in, that
/// permanent phases in under that other player's control as your next untap step begins"). The
/// phased-out state survives the move to the wide layout and back.
///
/// [CR 502.1]: https://yawgatog.com/resources/magic-rules/#R5021
#[test]
fn a_permanent_phases_in_for_who_controlled_it_as_it_phased_out() {
    let mut g = Game::new(Profile::EXACT);
    let bear = g.give(g.them, "Test Bear", Zone::Battlefield);
    let source = CardIx::FIRST;
    let stolen = Continuous::Layer(g.s.permanent_at(bear).unwrap(), LayerChange::Control(g.me));
    g.s.start_effect(source, stolen, Duration::EndOfTurn)
        .unwrap();
    settled(&mut g);
    assert_eq!(g.s.controller(bear), g.me);

    g.s.phase_out(&g.t, g.s.permanents_in(Bitboard::single(bear)))
        .unwrap();
    g.s.expire(Duration::EndOfTurn);
    settled(&mut g);
    assert_eq!(g.s.phasing_in_for(g.me).slots(), Bitboard::single(bear));
    assert!(g.s.phasing_in_for(g.them).is_empty());

    let wide = g.s.widen();
    check(&wide, &g.t);
    assert_eq!(wide.phased_out().count(), 1);

    g.s.phase_in(g.s.phasing_in_for(g.me)).unwrap();
    settled(&mut g);
    assert_eq!(g.s.controller(bear), g.them);
    assert!(g.s.memos(bear).iter().next().is_none());
}

/// The rule [CR 702.26f]: "effects with “for as long as” durations that track that permanent (see
/// rule 611.2b) end when that permanent phases out because they can no longer see it." P0's
/// creature holds an effect that gives P0 the artifact P1 controls. The artifact goes back as
/// the creature phases out, and stays there once the creature phases in.
///
/// [CR 702.26f]: https://yawgatog.com/resources/magic-rules/#R70226f
#[test]
fn an_effect_bound_to_a_permanent_ends_as_that_permanent_phases_out() {
    let mut g = Game::new(Profile::EXACT);
    let bear = g.give(g.me, "Test Bear", Zone::Battlefield);
    let crypt = g.give(g.them, "Test Crypt", Zone::Battlefield);
    let holder = g.s.permanent_at(bear).unwrap();
    let taken = Continuous::Layer(g.s.permanent_at(crypt).unwrap(), LayerChange::Control(g.me));
    g.s.start_bound(holder, CardIx::FIRST, taken, Duration::WhileSourceHere)
        .unwrap();
    settled(&mut g);
    assert_eq!(g.s.controller(crypt), g.me);

    g.s.phase_out(&g.t, g.s.permanents_in(Bitboard::single(bear)))
        .unwrap();
    settled(&mut g);
    assert_eq!(g.s.controller(crypt), g.them);

    g.s.phase_in(g.s.phasing_in_for(g.me)).unwrap();
    settled(&mut g);
    assert_eq!(g.s.controller(crypt), g.them);
}

/// See [CR 702.26d]: "The phasing event doesn’t actually cause a permanent to change zones". An
/// effect that lasts until P0's creature leaves the battlefield goes on while that creature is
/// phased out and once it has phased in, and ends as it leaves.
///
/// [CR 702.26d]: https://yawgatog.com/resources/magic-rules/#R70226d
#[test]
fn an_effect_until_a_permanent_leaves_goes_on_while_it_is_phased_out() {
    let mut g = Game::new(Profile::EXACT);
    let bear = g.give(g.me, "Test Bear", Zone::Battlefield);
    let crypt = g.give(g.them, "Test Crypt", Zone::Battlefield);
    let holder = g.s.permanent_at(bear).unwrap();
    let taken = Continuous::Layer(g.s.permanent_at(crypt).unwrap(), LayerChange::Control(g.me));
    g.s.start_bound(holder, CardIx::FIRST, taken, Duration::UntilSourceLeaves)
        .unwrap();
    settled(&mut g);

    g.s.phase_out(&g.t, g.s.permanents_in(Bitboard::single(bear)))
        .unwrap();
    settled(&mut g);
    assert_eq!(g.s.controller(crypt), g.me);

    g.s.phase_in(g.s.phasing_in_for(g.me)).unwrap();
    settled(&mut g);
    assert_eq!(g.s.controller(crypt), g.me);

    g.s.move_object(&mut Sink::off(), bear, Zone::Graveyard, Place::Top)
        .unwrap();
    settled(&mut g);
    assert_eq!(g.s.controller(crypt), g.them);
}

/// See [CR 514.2]: "all damage marked on permanents (including phased-out permanents) is removed".
///
/// [CR 514.2]: https://yawgatog.com/resources/magic-rules/#R5142
#[test]
fn cleanup_removes_damage_from_a_phased_out_permanent() {
    let mut g = Game::new(Profile::EXACT);
    let bear = g.give(g.them, "Test Bear", Zone::Battlefield);
    settled(&mut g);
    let permanent = g.s.permanent_at(bear).unwrap();
    let _ = g.s.mark_damage(permanent.into(), permanent, 1, false);
    g.s.phase_out(&g.t, g.s.permanents_in(Bitboard::single(bear)))
        .unwrap();
    assert!(g.s.phased_out().contains(bear));
    assert_eq!(g.s.object(bear).damage(), 1);

    g.at(g.me, TurnStep::End);
    turn::end_step(&mut g.s, &g.t, &mut g.x.events).unwrap();
    assert_eq!(g.s.turn().step(), TurnStep::Cleanup);
    assert!(g.s.phased_out().contains(bear));

    turn::begin_turn(&mut g.s, &g.t, &mut g.x.events).unwrap();
    assert_eq!(g.s.turn().active(), g.them);
    assert_eq!(g.s.turn().step(), TurnStep::Upkeep);
    assert_eq!(g.s.permanent_at(bear), Some(permanent));
    assert_eq!(g.s.object(bear).damage(), 0);
}

/// A turn-start checkpoint records each permanent by its own card, its counters and what it is
/// attached to, so a board with a phased-out permanent, or with a merged permanent whose other
/// cards are in no zone the checkpoint lists ([CR 731.2]): "That permanent becomes a merged
/// permanent represented by the card or copy that represented that object in addition to any
/// other components that were representing it", is reported as one no game may be rebuilt
/// from ([`State::off_board`]).
///
/// [CR 731.2]: https://yawgatog.com/resources/magic-rules/#R7312
#[test]
fn a_board_with_a_phased_out_or_merged_permanent_is_not_rebuilt() {
    let mut g = Game::new(Profile::EXACT);
    let bear = g.give(g.me, "Test Bear", Zone::Battlefield);
    let other = g.give(g.me, "Test Bear", Zone::Hand);
    settled(&mut g);
    g.s.board().set_step(TurnStep::Upkeep);
    assert_eq!(g.s.off_board(&g.t), None);

    g.s.board().place(other, Zone::Stack).unwrap();
    let card = g.s.spell(g.s.object_ref(other)).unwrap();
    let onto = g.s.permanent_at(bear).unwrap();
    g.s.merge(&mut Sink::off(), card, FaceIx::FRONT, onto, true)
        .unwrap();
    settled(&mut g);
    assert_eq!(
        g.s.off_board(&g.t).as_deref(),
        Some("Test Bear merged with other cards")
    );

    g.s.phase_out(&g.t, g.s.permanents_in(Bitboard::single(bear)))
        .unwrap();
    settled(&mut g);
    assert_eq!(g.s.off_board(&g.t).as_deref(), Some("Test Bear phased out"));
}

/// What is kept of a permanent as it phases out is read only while it is phased out. Once it phases
/// in, "the game once again treats it as though it exists" (see [CR 702.26c]), so its current
/// characteristics are read, and phasing out again keeps what it is then.
///
/// [CR 702.26c]: https://yawgatog.com/resources/magic-rules/#R70226c
#[test]
fn what_is_kept_of_a_phased_out_permanent_goes_as_it_phases_in() {
    let mut g = Game::new(Profile::EXACT);
    let bear = g.give(g.me, "Test Bear", Zone::Battlefield);
    settled(&mut g);
    let object = g.s.object_ref(bear);
    let base = g.s.derived(bear).power;
    for grown in [0, 1] {
        assert!(g.s.is_present(object));
        g.s.record_last_known(&g.t, g.s.permanent_at(bear).unwrap())
            .unwrap();
        g.s.phase_out(&g.t, g.s.permanents_in(Bitboard::single(bear)))
            .unwrap();
        settled(&mut g);
        assert!(g.s.is_current(object) && !g.s.is_present(object));
        let row = g.s.last_known(object).unwrap();
        assert_eq!(row.derived.power, base + grown);

        g.s.phase_in(g.s.phasing_in_for(g.me)).unwrap();
        settled(&mut g);
        assert!(g.s.is_present(object));
        assert!(g.s.last_known(object).is_none());
        let current = g.s.current(object).unwrap();
        let _ =
            g.s.add_counters(current, CounterKind::PlusOne, 1, true)
                .unwrap();
        settled(&mut g);
    }
}
