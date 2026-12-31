//! Rolls to visit Attractions and their prizes, as both seats see their scripts: the die, then
//! every Attraction it visits at once, then the abilities that trigger; and the word that a prize is
//! claimed, then what the prize does.

use vellum_cards::names::{INFORMATION_BOOTH, LINE_CUTTER, PICK_A_BEEBLE};
use vellum_session::protocol::ZoneName;
use vellum_session::script::{Act, AffectTone, Notice, Script, Step, Subject};

use crate::common;

/// The scripts of both seats in every view of the scenario of `card` named `name`.
fn played(card: &str, name: &str) -> [Vec<Script>; 2] {
    let scenario = vellum_cards::library::by_card()
        .filter(|&(owner, _)| owner == card)
        .flat_map(|(_, cases)| cases)
        .find(|scenario| scenario.name == name)
        .expect("a scenario of the rules library");
    let views = common::large_views(scenario);
    [0, 1].map(|seat| {
        (views.iter())
            .map(|views| views[seat].script.clone().expect("a view's script"))
            .collect()
    })
}

/// The beats of `scripts` from the first that announces what `starts` accepts.
fn beats_from(scripts: &[Script], starts: impl Fn(&Notice) -> bool) -> Vec<&[Step]> {
    (scripts.iter())
        .flat_map(|script| script.beats.iter().map(|beat| &beat[..]))
        .skip_while(|beat| {
            !(beat.iter())
                .any(|step| matches!(&step.act, Act::Announce { notice } if starts(notice)))
        })
        .collect()
}

fn marked(beat: &[Step]) -> Vec<Subject> {
    (beat.iter())
        .filter_map(|step| match step.act {
            Act::Affect {
                subject,
                tone: AffectTone::Helpful,
            } => Some(subject),
            _ => None,
        })
        .collect()
}

#[test]
fn both_seats_see_the_die_and_then_every_attraction_it_visits_together() {
    for (roll, name, visited) in [
        (
            6,
            "Line Cutter's roll of 6 visits both printings of Information Booth",
            2,
        ),
        (
            2,
            "Line Cutter's roll of 2 visits only the printing of Information Booth lit on 2",
            1,
        ),
        (
            1,
            "Line Cutter's roll of 1 visits neither printing of Information Booth",
            0,
        ),
    ] {
        for scripts in played(LINE_CUTTER, name) {
            let beats = beats_from(
                &scripts,
                |notice| matches!(notice, Notice::DieRoll { sides: 6, result, .. } if *result == roll),
            );
            assert!(marked(beats[0]).is_empty(), "{name}: the die comes first");
            let marks: Vec<_> = (beats.iter())
                .map(|beat| marked(beat))
                .filter(|marks| !marks.is_empty())
                .collect();
            if visited == 0 {
                assert!(marks.is_empty(), "{name}: {marks:?}");
                continue;
            }
            assert_eq!(marks.len(), 1, "{name}: one beat marks them all");
            assert_eq!(marks[0].len(), visited, "{name}");
            assert_eq!(marked(beats[1]), marks[0], "{name}: straight after the die");
        }
    }
}

#[test]
fn both_seats_see_the_visit_of_a_main_phase() {
    for scripts in played(
        INFORMATION_BOOTH,
        "the next precombat main phase of the player with Information Booth rolls once",
    ) {
        let beats = beats_from(&scripts, |notice| matches!(notice, Notice::DieRoll { .. }));
        assert!(marked(beats[0]).is_empty());
        assert_eq!(marked(beats[1]).len(), 1);
    }
}

#[test]
fn both_seats_see_a_prize_before_what_it_does() {
    let prize = |notice: &Notice| matches!(notice, Notice::Prize { .. });
    for scripts in played(
        PICK_A_BEEBLE,
        "a sixth luck counter claims the prize of Pick-a-Beeble",
    ) {
        let beats = beats_from(&scripts, prize);
        assert_eq!(beats[0].len(), 1, "the notice has a beat of its own");
        // The Treasures come first, and the Attraction that the prize opens last. How each one
        // arrives, by appearing or by flying from its deck, is not what this test is about.
        let arrivals: Vec<_> = (beats[1..].iter().copied().flatten())
            .filter_map(|step| match &step.act {
                Act::Appear { object, .. } | Act::Fly { object, .. }
                    if object.zone == ZoneName::Battlefield =>
                {
                    object.name.as_deref()
                }
                _ => None,
            })
            .collect();
        assert_eq!(arrivals, ["Treasure Token", INFORMATION_BOOTH]);
    }
    for scripts in played(
        PICK_A_BEEBLE,
        "five luck counters claim no prize of Pick-a-Beeble",
    ) {
        assert!(beats_from(&scripts, prize).is_empty());
    }
}
