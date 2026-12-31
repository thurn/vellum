//! Counter changes while a trigger is on the stack and cards already in exile with counters.
//! Scenario setups can put a card in exile, but cannot give it counters there.

use vellum_card::{CounterKind, ObjectAbility};
use vellum_cards::{CARDS, names};
use vellum_engine::{
    Choice, DecisionKind, GameTable, Opt, Profile, Replay, Scratch, State, Step, TurnStep, Zone,
    apply, next,
};
use vellum_scenario::{P0, P1, Scenario, position};

/// Pass until the next priority window with the requested number of objects on the stack.
fn priority(s: &mut State, t: &GameTable, x: &mut Scratch, depth: usize) {
    s.set_profile(Profile {
        full_control: s.players(),
        ..s.profile()
    });
    for _ in 0..12 {
        let Step::Decide(d) = next(s, t, x, &mut Replay) else {
            panic!("unexpected game over")
        };
        assert_eq!(d.kind, DecisionKind::Priority);
        if s.stack().len() == depth {
            return;
        }
        let pass = d
            .candidates
            .options()
            .position(|opt| matches!(opt, Opt::Pass))
            .unwrap();
        apply(s, t, x, &mut Replay, Choice::at(pass));
    }
    panic!("no priority at stack depth {depth}");
}

#[test]
fn an_extra_egg_delays_the_return_and_changing_zones_breaks_the_trigger() {
    const DRAGON: &str = names::DARIGAAZ_REINCARNATED;
    let setup = Scenario::new("An egg remains as upkeep begins")
        .at(2, P1, TurnStep::End)
        .exile(P0, &[DRAGON]);
    for leaves in [false, true] {
        let (t, mut s) = position(&CARDS, &setup).unwrap();
        let mut x = Scratch::new();
        let slot = s.unstacked(s.in_zone(Zone::Exile)).sole().unwrap();
        let original = s.object_ref(slot);
        let egg = CounterKind::Egg;
        let _added = s
            .add_counters(s.current(original).unwrap(), egg, 1, false)
            .unwrap();
        priority(&mut s, &t, &mut x, 1);
        if leaves {
            s.board().place(slot, Zone::Graveyard).unwrap();
            s.board().place(slot, Zone::Exile).unwrap();
            assert_eq!(s.counters_of(slot, egg), 0);
        }
        let current = s.current(s.object_ref(slot)).unwrap();
        let _added = s.add_counters(current, egg, 1, false).unwrap();
        priority(&mut s, &t, &mut x, 0);
        assert_eq!(s.object(slot).zone(), Zone::Exile);
        assert_eq!(s.counters_of(slot, egg), 1);
    }
}

#[test]
fn karn_only_retrieves_a_card_its_controller_owns_even_with_two_karns() {
    const KARN: &str = names::KARN_SCION_OF_URZA;
    let setup = Scenario::new("Two Karns and two owners of silver counters")
        .battlefield(P0, &[KARN])
        .battlefield(P1, &[KARN])
        .exile(P0, &[names::ISLAND])
        .exile(P1, &[names::FOREST]);
    let (t, mut s) = position(&CARDS, &setup).unwrap();
    let mut x = Scratch::new();
    let cards = s.in_zone(Zone::Exile);
    for slot in s.unstacked(cards).sorted(|slot| slot) {
        let current = s.current(s.object_ref(slot)).unwrap();
        let _added = s
            .add_counters(current, CounterKind::Silver, 1, false)
            .unwrap();
    }
    activate(&mut s, &t, &mut x, 1);
    priority(&mut s, &t, &mut x, 0);
    for slot in s.unstacked(cards).sorted(|slot| slot) {
        let ours = s.object(slot).owner() == Some(P0);
        assert_eq!(
            s.object(slot).zone(),
            if ours { Zone::Hand } else { Zone::Exile }
        );
        assert_eq!(s.counters_of(slot, CounterKind::Silver), u8::from(!ours));
    }
}

fn activate(s: &mut State, t: &GameTable, x: &mut Scratch, index: usize) {
    let Step::Decide(d) = next(s, t, x, &mut Replay) else {
        panic!("unexpected game over")
    };
    let ability = d.candidates.options().position(|opt| {
        matches!(opt, Opt::Activate { ability: ObjectAbility::Own(i), .. } if i.index() == index)
    }).unwrap();
    apply(s, t, x, &mut Replay, Choice::at(ability));
}

#[test]
fn only_the_opponent_sees_a_pick_for_the_last_card_in_the_library() {
    let setup = Scenario::new("A lone revealed card")
        .battlefield(P0, &[names::KARN_SCION_OF_URZA])
        .library(P0, &[names::ISLAND]);
    let (t, mut s) = position(&CARDS, &setup).unwrap();
    let mut x = Scratch::new();
    s.set_profile(Profile {
        asks_targets: s.players(),
        ..s.profile()
    });
    activate(&mut s, &t, &mut x, 0);
    let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("unexpected game over")
    };
    assert_eq!(
        (d.player, d.kind, d.len()),
        (P1, DecisionKind::ChooseObject, 1)
    );
    let card = d.candidates.object(Choice(0)).unwrap();
    apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
    priority(&mut s, &t, &mut x, 0);
    assert_eq!(s.object(card).zone(), Zone::Hand);
    assert_eq!(s.counters_of(card, CounterKind::Silver), 0);
}
