//! The player dealt damage chooses while the other seats see the resolving trigger.

use super::*;
use vellum_engine::Choice;
use vellum_session::prompt::{ButtonId, Click, Clicked, Held};
use vellum_session::protocol::StackItem;

const SOURCE: &str = names::DAMOCLES_BASE_SWORD_OF_KANG;

#[derive(Default)]
struct Choices {
    offered: usize,
    separate_sacrifice: bool,
    source_gone: bool,
    second_opponent: bool,
}

impl DecisionVisitor for Choices {
    fn decision<L: Layout>(&mut self, t: &GameTable, s: &State<L>, d: &Decision<L>) {
        if !matches!(d.prompt.purpose, Purpose::OneOf | Purpose::Sacrifice) {
            return;
        }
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
        assert_eq!(chooser.deciding_side(), Some(Side::YOU));
        assert_ne!(chooser.turn.active, Side::YOU);
        assert!(matches!(chooser.stack_with_resolving().next_back(),
            Some(StackItem::Ability { name, .. }) if name == SOURCE));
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
            assert!(
                matches!(waiting.stack.last(), Some(StackItem::Ability { name, .. }) if name == SOURCE)
            );
            let side = if s.next_player(seat) == d.decider {
                Side::OPPONENT
            } else {
                self.second_opponent = true;
                Side::new(2)
            };
            assert_eq!(waiting.deciding_side(), Some(side));
        }
        if d.prompt.purpose == Purpose::Sacrifice {
            self.separate_sacrifice = true;
            assert_eq!(d.len(), 2);
            return;
        }
        self.offered += 1;
        let present = resolving
            .and_then(vellum_engine::state::StackEntry::source)
            .is_some_and(|r| s.is_current(r));
        self.source_gone |= !present;
        let mut held = Held::opening(&chooser, s, t, Some(d)).unwrap();
        let prompt = held.view();
        assert_eq!(english(&prompt.title), "Choose One");
        assert_eq!(prompt.marks.len(), usize::from(present));
        assert_eq!(prompt.buttons.len(), 2);
        assert!(prompt.buttons.iter().all(|b| b.enabled && !b.primary));
        let labels = prompt
            .buttons
            .iter()
            .map(|b| english(&b.label))
            .collect::<Vec<_>>();
        assert_eq!(
            labels,
            [
                "They sacrifice a nontoken creature of their choice.",
                "They lose 2 life and you draw two cards.",
            ]
        );
        for index in 0..2 {
            let click = Click::Button {
                button: ButtonId::Option { index },
            };
            let Clicked::Answers(mut run) = held.click(s, t, Some(d), click) else {
                panic!("a single press must choose that instruction");
            };
            assert_eq!(run.answer(s, d), Some(Choice(index)));
        }
    }
}

#[test]
fn only_the_damaged_player_can_choose_either_instruction() {
    let mut choices = Choices::default();
    let (_, scenarios) = library::by_card()
        .find(|&(name, _)| name == SOURCE)
        .unwrap();
    for scenario in scenarios {
        visit_with_layout(&CARDS, scenario, &mut choices).unwrap_or_else(|e| panic!("{e}"));
    }
    assert_eq!(choices.offered, scenarios.len());
    assert!(choices.separate_sacrifice);
    assert!(choices.source_gone);
    assert!(choices.second_opponent);
}
