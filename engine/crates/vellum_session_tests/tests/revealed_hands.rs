//! What the caster of a hand-reveal spell sees of the revealed hand. Matching Arena, a hand
//! the caster picks a card from is shown in the chooser only, and none of it is held up in the
//! Revealed Cards pile: after Thoughtseize's pick, Arena's table has no pile
//! (`3SEgIYXJgdQ` 6:32.0 and `SswBO8aOOgc` 28:06.0). Before this was so, a hand revealed by
//! Thought-Knot Seer stayed in the pile until the player closed it. A hand revealed with no
//! pick, as Cabal Therapy's, stays face up in its owner's hand row instead: before this was
//! so, it stood in the pile, fanned too tightly to read, for turns after the spell resolved.

use crate::common::views;
use crate::play::Play;

use vellum_cards::names::{
    BRAINGEYSER, CABAL_THERAPY, COUNTERSPELL, FRIENDLY_FIRE, GRIZZLY_BEARS, MOUNTAIN, PLAINS,
    PORTABLE_HOLE, SWAMP, THOUGHTSEIZE,
};
use vellum_scenario::prelude::{ME, P0, P1, Resolve, Scenario, TurnStep};
use vellum_session::protocol::{Candidate, Kind, Side, ZoneName};
use vellum_session::script::Act;
use vellum_session::{CandidateIndex, Status};

const THERAPY_HAND: Scenario = Scenario::new("Cabal Therapy reveals a three-card hand")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[CABAL_THERAPY])
    .battlefield(P0, &[SWAMP])
    .hand(P1, &[COUNTERSPELL, PORTABLE_HOLE, PLAINS])
    .library(P0, &[PLAINS; 4])
    .library(P1, &[PLAINS; 4]);

const THOUGHTSEIZE_HAND: Scenario = Scenario::new("Thoughtseize reveals a two-spell hand")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[THOUGHTSEIZE])
    .battlefield(P0, &[SWAMP])
    .hand(P1, &[COUNTERSPELL, PORTABLE_HOLE, PLAINS])
    .library(P0, &[PLAINS; 4])
    .library(P1, &[PLAINS; 4]);

/// Answers the human's open decision with the candidate `wanted` names, and returns the
/// scripts of every view up to their next decision, with the play at that decision.
fn answer(play: &mut Play, wanted: impl Fn(&Candidate) -> bool) -> Vec<String> {
    let decision = play.decision();
    let index = (decision.candidates.iter())
        .position(|c| wanted(&c.option))
        .unwrap_or_else(|| panic!("no such candidate among {:?}", decision.candidates));
    let answer = (play.game)
        .answer(decision.id, CandidateIndex(index as u16))
        .unwrap();
    play.game.choose(answer);
    let mut scripts = Vec::new();
    while let Some(view) = play.game.next_view() {
        scripts.extend(view.script.as_ref().map(ToString::to_string));
        play.view = view;
    }
    scripts
}

#[test]
fn a_hand_the_caster_picks_from_is_not_held_up_in_revealed_cards() {
    let mut play = Play::scenario(&THOUGHTSEIZE_HAND);
    let mut scripts = answer(&mut play, |c| matches!(c, Candidate::Cast { .. }));
    let opponent = Candidate::Player {
        player: Side::OPPONENT,
    };
    if play
        .decision()
        .candidates
        .iter()
        .any(|c| c.option == opponent)
    {
        scripts.extend(answer(&mut play, |c| *c == opponent));
    }
    while play.decision().kind == Kind::Priority {
        scripts.extend(answer(&mut play, |c| *c == Candidate::Pass));
    }
    let hole = play.named(PORTABLE_HOLE, ZoneName::Hand, Side::OPPONENT)[0];
    assert!(
        (play.decision().candidates.iter()).any(|c| c.option == Candidate::Object { slot: hole }),
        "Thoughtseize asks for a card of the revealed hand: {:?}",
        play.decision().candidates
    );
    scripts.extend(answer(&mut play, |c| {
        *c == Candidate::Object { slot: hole }
    }));
    assert!(
        !matches!(play.view.status, Status::Deciding { .. })
            || play.decision().kind == Kind::Priority,
        "the pick ends Thoughtseize"
    );
    let all = scripts.join("\n");
    assert!(
        !all.contains("showcase"),
        "the revealed hand is shown by the chooser, not the Revealed Cards pile:\n{all}"
    );
    assert!(
        all.contains("(Portable Hole) hand>graveyard"),
        "the picked card is discarded:\n{all}"
    );
}

#[test]
fn a_hand_revealed_with_no_pick_stays_in_its_row_and_out_of_revealed_cards() {
    let mut play = Play::scenario(&THERAPY_HAND);
    let mut scripts = answer(&mut play, |c| matches!(c, Candidate::Cast { .. }));
    let opponent = Candidate::Player {
        player: Side::OPPONENT,
    };
    // Cast, target, pass, then name Counterspell.
    for _ in 0..8 {
        let Status::Deciding { decision } = &play.view.status else {
            break;
        };
        if decision.candidates.iter().any(|c| c.option == opponent) {
            scripts.extend(answer(&mut play, |c| *c == opponent));
        } else if decision.kind == Kind::Priority {
            if play
                .named(CABAL_THERAPY, ZoneName::Graveyard, Side::YOU)
                .len()
                == 1
            {
                break;
            }
            scripts.extend(answer(&mut play, |c| *c == Candidate::Pass));
        } else {
            let named = (decision.candidates.iter())
                .find(|c| format!("{:?}", c.label).contains(COUNTERSPELL))
                .map(|c| c.option.clone())
                .expect("Counterspell is a name to choose");
            scripts.extend(answer(&mut play, |c| *c == named));
        }
    }
    assert_eq!(
        play.named(CABAL_THERAPY, ZoneName::Graveyard, Side::YOU)
            .len(),
        1,
        "Cabal Therapy resolves"
    );
    let all = scripts.join("\n");
    assert!(
        !all.contains("showcase"),
        "the revealed hand is not held up in the Revealed Cards pile:\n{all}"
    );
    assert!(
        all.contains("(Counterspell) hand>graveyard"),
        "the named card is discarded:\n{all}"
    );
}

#[test]
fn a_card_revealed_at_random_is_held_up_to_its_owner_too() {
    const BOARD: Scenario = Scenario::new("Friendly Fire picks a card of the other hand")
        .battlefield(P0, &[MOUNTAIN; 4])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[FRIENDLY_FIRE])
        .hand(P1, &[BRAINGEYSER, BRAINGEYSER])
        .actions(&[ME.casts(FRIENDLY_FIRE), Resolve]);
    let frames = views(&BOARD, |_, _, _| {});
    for seat in [0, 1] {
        let shown: Vec<_> = frames
            .iter()
            .flat_map(|pair| &pair[seat].script.as_ref().unwrap().beats)
            .flatten()
            .filter_map(|step| match &step.act {
                Act::Showcase { object } => object.name.as_deref(),
                _ => None,
            })
            .collect();
        assert_eq!(shown, [BRAINGEYSER], "seat {seat}");
    }
}
