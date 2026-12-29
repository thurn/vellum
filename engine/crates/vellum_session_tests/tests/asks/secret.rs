//! What a player votes for or chooses in secret: they alone are asked, with every answer offered and
//! none chosen for them, while the spell is on the stack.

use super::*;
use vellum_engine::Zone;
use vellum_session::prompt::Held;
use vellum_session::protocol::{PlayerView, StackItem};

#[derive(Default)]
struct Secrets {
    words: usize,
    players: usize,
}

impl DecisionVisitor for Secrets {
    fn decision<L: Layout>(&mut self, t: &GameTable, s: &State<L>, d: &Decision<L>) {
        if !matches!(d.prompt.purpose, Purpose::OneOf | Purpose::ChoosePlayer) {
            return;
        }
        let resolving = s.stack().last();
        let id = DecisionId {
            session: SessionId(1),
            seq: 1,
        };
        let mut scratch = Scratch::new();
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
        }
        let chooser = player_view(
            t,
            observe(s, t, &mut scratch, d.decider),
            Moment::Deciding(id, d, resolving),
            StopsSetting::SMART,
            &[],
        );
        assert!(matches!(
            chooser.stack_with_resolving().next_back(),
            Some(StackItem::Spell { .. })
        ));
        let held = Held::opening(&chooser, s, t, Some(d)).unwrap();
        let prompt = held.view();
        assert_eq!(d.len(), 2);
        if d.prompt.purpose == Purpose::ChoosePlayer {
            self.players += 1;
            assert_eq!(english(&prompt.subtitle), "Choose an opponent.");
            return;
        }
        self.words += 1;
        assert_eq!(english(&prompt.title), "Choose One");
        let labels: Vec<_> = prompt.buttons.iter().map(|b| english(&b.label)).collect();
        assert_eq!(labels, ["Silence", "Snitch"]);
        assert!(prompt.buttons.iter().all(|b| b.enabled && !b.primary));
    }
}

/// How many cards `view` shows in exile, none of which its viewer may look at.
fn face_down_in_exile(view: &PlayerView) -> usize {
    (view.objects.iter())
        .filter(|object| object.zone == Zone::Exile.into())
        .inspect(|card| assert_eq!(card.name, None))
        .count()
}

/// How many players were asked for a secret number, and how many cards in exile the players saw
/// then.
#[derive(Default)]
struct Numbers {
    asked: usize,
    exiled: usize,
}

impl DecisionVisitor for Numbers {
    fn decision<L: Layout>(&mut self, t: &GameTable, s: &State<L>, d: &Decision<L>) {
        if d.prompt.purpose != Purpose::OneOf {
            return;
        }
        self.asked += 1;
        let resolving = s.stack().last();
        let id = DecisionId {
            session: SessionId(1),
            seq: 1,
        };
        let mut scratch = Scratch::new();
        for seat in s.players().without(d.decider).in_seat_order() {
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
            self.exiled += face_down_in_exile(&waiting);
        }
        let chooser = player_view(
            t,
            observe(s, t, &mut scratch, d.decider),
            Moment::Deciding(id, d, resolving),
            StopsSetting::SMART,
            &[],
        );
        self.exiled += face_down_in_exile(&chooser);
        let held = Held::opening(&chooser, s, t, Some(d)).unwrap();
        let prompt = held.view();
        assert_eq!(english(&prompt.title), "Choose One");
        let labels: Vec<_> = prompt.buttons.iter().map(|b| english(&b.label)).collect();
        assert_eq!(labels, ["1", "2", "3"]);
        assert!(prompt.buttons.iter().all(|b| b.enabled && !b.primary));
    }
}

/// The controller and the targeted opponent each see three numbers, with none chosen for them and
/// no way to cancel.
#[test]
fn a_secret_number_is_asked_with_a_button_for_each() {
    let mut numbers = Numbers::default();
    for (_, scenarios) in library::by_card().filter(|&(name, _)| name == names::EXPERT_LEVEL_SAFE) {
        for scenario in scenarios {
            visit_with_layout(&CARDS, scenario, &mut numbers).unwrap_or_else(|e| panic!("{e}"));
        }
    }
    // Two players in each of five games, and again on a later turn of one of them.
    assert_eq!(numbers.asked, 12);
    assert!(numbers.exiled > 0);
}

#[test]
fn only_the_player_who_answers_in_secret_is_prompted() {
    let mut secrets = Secrets::default();
    for card in [names::MOB_VERDICT, names::PRISONERS_DILEMMA] {
        let (_, scenarios) = (library::by_card())
            .find(|&(name, _)| name == card)
            .unwrap();
        for scenario in scenarios {
            visit_with_layout(&CARDS, scenario, &mut secrets).unwrap_or_else(|e| panic!("{e}"));
        }
    }
    // Three voters in each of three games, and two opponents in each of four.
    assert_eq!((secrets.players, secrets.words), (9, 8));
}
