//! What both players see while creatures receive sectors and a loyalty ability uses them.

use vellum_cards::names::{
    ACT_OF_TREASON, GRIZZLY_BEARS, HILL_GIANT, MOUNTAIN, PLAINS, SERRA_ANGEL, SPACE_BELEREN,
};
use vellum_engine::card::Purpose;
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, Observation, Scratch, TurnStep};
use vellum_scenario::prelude::{ME, P0, P1, Permanent, Resolve, Scenario, THEM};
use vellum_session::preview::add_previews;
use vellum_session::prompt::ButtonId;
use vellum_session::protocol::{
    Candidate, DesignationView, Moment, ObjectView, SectorView, Side, StackItem, ZoneName,
    player_view,
};
use vellum_session::script::Mark;
use vellum_session::{DecisionId, Status, StopsSetting};

use crate::common::{english, views};
use crate::play::{Play, SESSION, card};

fn sector(object: &ObjectView) -> Option<SectorView> {
    object.designations.iter().find_map(|d| match d {
        DesignationView::Sector { sector } => Some(*sector),
        _ => None,
    })
}

fn check_choices(play: &Play, instruction: &str) {
    let decision = play.decision();
    let prompt = &decision.prompt;
    assert_eq!(prompt.purpose, Purpose::Sector);
    assert_eq!(english(&prompt.title), "Choose One");
    assert_eq!(english(&prompt.subtitle), instruction);
    assert!(!decision.cancellable);
    assert_eq!(prompt.buttons.len(), 3);
    for (index, label) in [(0, "Alpha"), (1, "Beta"), (2, "Gamma")] {
        let button = &prompt.buttons[usize::from(index)];
        assert_eq!(button.id, ButtonId::Option { index });
        assert_eq!(english(&button.label), label);
        assert!(button.enabled && !button.primary);
    }
}

#[test]
fn each_creature_in_turn_then_an_empty_sector_as_the_ability_resolves() {
    const BOARD: Scenario = Scenario::new("Two creatures and five loyalty")
        .at(1, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[Permanent::new(SPACE_BELEREN).counters(CounterKind::Loyalty, 5)],
        )
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6]);
    let mut play = Play::scenario(&BOARD);
    let mine = |name| play.named(name, ZoneName::Battlefield, Side::YOU)[0];
    let walker = mine(SPACE_BELEREN);
    let bears = mine(GRIZZLY_BEARS);
    let giant = mine(HILL_GIANT);
    for (index, name, slot) in [(0, GRIZZLY_BEARS, bears), (1, HILL_GIANT, giant)] {
        check_choices(&play, &format!("Choose a sector for {name}."));
        let decision = play.decision();
        assert_eq!(decision.source, Some(walker));
        let marks = &decision.prompt.marks;
        assert_eq!(marks.len(), 1);
        assert_eq!((marks[0].on, marks[0].mark), (card(slot), Mark::Selected));
        assert_eq!(play.press(ButtonId::Option { index }), None);
    }
    play.choose(|c| matches!(c, Candidate::Activate { ability: 2, .. }));
    check_choices(&play, "Choose a sector.");
    assert!(play.decision().prompt.marks.is_empty());
    assert!(
        matches!(&play.decision().resolving, Some(StackItem::Ability { name, .. }) if name == SPACE_BELEREN)
    );
    assert_eq!(play.object(walker).zone, ZoneName::Graveyard);
    assert_eq!(sector(play.object(bears)), Some(SectorView::Alpha));
    assert_eq!(sector(play.object(giant)), Some(SectorView::Beta));
    assert_eq!(play.press(ButtonId::Option { index: 2 }), None);
    for slot in [bears, giant] {
        assert_eq!(play.object(slot).zone, ZoneName::Battlefield);
        assert_eq!(sector(play.object(slot)), None);
    }
}

#[test]
fn both_seats_keep_the_stolen_creatures_sector_until_the_last_ability_finishes() {
    const BOARD: Scenario = Scenario::new("A stolen creature keeps its sector")
        .permanents(
            P0,
            &[Permanent::new(SPACE_BELEREN).counters(CounterKind::Loyalty, 5)],
        )
        .battlefield(P0, &[MOUNTAIN; 3])
        .hand(P0, &[ACT_OF_TREASON])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .actions(&[
            THEM.chooses_number(1),
            ME.casts(ACT_OF_TREASON),
            Resolve,
            ME.activates(SPACE_BELEREN, 2),
            Resolve,
            ME.chooses_number(1),
        ]);
    let history = views(&BOARD, |_, _, _| {});
    for seat in [0, 1] {
        let mut seen = Vec::new();
        for pair in &history {
            let view = &pair[seat];
            let bears = view
                .objects
                .iter()
                .find(|o| o.name.as_deref() == Some(GRIZZLY_BEARS))
                .unwrap();
            let stolen = bears.controller != bears.owner;
            let pending = view
                .objects
                .iter()
                .any(|o| o.name.as_deref() == Some(SPACE_BELEREN) && o.zone == ZoneName::Graveyard);
            seen.push((stolen, pending, bears.zone, sector(bears)));
        }
        assert!(seen.contains(&(false, false, ZoneName::Battlefield, Some(SectorView::Beta))));
        assert!(seen.contains(&(true, false, ZoneName::Battlefield, Some(SectorView::Beta))));
        assert!(seen.contains(&(true, true, ZoneName::Battlefield, Some(SectorView::Beta))));
        let (_, _, zone, designation) = *seen.last().unwrap();
        assert_eq!((zone, designation), (ZoneName::Graveyard, None));
    }
}

#[test]
fn only_the_defender_can_choose_a_blocker_in_the_attackers_sector() {
    let board = vellum_cards::library::by_card()
        .filter(|(name, _)| *name == SPACE_BELEREN)
        .flat_map(|(_, scenarios)| scenarios)
        .find(|s| s.name == "A creature can be blocked this turn only by a creature in its sector")
        .expect("the rules library includes the same-sector blocking scenario");
    let mut checked = false;
    vellum_scenario::visit(&vellum_cards::CARDS, board, |table, state, d| {
        if d.kind != DecisionKind::Blocker || checked {
            return;
        }
        let id = DecisionId {
            session: SESSION,
            seq: 1,
        };
        for seat in [P0, P1] {
            let moment = if seat == d.decider {
                Moment::Deciding(id, d, None)
            } else {
                Moment::Thinking {
                    resolving: None,
                    decision: Some(d),
                }
            };
            let mut view = player_view(
                table,
                Observation::new(state, seat),
                moment,
                StopsSetting::SMART,
                &[],
            );
            add_previews(&mut view, state, table, &mut Scratch::new(), d);
            let object = |name| {
                view.objects
                    .iter()
                    .find(|o| o.name.as_deref() == Some(name))
                    .unwrap()
            };
            let bears = object(GRIZZLY_BEARS);
            let angel = object(SERRA_ANGEL);
            assert_eq!(sector(bears), Some(SectorView::Beta));
            assert_eq!(sector(angel), sector(bears));
            assert_eq!(sector(object(HILL_GIANT)), Some(SectorView::Alpha));
            if seat == P0 {
                assert!(matches!(view.status, Status::Thinking));
                continue;
            }
            let Status::Deciding { decision } = &view.status else {
                panic!("missing blockers")
            };
            let blocks: Vec<_> = decision
                .candidates
                .iter()
                .filter_map(|c| match c.option {
                    Candidate::Block { slot } => Some((slot, c.blocks.as_slice())),
                    _ => None,
                })
                .collect();
            assert_eq!(blocks, [(angel.slot, &[bears.slot][..])]);
        }
        checked = true;
    })
    .unwrap();
    assert!(checked);
}
