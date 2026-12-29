//! The choice between the faces of a modal double-faced card that can be played as a land: a spell
//! and a land, or two lands (CR 712.9), as a Pathway's are; and that a save says which land face
//! was played.

use vellum_cards::CARDS;
use vellum_cards::names::{
    BALA_GED_RECOVERY, BRIGHTCLIMB_PATHWAY, FOREST, GRIMCLIMB_PATHWAY, GRIZZLY_BEARS, PLAINS,
};
use vellum_cards::tokens::JUNK_TOKEN;
use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_session::prompt::{ButtonId, ShapeBody};
use vellum_session::protocol::{Candidate, Side, Step, ZoneName};
use vellum_session::{Game, PlayerView};

use crate::common;
use crate::cost_replay::{answer, decision, setup};
use crate::play::{Play, SESSION};

const RECOVERY: Scenario = Scenario::new("land face")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[BALA_GED_RECOVERY])
    .battlefield(P0, &[FOREST; 3])
    .graveyard(P0, &[GRIZZLY_BEARS])
    .library(P0, &[FOREST; 6])
    .library(P1, &[FOREST; 6]);

/// Each way shows a face with its own name, so no label repeats it, as none stands under the two
/// halves of an Adventure card. Cancel returns to the priority with the land play unspent, and
/// the land way puts the back face onto the battlefield.
#[test]
fn the_faces_of_a_modal_double_faced_card_stand_without_labels() {
    let mut play = Play::scenario(&RECOVERY);
    let card = play.named(BALA_GED_RECOVERY, ZoneName::Hand, Side::YOU)[0];
    let priority = play.prompt();
    assert!(
        play.on(card).is_some(),
        "the choice between the faces opens"
    );
    let ShapeBody::Mode { displays, .. } = &play.decision().prompt.body else {
        panic!("expected the ways");
    };
    assert_eq!(displays.len(), 2);
    for way in displays {
        assert!(way.captions.is_empty() && !way.label_below, "{way:?}");
    }
    assert_eq!(play.press(ButtonId::Decline), Some(priority));
    play.on(card);
    let land = (play.decision().candidates.iter())
        .position(|c| matches!(c.option, Candidate::PlayLand { .. }))
        .and_then(|index| u16::try_from(index).ok())
        .expect("the land play is still offered");
    play.press(ButtonId::Option { index: land });
    let sanctuary = play.named("Bala Ged Sanctuary", ZoneName::Battlefield, Side::YOU);
    assert_eq!(sanctuary.len(), 1);
}

const PATHWAY: Scenario = Scenario::new("a Pathway to play")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[BRIGHTCLIMB_PATHWAY])
    .library(P0, &[PLAINS; 6])
    .library(P1, &[PLAINS; 6]);

/// The names of the lands that the player has on the battlefield.
fn lands(view: &PlayerView) -> Vec<&str> {
    (view.objects.iter())
        .filter(|o| o.zone == ZoneName::Battlefield)
        .filter_map(|o| o.name.as_deref())
        .collect()
}

#[test]
fn a_click_on_a_card_with_two_land_faces_asks_which_to_play() {
    for (nth, face) in [BRIGHTCLIMB_PATHWAY, GRIMCLIMB_PATHWAY].iter().enumerate() {
        let mut play = Play::scenario(&PATHWAY);
        let slot = play.named(BRIGHTCLIMB_PATHWAY, ZoneName::Hand, Side::YOU)[0];
        let opened = play
            .on(slot)
            .expect("the choice opens, and nothing is played");
        assert!(opened.starts_with("mode act"), "{opened}");
        let ways: Vec<_> = (play.decision().prompt.buttons.iter())
            .filter(|button| matches!(button.id, ButtonId::Option { .. }))
            .map(|button| (button.id, common::english(&button.label), button.enabled))
            .collect();
        let labels: Vec<_> = ways
            .iter()
            .map(|(_, label, on)| (label.as_str(), *on))
            .collect();
        assert_eq!(
            labels,
            [
                ("Play Brightclimb Pathway", true),
                ("Play Grimclimb Pathway", true)
            ]
        );
        // Both faces are shown whole, so neither needs its label written beside it.
        let ShapeBody::Mode { displays, .. } = &play.decision().prompt.body else {
            panic!("a choice of ways")
        };
        assert!(
            (ways.iter()).all(|(id, ..)| (displays.iter())
                .any(|d| d.button == *id && d.captions.is_empty() && !d.label_below)),
            "{displays:?}"
        );
        play.press(ways[nth].0);
        assert_eq!(play.named(face, ZoneName::Battlefield, Side::YOU).len(), 1);
    }
}

#[test]
fn a_save_says_which_land_face_was_played() {
    for name in [BRIGHTCLIMB_PATHWAY, GRIMCLIMB_PATHWAY] {
        // A saved position starts in an upkeep.
        const SAVED: Scenario = PATHWAY.at(3, P0, TurnStep::Upkeep);
        let (mut game, mut view) = setup(&SAVED);
        while view.turn.step != Step::PrecombatMain {
            view = answer(&mut game, &view, 0);
        }
        let play = (decision(&view).candidates.iter())
            .position(|c| common::english(&c.label) == format!("Play {name}"))
            .expect("the face is offered");
        let view = answer(&mut game, &view, play);
        assert_eq!(lands(&view), [name]);
        let saved = serde_json::to_string(game.replay()).unwrap();
        let loaded = serde_json::from_str(&saved).unwrap();
        let (_, again) = Game::replay_exactly(&CARDS, &loaded, SESSION).unwrap();
        assert_eq!(lands(&again), [name]);
    }
}

const EXILED_PATHWAY: Scenario = Scenario::new("Junk exiles a Pathway")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[vellum_cards::names::BREAK_DOWN])
    .permanents(P0, &[Permanent::token(JUNK_TOKEN)])
    .library(P0, &[BRIGHTCLIMB_PATHWAY, FOREST])
    .library(P1, &[FOREST; 3]);

#[test]
fn both_land_faces_can_be_played_from_exile_after_cancelling_the_choice() {
    for (nth, face) in [BRIGHTCLIMB_PATHWAY, GRIMCLIMB_PATHWAY].iter().enumerate() {
        let mut play = Play::scenario(&EXILED_PATHWAY);
        let junk = play.named(JUNK_TOKEN, ZoneName::Battlefield, Side::YOU)[0];
        play.on(junk);
        let land = play.named(BRIGHTCLIMB_PATHWAY, ZoneName::Exile, Side::YOU)[0];
        assert!(play.object(land).castable_from_exile);
        let priority = play.prompt();
        play.on(land).expect("both faces are available");
        assert_eq!(play.press(ButtonId::Decline), Some(priority));
        play.on(land);
        let button = play
            .decision()
            .prompt
            .buttons
            .iter()
            .filter(|b| matches!(b.id, ButtonId::Option { .. }) && b.enabled)
            .nth(nth)
            .unwrap()
            .id;
        play.press(button);
        assert_eq!(play.named(face, ZoneName::Battlefield, Side::YOU).len(), 1);
    }
}

#[test]
fn a_second_land_stays_in_the_active_players_row_until_the_permission_expires() {
    use vellum_scenario::prelude::{ME, Resolve, advance_to};
    use vellum_session::protocol::CastDuration;

    const BOARD: Scenario = Scenario::new("Steal Junk and use it after playing a land")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[vellum_cards::names::STEAL_ARTIFACT, PLAINS])
        .battlefield(P0, &[vellum_cards::names::ISLAND; 4])
        .hand(P1, &[vellum_cards::names::BREAK_DOWN])
        .permanents(P1, &[Permanent::token(JUNK_TOKEN)])
        .library(P0, &[BRIGHTCLIMB_PATHWAY, FOREST])
        .library(P1, &[FOREST; 3])
        .actions(&[
            ME.casts(vellum_cards::names::STEAL_ARTIFACT),
            Resolve,
            ME.plays(PLAINS),
            ME.activates(JUNK_TOKEN, 0),
            Resolve,
            advance_to(4, TurnStep::PrecombatMain),
        ]);
    let frames = common::views(&BOARD, |_, _, _| {});
    for seat in [0, 1] {
        let mut marks = Vec::new();
        for frame in &frames {
            let Some(card) = frame[seat].objects.iter().find(|o| {
                o.name.as_deref() == Some(BRIGHTCLIMB_PATHWAY) && o.zone == ZoneName::Exile
            }) else {
                continue;
            };
            assert_eq!(card.exile_cast_kind, None);
            marks.push((
                card.castable_from_exile,
                card.opponent_exile_player,
                card.exile_permission,
            ));
        }
        marks.dedup();
        assert_eq!(
            marks,
            [
                (
                    seat == 0,
                    (seat == 1).then_some(Side::OPPONENT),
                    Some(CastDuration::EndOfTurn)
                ),
                (false, None, None),
            ]
        );
    }
}

/// The type is public even when the deck has no card with that printed subtype. A recording
/// can check the controls but cannot tell whether the announcement reached the other seat.
#[test]
fn both_seats_see_the_nonbasic_type_and_the_land_become_a_copy() {
    use vellum_cards::names::{ISLAND, MARCH_FROM_VELIS_VEL, PLANAR_NEXUS};
    use vellum_scenario::prelude::{ME, Resolve};
    use vellum_session::script::{Act, Notice};

    const BOARD: Scenario = Scenario::new("choose an unprinted land type")
        .permanents(
            P0,
            &[
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(PLANAR_NEXUS).tapped(),
                Permanent::new(GRIZZLY_BEARS),
            ],
        )
        .hand(P0, &[MARCH_FROM_VELIS_VEL])
        .actions(&[
            ME.casts(MARCH_FROM_VELIS_VEL),
            Resolve,
            ME.chooses_named("Power-Plant"),
            ME.controls(GRIZZLY_BEARS, 2),
        ]);
    let frames = common::views(&BOARD, |_, _, _| {});
    for (seat, chooser) in [(0, Side::YOU), (1, Side::OPPONENT)] {
        let land = frames
            .iter()
            .flat_map(|pair| &pair[seat].objects)
            .find(|o| o.name.as_deref() == Some(PLANAR_NEXUS))
            .unwrap();
        assert_eq!(
            land.type_line.as_deref(),
            Some("Land — All nonbasic land types")
        );
        let choices: Vec<_> = frames
            .iter()
            .filter_map(|pair| pair[seat].script.as_ref())
            .flat_map(|script| script.beats.iter().flatten())
            .filter_map(|step| match &step.act {
                Act::Announce {
                    notice: Notice::Chosen { player, value },
                } => Some((*player, value.as_str())),
                _ => None,
            })
            .collect();
        assert_eq!(choices, [(chooser, "Power-Plant")]);
        let copy = frames.last().unwrap()[seat]
            .objects
            .iter()
            .find(|o| o.slot == land.slot)
            .unwrap();
        assert_eq!(copy.name.as_deref(), Some(GRIZZLY_BEARS));
        assert!(copy.tapped);
        assert_eq!(copy.owner, land.owner);
    }
}

/// Each seat's inspection of a land with an everything counter says that it is every land type
/// instead of listing the ones the game's cards name, and its printed line returns with Omo gone.
#[test]
fn both_seats_see_a_land_that_is_every_land_type() {
    use vellum_cards::names::{MURDER, OMO_QUEEN_OF_VESUVA, SIMIC_GUILDGATE, SWAMP};
    use vellum_engine::state::CounterKind;
    use vellum_scenario::prelude::{ME, Resolve};

    const BOARD: Scenario = Scenario::new("inspect a land that is every land type")
        .permanents(
            P0,
            &[
                Permanent::new(OMO_QUEEN_OF_VESUVA),
                Permanent::new(SIMIC_GUILDGATE).counters(CounterKind::Everything, 1),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
            ],
        )
        .hand(P0, &[MURDER])
        .actions(&[ME.casts(MURDER), Resolve]);
    let frames = common::views(&BOARD, |_, _, _| {});
    for seat in [0, 1] {
        let lines = [frames.first().unwrap(), frames.last().unwrap()].map(|pair| {
            let gate = (pair[seat].objects.iter())
                .find(|o| o.name.as_deref() == Some(SIMIC_GUILDGATE))
                .unwrap();
            gate.type_line.clone()
        });
        assert_eq!(lines, [Some("Land — All land types".to_owned()), None]);
    }
}
