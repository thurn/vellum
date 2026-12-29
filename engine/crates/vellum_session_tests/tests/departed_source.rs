//! The choice of a source of damage where one source has left its zone, as the card that Shieldmage
//! Advocate returned to its owner's hand has: the permanents are clicked on the table, and the card
//! that is gone has the prompt's one button.

use crate::common::{english, views};
use crate::play;

use play::Play;
use vellum_cards::names::{ISLAND, ORNITHOPTER, OUST, SHIELDMAGE_ADVOCATE};
use vellum_engine::TurnStep;
use vellum_engine::card::Purpose;
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::prompt::{ButtonId, ShapeBody};
use vellum_session::protocol::{Candidate, Side, TargetRef, ZoneName};
use vellum_session::script::{Mark, Subject};

/// Plays to the Advocate's choice of a source, after it returned the opponent's Oust.
fn at_the_choice() -> Play {
    let mut play = Play::scenario(
        &Scenario::new("a source that left")
            .at(3, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[SHIELDMAGE_ADVOCATE])
            .battlefield(P1, &[ORNITHOPTER, ISLAND, ISLAND])
            .graveyard(P1, &[OUST])
            .library(P0, &[ISLAND; 6])
            .library(P1, &[ISLAND; 6]),
    );
    play.choose(|c| matches!(c, Candidate::Activate { .. }));
    while !play.decision().prompt.is(Purpose::DamageSource) {
        if play.decision().prompt.is(Purpose::Target) {
            play.choose(|c| matches!(c, Candidate::Object { .. } | Candidate::Player { .. }));
        } else {
            play.choose(|c| *c == Candidate::Pass);
        }
    }
    play
}

#[test]
fn a_permanent_is_clicked_where_it_lies() {
    let mut play = at_the_choice();
    let prompt = play.decision().prompt.clone();
    assert!(matches!(&prompt.body, ShapeBody::Pick { tray, .. } if tray.is_empty()));
    let [button] = &prompt.buttons[..] else {
        panic!("one button, for the card that left: {:?}", prompt.buttons);
    };
    assert!(matches!(button.id, ButtonId::Option { .. }));
    let ornithopter = play.named(ORNITHOPTER, ZoneName::Battlefield, Side::OPPONENT)[0];
    let marked = |on| (prompt.marks.iter()).any(|m| m.on == on && m.mark == Mark::Eligible);
    assert!(marked(Subject::Object { slot: ornithopter }));
    // Both of two identical lands can be clicked, though the engine offers one.
    for island in play.named(ISLAND, ZoneName::Battlefield, Side::OPPONENT) {
        assert!(marked(Subject::Object { slot: island }));
    }
    play.on(ornithopter);
    assert!(!play.decision().prompt.is(Purpose::DamageSource));
}

#[test]
fn the_card_that_left_is_chosen_by_its_button() {
    let mut play = at_the_choice();
    let button = play.decision().prompt.buttons[0].id;
    play.press(button);
    for effect in &play.view.damage_effects {
        assert_eq!(effect.source, None);
        assert!(!english(&effect.line).contains(OUST));
    }
    assert!(!play.decision().prompt.is(Purpose::DamageSource));
}

#[test]
fn a_red_source_is_picked_under_the_asking_cards_name() {
    use vellum_cards::names::{BLOOD_MOON, CIRCLE_OF_PROTECTION_RED, HILL_GIANT, PLAINS};
    let mut play = Play::scenario(
        &Scenario::new("two red sources")
            .battlefield(P0, &[CIRCLE_OF_PROTECTION_RED, PLAINS])
            .battlefield(P1, &[BLOOD_MOON, HILL_GIANT])
            .library(P0, &[ISLAND; 6])
            .library(P1, &[ISLAND; 6]),
    );
    play.choose(|c| matches!(c, Candidate::Activate { .. }));
    while play.decision().prompt.is(Purpose::Priority) {
        play.choose(|c| *c == Candidate::Pass);
    }
    let prompt = &play.decision().prompt;
    assert_eq!(english(&prompt.title), CIRCLE_OF_PROTECTION_RED);
    assert_eq!(english(&prompt.subtitle), "Choose a red source.");
    let giant = play.named(HILL_GIANT, ZoneName::Battlefield, Side::OPPONENT)[0];
    assert!(play.on(giant).is_none());
}

#[test]
fn both_seats_see_the_chosen_attacker_until_damage_uses_the_shield() {
    use vellum_cards::names::{HILL_GIANT, PENTAGRAM_OF_THE_AGES};
    let frames = views(&ATTACKER_AND_SPELL, |_, _, _| {});
    let waiting = frames
        .iter()
        .find(|pair| !pair[0].damage_effects.is_empty())
        .unwrap();
    for (seat, view) in waiting.iter().enumerate() {
        let [effect] = &view.damage_effects[..] else {
            panic!("one shield")
        };
        let giant = view
            .objects
            .iter()
            .find(|o| o.name.as_deref() == Some(HILL_GIANT))
            .unwrap();
        assert_eq!(effect.source, Some(giant.slot));
        let player = [Side::YOU, Side::OPPONENT][seat];
        assert_eq!(effect.protected, Some(TargetRef::Player { player }));
        let line = english(&effect.line);
        assert!(
            line.contains(PENTAGRAM_OF_THE_AGES) && line.contains(HILL_GIANT),
            "{line}"
        );
        assert!(
            line.contains(["to you is prevented", "to your opponent is prevented"][seat]),
            "{line}"
        );
        assert!(frames.last().unwrap()[seat].damage_effects.is_empty());
    }
}

const ATTACKER_AND_SPELL: Scenario = {
    use vellum_cards::names::{
        HILL_GIANT, LIGHTNING_BOLT, MOUNTAIN, PENTAGRAM_OF_THE_AGES, PLAINS,
    };
    use vellum_scenario::prelude::{ME, Resolve, THEM, advance_to};

    Scenario::new("choose the attacker before the spell resolves")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[PENTAGRAM_OF_THE_AGES, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[HILL_GIANT, MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(HILL_GIANT),
            THEM.casts(LIGHTNING_BOLT),
            THEM.targets_player(ME),
            ME.activates(PENTAGRAM_OF_THE_AGES, 0),
            Resolve,
            ME.picks(HILL_GIANT),
            Resolve,
            ME.life(17),
            advance_to(2, TurnStep::EndOfCombat),
            ME.life(17),
        ])
};

#[test]
fn the_opposing_spell_and_attacker_come_before_the_other_sources() {
    use vellum_cards::names::{HILL_GIANT, LIGHTNING_BOLT, PENTAGRAM_OF_THE_AGES};
    use vellum_engine::{Scratch, observe};
    use vellum_session::prompt::Held;
    use vellum_session::protocol::{Moment, player_view};
    use vellum_session::{DecisionId, StopsSetting};

    let mut found = false;
    vellum_scenario::visit(&vellum_cards::CARDS, &ATTACKER_AND_SPELL, |t, s, d| {
        if d.prompt.purpose != Purpose::DamageSource {
            return;
        }
        found = true;
        let mut scratch = Scratch::new();
        let id = DecisionId {
            session: play::SESSION,
            seq: 1,
        };
        let view = player_view(
            t,
            observe(s, t, &mut scratch, d.decider),
            Moment::Deciding(id, d, s.stack().last()),
            StopsSetting::SMART,
            &[],
        );
        let held = Held::opening(&view, s, t, Some(d)).unwrap();
        let prompt = held.view();
        assert_eq!(english(&prompt.title), PENTAGRAM_OF_THE_AGES);
        assert_eq!(english(&prompt.subtitle), "Choose a source of damage.");
        let marked: Vec<_> = prompt
            .marks
            .iter()
            .filter_map(|mark| {
                let Subject::Object { slot } = mark.on else {
                    return None;
                };
                view.objects
                    .iter()
                    .find(|o| o.slot == slot)?
                    .name
                    .as_deref()
            })
            .collect();
        assert_eq!(&marked[..2], &[LIGHTNING_BOLT, HILL_GIANT]);
        assert!(marked.contains(&PENTAGRAM_OF_THE_AGES));
    })
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(found);
}
