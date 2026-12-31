//! CR 400.6: before entry replacement effects run on objects moving face up to the
//! battlefield, every player who will be able to look at them there looks at them.

use vellum_card::{ChosenKind, Purpose};
use vellum_cards::{CARDS, names};
use vellum_engine::chosen::ChosenValue;
use vellum_engine::small::{apply, next};
use vellum_engine::{
    Choice, Decision, DecisionKind, Format, GameTable, Observation, Opt, Profile, Replay, Scratch,
    Seat, Slot, Small, State, TurnStep, Zone, compute_decision, observe, rederive, view,
};

fn setup(
    p0_card: &'static str,
    p1_card: &'static str,
) -> (State, GameTable, Scratch, Slot, Slot, Slot) {
    let p0_deck = &[(1, names::SHOW_AND_TELL), (1, p0_card), (18, names::ISLAND)];
    let p1_deck = &[(1, p1_card), (19, names::ISLAND)];
    let t = GameTable::new(Format::constructed(), &CARDS, [p0_deck, p1_deck]).unwrap();
    let mut s = State::new(&t, 7, Profile::EXACT).unwrap();
    let mut x = Scratch::new();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);

    let place = |s: &mut State, seat: Seat, name: &str, zone: Zone| -> Slot {
        let slot = s
            .library(seat)
            .iter()
            .copied()
            .find(|&slot| s.definition_name(&t, slot) == name)
            .unwrap();
        s.board().place(slot, zone).unwrap();
        slot
    };

    let show = place(&mut s, Seat::P0, names::SHOW_AND_TELL, Zone::Hand);
    let p0_choice = place(&mut s, Seat::P0, p0_card, Zone::Hand);
    for _ in 0..3 {
        place(&mut s, Seat::P0, names::ISLAND, Zone::Battlefield);
    }
    let p1_choice = place(&mut s, Seat::P1, p1_card, Zone::Hand);
    rederive(&mut s, &t).unwrap();
    let _ = next(&mut s, &t, &mut x, &mut Replay);
    (s, t, x, show, p0_choice, p1_choice)
}

fn current(s: &State, t: &GameTable, x: &mut Scratch) -> Decision {
    compute_decision(s, t, &mut x.events).unwrap()
}

fn pick(s: &mut State, t: &GameTable, x: &mut Scratch, mut pred: impl FnMut(Opt) -> bool) {
    let d = current(s, t, x);
    let choice = (0..d.len())
        .map(Choice::at)
        .find(|&c| d.candidates.option(c).is_some_and(&mut pred))
        .unwrap_or_else(|| panic!("option not found in {d:?}"));
    apply(s, t, x, &mut Replay, choice);
    let _ = next(s, t, x, &mut Replay);
}

#[test]
fn show_and_tell_reveals_griselbrand_before_pithing_needle_names_a_card() {
    let (mut s, t, mut x, show, griselbrand, needle) =
        setup(names::GRISELBRAND, names::PITHING_NEEDLE);

    assert!(!s.knows(Seat::P1, griselbrand));

    // P0 casts Show and Tell; both players pass so it resolves.
    pick(
        &mut s,
        &t,
        &mut x,
        |opt| matches!(opt, Opt::Cast { slot, .. } if slot == show),
    );
    while current(&s, &t, &mut x).kind == DecisionKind::Priority {
        pick(&mut s, &t, &mut x, |opt| matches!(opt, Opt::Pass));
    }

    // P0 chooses Griselbrand secretly (CR 101.4a).
    let d = current(&s, &t, &mut x);
    assert_eq!((d.player, d.kind), (Seat::P0, DecisionKind::ChooseUpTo));
    pick(&mut s, &t, &mut x, |opt| opt == Opt::Object(griselbrand));

    // While P1 is still choosing a card from hand, Griselbrand stays hidden.
    let d = current(&s, &t, &mut x);
    assert_eq!((d.player, d.kind), (Seat::P1, DecisionKind::ChooseUpTo));
    assert!(!s.knows(Seat::P1, griselbrand));
    assert_eq!(Observation::new(&s, Seat::P1).card(griselbrand), None);

    // P1 chooses Pithing Needle. Before Pithing Needle's entry replacement asks P1 to name
    // a card, both entering cards are looked at by all players (CR 400.6).
    pick(&mut s, &t, &mut x, |opt| opt == Opt::Object(needle));

    let d = current(&s, &t, &mut x);
    assert_eq!((d.player, d.prompt.purpose), (Seat::P1, Purpose::CardName));
    assert!(s.knows(Seat::P1, griselbrand));
    let expected_card = s.card_really_is(griselbrand);
    let obs = Observation::new(&s, Seat::P1);
    assert!(obs.knows(griselbrand));
    assert_eq!(obs.card(griselbrand), Some(expected_card));

    let shown = view(&s, &t, &mut x);
    let paused = Observation::paused(shown, &s, Seat::P1);
    assert!(paused.knows(griselbrand));
    assert_eq!(paused.card(griselbrand), Some(expected_card));

    let observed = observe(&s, &t, &mut x, Seat::P1);
    assert!(observed.knows(griselbrand));
    assert_eq!(observed.card(griselbrand), Some(expected_card));

    // P1 names Griselbrand and both permanents enter the battlefield.
    pick(&mut s, &t, &mut x, |opt| {
        matches!(
            opt,
            Opt::Number(n)
                if ChosenValue::<Small>::of_number(ChosenKind::CardName, n.into())
                    .is_some_and(|v| v.name(&t) == names::GRISELBRAND)
        )
    });
    assert_eq!(s.object(griselbrand).zone(), Zone::Battlefield);
    assert_eq!(s.object(needle).zone(), Zone::Battlefield);
    let d = current(&s, &t, &mut x);
    assert!(
        !(0..d.len()).any(|i| matches!(
            d.candidates.option(Choice::at(i)),
            Some(Opt::Activate { slot, .. }) if slot == griselbrand
        )),
        "Pithing Needle naming Griselbrand must block its activated ability"
    );
}

#[test]
fn show_and_tell_reveals_nonactive_players_card_before_active_player_names_a_card() {
    let (mut s, t, mut x, show, needle, griselbrand) =
        setup(names::PITHING_NEEDLE, names::GRISELBRAND);

    pick(
        &mut s,
        &t,
        &mut x,
        |opt| matches!(opt, Opt::Cast { slot, .. } if slot == show),
    );
    while current(&s, &t, &mut x).kind == DecisionKind::Priority {
        pick(&mut s, &t, &mut x, |opt| matches!(opt, Opt::Pass));
    }

    // P0 picks Pithing Needle, then P1 picks Griselbrand.
    pick(&mut s, &t, &mut x, |opt| opt == Opt::Object(needle));
    assert!(!s.knows(Seat::P0, griselbrand));
    pick(&mut s, &t, &mut x, |opt| opt == Opt::Object(griselbrand));

    // P0's Pithing Needle is prepared first in APNAP order, and P0 already sees P1's
    // Griselbrand before naming a card (CR 400.6).
    let d = current(&s, &t, &mut x);
    assert_eq!((d.player, d.prompt.purpose), (Seat::P0, Purpose::CardName));
    assert!(s.knows(Seat::P0, griselbrand));
    let expected_card = s.card_really_is(griselbrand);
    assert_eq!(
        Observation::new(&s, Seat::P0).card(griselbrand),
        Some(expected_card)
    );
    assert_eq!(
        observe(&s, &t, &mut x, Seat::P0).card(griselbrand),
        Some(expected_card)
    );
}

/// CR 724.4 gives the player controlling the turn the same view of the face-down
/// permanent as the player who manifests it (CR 708.5).
#[test]
fn controlling_a_turn_reveals_the_card_manifested_from_the_shared_library() {
    use vellum_cards::names::{FOREST, ISLAND, MASTERY_OF_THE_UNSEEN, MINDSLAVER, PLAINS};
    use vellum_scenario::Live;
    use vellum_scenario::prelude::{ME, P0, P1, Resolve, Scenario, THEM, advance_to};

    let scenario = Scenario::new("manifest during a controlled turn")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[MINDSLAVER, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[MASTERY_OF_THE_UNSEEN, PLAINS, PLAINS, PLAINS, PLAINS])
        .shared_library(&[ISLAND, FOREST, PLAINS]);
    let mut game = Live::new(&CARDS, &scenario).unwrap();
    game.act(ME.activates(MINDSLAVER, 0)).unwrap();
    game.act(ME.targets_player(THEM)).unwrap();
    game.act(Resolve).unwrap();
    game.act(advance_to(2, TurnStep::PrecombatMain)).unwrap();
    let card = game.state().library_cards_from_top(P1).next().unwrap();
    assert!(!game.state().knows(P0, card));
    game.act(ME.activates(MASTERY_OF_THE_UNSEEN, 1)).unwrap();
    game.act(Resolve).unwrap();
    let s = game.state();
    assert_eq!(s.controller(card), P1);
    assert!(s.object(card).face().is_face_down());
    assert!(s.knows(P1, card));
    assert!(s.knows(P0, card));
    vellum_engine::check_references(s, game.table()).unwrap();
}
