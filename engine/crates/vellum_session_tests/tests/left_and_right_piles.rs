//! What both players see while defending creatures are divided into a "left" and a "right" pile and
//! each attacker is given a label.

use vellum_cards::names::{GIANT_SPIDER, GRIZZLY_BEARS, HILL_GIANT, RAGING_RIVER, SERRA_ANGEL};
use vellum_engine::card::Purpose;
use vellum_engine::{Choice, Decision, DecisionKind, Layout, Observation, Opt, TurnStep};
use vellum_scenario::{P0, P1, Scenario};
use vellum_search::{Agent, AgentDecision};
use vellum_session::prompt::{ButtonId, ShapeBody};
use vellum_session::protocol::{
    Candidate, DesignationView, Kind, ObjectView, PileSideView, PlayerView, Side, ZoneName,
};
use vellum_session::script::Mark;

use crate::common::{english, views};
use crate::play::{Play, card};

const IN_LEFT: DesignationView = DesignationView::InPile {
    side: PileSideView::Left,
};
const IN_RIGHT: DesignationView = DesignationView::InPile {
    side: PileSideView::Right,
};

/// The designations about piles that `object` wears.
fn labels(object: &ObjectView) -> Vec<DesignationView> {
    (object.designations.iter())
        .filter(|d| {
            matches!(
                d,
                DesignationView::InPile { .. } | DesignationView::BlockedFromPile { .. }
            )
        })
        .copied()
        .collect()
}

/// An opponent that attacks with all they can and chooses "left" for each attacker.
struct AttacksLeft;

impl<L: Layout> Agent<L> for AttacksLeft {
    fn choose(&mut self, _: Observation<'_, L>, d: &Decision<L>, _: AgentDecision) -> Choice {
        let at = (d.kind == DecisionKind::Attacker)
            .then(|| (d.candidates.options()).position(|o| o != Opt::Done))
            .flatten();
        Choice::at(at.unwrap_or(0))
    }
}

/// Every creature without flying starts in the right pile, and a click puts one into the left pile
/// or back. Once the attacker is labelled, only the left pile and the creature with flying block.
#[test]
fn the_defender_divides_their_creatures_by_clicks() {
    let theirs = Scenario::new("their river")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[RAGING_RIVER, GRIZZLY_BEARS])
        .battlefield(P0, &[HILL_GIANT, GIANT_SPIDER, SERRA_ANGEL]);
    let mut play = Play::against(&theirs, Some(Box::new(AttacksLeft)));
    while play.decision().kind == Kind::Priority {
        play.choose(|c| *c == Candidate::Pass);
    }
    let mine = |name| play.named(name, ZoneName::Battlefield, Side::YOU)[0];
    let [giant, spider, angel] = [HILL_GIANT, GIANT_SPIDER, SERRA_ANGEL].map(mine);
    let piles = |play: &Play| {
        assert!(play.decision().prompt.is(Purpose::SeparateRevealed));
        let ShapeBody::Split { piles } = &play.decision().prompt.body else {
            panic!("two piles:\n{}", play.prompt());
        };
        let label = |i: usize| english(&piles[i].label);
        assert_eq!([label(0), label(1)], ["Left", "Right"]);
        let mut cards = [piles[0].cards.clone(), piles[1].cards.clone()];
        for pile in &mut cards {
            pile.sort_unstable();
        }
        cards
    };
    let mut both = vec![giant, spider];
    both.sort_unstable();
    assert_eq!(piles(&play), [vec![], both.clone()]);
    play.on(giant);
    assert_eq!(piles(&play), [vec![giant], vec![spider]]);
    play.on(giant);
    assert_eq!(piles(&play), [vec![], both]);
    play.on(giant);
    assert_eq!(play.press(ButtonId::Confirm), None);
    while play.decision().kind == Kind::Priority {
        play.choose(|c| *c == Candidate::Pass);
    }
    assert_eq!(play.decision().kind, Kind::Blocker, "{}", play.prompt());
    let mut blockers: Vec<_> = (play.decision().candidates.iter())
        .filter_map(|c| match c.option {
            Candidate::Block { slot } => Some(slot),
            _ => None,
        })
        .collect();
    blockers.sort_unstable();
    let mut expected = vec![giant, angel];
    expected.sort_unstable();
    assert_eq!(blockers, expected);
    assert_eq!(labels(play.object(giant)), [IN_LEFT]);
    assert_eq!(labels(play.object(spider)), [IN_RIGHT]);
    assert_eq!(labels(play.object(angel)), []);
}

/// An opponent that puts no creature into the left pile and blocks with none.
struct AllRight;

impl<L: Layout> Agent<L> for AllRight {
    fn choose(&mut self, _: Observation<'_, L>, d: &Decision<L>, _: AgentDecision) -> Choice {
        let done = (d.candidates.options()).position(|o| o == Opt::Done);
        Choice::at(done.unwrap_or(0))
    }
}

/// The attacking player is asked about one attacker after another, each marked, with a button for
/// each label.
#[test]
fn each_attacker_is_asked_about_in_turn() {
    let mine = Scenario::new("my river")
        .battlefield(P0, &[RAGING_RIVER, GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[GIANT_SPIDER]);
    let mut play = Play::against(&mine, Some(Box::new(AllRight)));
    while play.decision().kind == Kind::Priority {
        play.choose(|c| *c == Candidate::Pass);
    }
    let attackers = [GRIZZLY_BEARS, HILL_GIANT]
        .map(|name| play.named(name, ZoneName::Battlefield, Side::YOU)[0]);
    for attacker in attackers {
        play.choose(|c| matches!(c, Candidate::Attack { slot, .. } if *slot == attacker));
    }
    while !play.decision().prompt.is(Purpose::ChooseRevealedPile) {
        play.choose(|c| matches!(c, Candidate::Pass | Candidate::Done));
    }
    for (name, attacker) in [GRIZZLY_BEARS, HILL_GIANT].into_iter().zip(attackers) {
        let decision = play.decision();
        assert!(!decision.cancellable);
        let prompt = &decision.prompt;
        assert!(prompt.is(Purpose::ChooseRevealedPile), "{}", play.prompt());
        let buttons: Vec<String> = prompt.buttons.iter().map(|b| english(&b.label)).collect();
        assert_eq!(buttons, ["Left", "Right"]);
        let marked: Vec<_> = prompt.marks.iter().map(|m| (m.on, m.mark)).collect();
        assert_eq!(marked, [(card(attacker), Mark::Selected)]);
        assert_eq!(
            english(&prompt.subtitle),
            format!("Choose left or right for {name}.")
        );
        let index = u16::from(name == HILL_GIANT);
        assert_eq!(play.press(ButtonId::Option { index }), None);
    }
}

/// Both players see each label from the choice until combat ends.
#[test]
fn both_players_see_the_labels_until_combat_ends() {
    let board = vellum_cards::library::by_card()
        .filter(|(name, _)| *name == RAGING_RIVER)
        .flat_map(|(_, scenarios)| scenarios)
        .find(|s| s.name == "Raging River's controller chooses a pile for each attacker")
        .expect("the rules library has the scenario of two attackers");
    let of = |view: &PlayerView, name: &str| -> Vec<DesignationView> {
        let object = (view.objects.iter()).find(|o| o.name.as_deref() == Some(name));
        labels(object.unwrap())
    };
    let history = views(board, |_, _, _| {});
    let blocked_from = |side| [DesignationView::BlockedFromPile { side }];
    for seat in [0, 1] {
        assert!(history.iter().any(|pair| {
            let view = &pair[seat];
            of(view, GRIZZLY_BEARS) == blocked_from(PileSideView::Left)
                && of(view, HILL_GIANT) == blocked_from(PileSideView::Right)
                && of(view, GIANT_SPIDER) == [IN_RIGHT]
        }));
        let last = &history.last().unwrap()[seat];
        for name in [GRIZZLY_BEARS, HILL_GIANT, GIANT_SPIDER] {
            assert_eq!(of(last, name), []);
        }
    }
}
