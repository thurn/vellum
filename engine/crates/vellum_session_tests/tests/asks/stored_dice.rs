//! The chooser of stored results to reroll: each press toggles one die, one button answers with all
//! of them, and every seat sees the results on the permanent.

use super::{
    CARDS, Decision, DecisionId, DecisionVisitor, GameTable, Layout, Moment, Purpose, Scratch,
    SessionId, State, StopsSetting, english, library, names, observe, player_view,
    visit_with_layout,
};
use vellum_engine::Choice;
use vellum_session::prompt::{ButtonId, Click, Clicked, Held};

const CENTAUR: &str = names::CENTAUR_OF_ATTENTION;

struct Presses {
    asked: usize,
}

const fn die(index: u16) -> Click {
    Click::Button {
        button: ButtonId::Option { index },
    }
}

const CONFIRM: Click = Click::Button {
    button: ButtonId::Confirm,
};

fn labels(held: &Held) -> Vec<String> {
    (held.view().buttons.iter())
        .map(|button| english(&button.label))
        .collect()
}

impl DecisionVisitor for Presses {
    fn decision<L: Layout>(&mut self, t: &GameTable, s: &State<L>, d: &Decision<L>) {
        // Done and the five places: the first question of a reroll.
        if d.prompt.purpose != Purpose::RerollStoredDice || d.len() != 6 {
            return;
        }
        self.asked += 1;
        let resolving = s.stack().last();
        let id = DecisionId {
            session: SessionId(1),
            seq: 1,
        };
        let mut scratch = Scratch::new();
        let chooser = player_view(
            t,
            observe(s, t, &mut scratch, d.decider),
            Moment::Deciding(id, d, resolving),
            StopsSetting::SMART,
            &[],
        );
        let mut held = Held::opening(&chooser, s, t, Some(d)).unwrap();
        // The two 6s and the two 4s are options of their own.
        assert_eq!(labels(&held), ["6", "6", "4", "4", "1", "Decline"]);
        let press = |held: &mut Held, click| held.click(s, t, Some(d), click);
        assert!(matches!(press(&mut held, die(2)), Clicked::Changed));
        assert_eq!(labels(&held).last().unwrap(), "Done");
        // A second press takes the die back.
        assert!(matches!(press(&mut held, die(2)), Clicked::Changed));
        assert_eq!(labels(&held).last().unwrap(), "Decline");
        let Clicked::Answers(mut declined) = press(&mut held, CONFIRM) else {
            panic!("Decline answers");
        };
        assert_eq!(declined.answer(s, d), Some(Choice(0)));
        // The last die pressed first: the answers go in the order of the places.
        press(&mut held, die(5));
        press(&mut held, die(2));
        let Clicked::Answers(mut run) = press(&mut held, CONFIRM) else {
            panic!("Done answers with the dice chosen");
        };
        assert_eq!(run.answer(s, d), Some(Choice(2)));

        for seat in s.opponents_of(d.decider).in_seat_order() {
            let waiting = player_view(
                t,
                observe(s, t, &mut scratch, seat),
                Moment::WaitingForHuman {
                    decision: Some(d),
                    resolving,
                },
                StopsSetting::SMART,
                &[],
            );
            assert!(Held::opening(&waiting, s, t, Some(d)).is_none());
            let centaur = (waiting.objects.iter())
                .find(|object| object.noted.is_some())
                .unwrap();
            assert_eq!(centaur.noted.as_deref(), Some("6, 6, 4, 4, 1"));
        }
    }
}

#[test]
fn stored_dice_are_toggled_and_answered_together() {
    let scenario = library::by_card()
        .filter(|&(name, _)| name == CENTAUR)
        .flat_map(|(_, scenarios)| scenarios)
        .find(|scenario| scenario.name.starts_with("one of two results"))
        .unwrap();
    let mut presses = Presses { asked: 0 };
    visit_with_layout(&CARDS, scenario, &mut presses).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(presses.asked, 1);
}
