//! A library reveal is public before any cards move. A private look shows only the
//! chooser the cards and lets them change their mind until they submit.

use crate::common::views;
use crate::play::Play;
use vellum_cards::names::{
    ANIMISTS_AWAKENING, AO_THE_DAWN_SKY, CARTOGRAPHERS_SURVEY, ELVISH_REJUVENATOR,
    ELVISH_VISIONARY, FOREST, ISLAND, LLANOWAR_ELVES, MIND_STONE, ORNITHOPTER, PLAINS, ROD_OF_RUIN,
    SYLVAN_MESSENGER, THRABEN_INSPECTOR, VOLDAREN_EPICURE, WRATH_OF_GOD,
};
use vellum_engine::card::Purpose;
use vellum_scenario::prelude::{Action, DecisionKind, ME, P0, Pick, Resolve, Scenario, stack};
use vellum_session::prompt::ButtonId;
use vellum_session::protocol::{Candidate, Kind, Side, ZoneName};
use vellum_session::script::Act;

const fn messenger(library: &'static [&'static str]) -> Scenario {
    const ACTIONS: &[Action] = &[ME.casts(SYLVAN_MESSENGER), Resolve, Resolve];
    Scenario::new("a short library")
        .battlefield(P0, &[FOREST; 4])
        .hand(P0, &[SYLVAN_MESSENGER])
        .library(P0, library)
        .actions(ACTIONS)
}

#[test]
fn both_seats_see_the_whole_reveal_even_when_it_misses() {
    const HITS: Scenario = messenger(&[LLANOWAR_ELVES, ISLAND, ELVISH_VISIONARY]);
    const MISS: Scenario = messenger(&[ISLAND, ISLAND]);
    const LAST_HIT: Scenario = messenger(&[LLANOWAR_ELVES]);
    const LAST_MISS: Scenario = messenger(&[ISLAND]);
    for (board, faces) in [
        (&LAST_HIT, vec![LLANOWAR_ELVES]),
        (&LAST_MISS, vec![ISLAND]),
        (&HITS, vec![LLANOWAR_ELVES, ISLAND, ELVISH_VISIONARY]),
        (&MISS, vec![ISLAND, ISLAND]),
    ] {
        let frames = views(board, |_, _, _| {});
        for seat in [0, 1] {
            let beats: Vec<_> = frames
                .iter()
                .flat_map(|pair| &pair[seat].script.as_ref().unwrap().beats)
                .collect();
            let mut shown = Vec::new();
            let mut hits = Vec::new();
            for (index, beat) in beats.iter().enumerate() {
                for step in *beat {
                    match &step.act {
                        Act::Showcase { object } => {
                            shown.push((index, object.printed_name().unwrap()));
                        }
                        Act::Fly {
                            from: ZoneName::Library,
                            object,
                            ..
                        } if object.zone == ZoneName::Hand => {
                            hits.push(index);
                        }
                        _ => {}
                    }
                }
            }
            assert_eq!(shown.len(), faces.len(), "seat {seat}: {shown:?}");
            let reveal = shown[0].0;
            for name in &faces {
                assert!(shown.contains(&(reveal, *name)), "{shown:?}");
            }
            assert_eq!(
                hits.len(),
                faces.iter().filter(|&&name| name != ISLAND).count()
            );
            assert!(hits.iter().all(|index| *index > reveal));
        }
    }
}

#[test]
fn a_public_reveal_sends_the_hits_together_and_returns_the_rest_face_down() {
    const BOARD: Scenario = Scenario::new("reveal four and put the lands onto the battlefield")
        .battlefield(P0, &[FOREST; 5])
        .hand(P0, &[ANIMISTS_AWAKENING])
        .library(P0, &[ISLAND, MIND_STONE, PLAINS, ORNITHOPTER, FOREST])
        .actions(&[ME.casts(ANIMISTS_AWAKENING), ME.x(4), Resolve]);
    let frames = views(&BOARD, |_, _, _| {});
    for seat in [0, 1] {
        let beats = frames
            .iter()
            .flat_map(|pair| &pair[seat].script.as_ref().unwrap().beats);
        let mut timings = frames
            .iter()
            .flat_map(|pair| &pair[seat].script.as_ref().unwrap().timing);
        let mut revealed = Vec::new();
        let mut hits = Vec::new();
        let mut rest = Vec::new();
        for (i, beat) in beats.enumerate() {
            for step in beat {
                let timing = timings.next().unwrap();
                match &step.act {
                    Act::Showcase { .. } => revealed.push(i),
                    Act::Fly {
                        from: ZoneName::Library,
                        object,
                        ..
                    } => match object.zone {
                        ZoneName::Battlefield => {
                            assert!(object.tapped);
                            assert_eq!(
                                timing.with,
                                !hits.is_empty(),
                                "start both flights together"
                            );
                            hits.push(i);
                        }
                        ZoneName::Library => {
                            assert!(object.name.is_none());
                            rest.push(i);
                        }
                        _ => {}
                    },
                    _ => {}
                }
            }
        }
        assert_eq!(revealed.len(), 4, "seat {seat}");
        assert_eq!(revealed, [revealed[0]; 4]);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0], hits[1]);
        assert!(hits[0] > revealed[0]);
        assert_eq!(rest.len(), 2);
        assert!(rest.iter().all(|&i| i >= hits[0]));
    }
}

fn cast_and_pass(board: &Scenario) -> Play {
    let mut play = Play::scenario(board);
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    pass(&mut play);
    play
}

fn pass(play: &mut Play) {
    while play.decision().kind == Kind::Priority {
        play.choose(|c| *c == Candidate::Pass);
    }
}

#[test]
fn an_optional_land_opens_empty_and_can_be_declined_by_submitting_zero() {
    const BOARD: Scenario = Scenario::new("one land")
        .battlefield(P0, &[FOREST; 3])
        .hand(P0, &[ELVISH_REJUVENATOR])
        .library(P0, &[ISLAND, MIND_STONE, ORNITHOPTER]);
    let mut play = cast_and_pass(&BOARD);
    let open = play.prompt();
    assert!(open.contains("Choose Up To One"), "{open}");
    assert!(open.contains("confirm[Submit 0]"), "{open}");
    let land = play.named(ISLAND, ZoneName::Library, Side::YOU)[0];
    play.on(land);
    assert_eq!(play.on(land).as_deref(), Some(open.as_str()));
    assert_eq!(play.press(ButtonId::Confirm), None);
    assert!(
        play.named(ISLAND, ZoneName::Battlefield, Side::YOU)
            .is_empty()
    );
}

#[test]
fn the_other_seat_sees_backs_until_both_lands_arrive_tapped() {
    const BOARD: Scenario = Scenario::new("two tapped lands")
        .battlefield(P0, &[FOREST; 4])
        .hand(P0, &[CARTOGRAPHERS_SURVEY])
        .library(P0, &[ISLAND, PLAINS, MIND_STONE])
        .actions(&[
            ME.casts(CARTOGRAPHERS_SURVEY),
            Resolve,
            ME.picks_up_to(ISLAND),
            ME.picks_up_to(PLAINS),
        ]);
    let frames = views(&BOARD, |_, _, _| {});
    for pair in &frames {
        for card in &pair[1].objects {
            if card.zone == ZoneName::Library {
                assert!(card.name.is_none());
            }
        }
    }
    for seat in [0, 1] {
        let beats = frames
            .iter()
            .flat_map(|pair| &pair[seat].script.as_ref().unwrap().beats);
        let mut entries = Vec::new();
        for (i, beat) in beats.enumerate() {
            for step in beat {
                assert!(!matches!(step.act, Act::Showcase { .. }));
                if let Act::Fly {
                    from: ZoneName::Library,
                    object,
                    ..
                } = &step.act
                    && object.zone == ZoneName::Battlefield
                {
                    assert!(object.tapped);
                    entries.push(i);
                }
            }
        }
        assert_eq!(entries.len(), 2, "seat {seat}");
        assert_eq!(entries[0], entries[1]);
    }
}

const fn dragon(library: &'static [&'static str]) -> Scenario {
    Scenario::new("total mana value four")
        .battlefield(P0, &[AO_THE_DAWN_SKY, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[WRATH_OF_GOD])
        .library(P0, library)
}

#[test]
fn a_combined_limit_blocks_an_expensive_pair_until_the_first_pick_is_undone() {
    const BOARD: Scenario = dragon(&[ROD_OF_RUIN, MIND_STONE, ORNITHOPTER, ISLAND]);
    let mut play = cast_and_pass(&BOARD);
    play.choose(|c| *c == Candidate::Number { n: 0 });
    pass(&mut play);
    assert!(play.decision().prompt.is(Purpose::Look));
    let open = play.prompt();
    assert!(open.contains("Choose Any Number"), "{open}");
    assert!(open.contains("confirm[Submit 0]"), "{open}");
    assert_eq!(
        crate::common::english(&play.decision().prompt.subtitle),
        "Put any number of nonland permanent cards with total mana value 4 or less onto the battlefield."
    );
    let [rod, stone, free] = [ROD_OF_RUIN, MIND_STONE, ORNITHOPTER]
        .map(|name| play.named(name, ZoneName::Library, Side::YOU)[0]);
    let full = play.on(rod).unwrap();
    assert!(full.contains("Submit 4/4"), "{full}");
    assert_eq!(play.on(stone), Some(full));
    play.on(rod);
    play.on(stone);
    play.on(free);
    assert_eq!(play.press(ButtonId::Confirm), None);
    for name in [MIND_STONE, ORNITHOPTER] {
        assert_eq!(play.named(name, ZoneName::Battlefield, Side::YOU).len(), 1);
    }
}

#[test]
fn three_creatures_arrive_together_before_their_three_triggers() {
    const BOARD: Scenario = dragon(&[
        THRABEN_INSPECTOR,
        ELVISH_VISIONARY,
        VOLDAREN_EPICURE,
        ISLAND,
    ])
    .actions(&[
        ME.casts(WRATH_OF_GOD),
        Resolve,
        ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
        Resolve,
        ME.picks_up_to(THRABEN_INSPECTOR),
        ME.picks_up_to(ELVISH_VISIONARY),
        ME.picks_up_to(VOLDAREN_EPICURE),
        ME.chooses(DecisionKind::TriggerOrder, THRABEN_INSPECTOR),
        ME.chooses(DecisionKind::TriggerOrder, ELVISH_VISIONARY),
        stack(3),
        Resolve,
        Resolve,
        Resolve,
    ]);
    let frames = views(&BOARD, |_, _, _| {});
    for seat in [0, 1] {
        let arrival = frames
            .iter()
            .position(|pair| {
                let script = pair[seat].script.as_ref().unwrap();
                script.beats.iter().any(|beat| {
                    let entries = beat.iter().filter(|step| {
                        matches!(&step.act, Act::Fly { from: ZoneName::Library, object, .. }
                        if object.zone == ZoneName::Battlefield)
                    });
                    entries.count() == 3
                })
            })
            .expect("three flights together");
        let triggers = frames
            .iter()
            .position(|pair| pair[seat].stack.len() == 3)
            .unwrap();
        assert!(arrival < triggers);
    }
}
