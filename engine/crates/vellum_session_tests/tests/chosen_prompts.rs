//! Choices made as a permanent enters, and the value both players see afterward.

use crate::common::{english, views};
use crate::play::Play;
use crate::shortcuts::recorded_among;
use vellum_cards::names::{
    ALHAMMARRET_HIGH_ARBITER, BARTER_IN_BLOOD, BYGONE_COLOSSUS, CLOSE_ENCOUNTER, COLDSTEEL_HEART,
    CONVINCING_MIRAGE, EARTH_KINGDOM_SOLDIER, FERTILE_IMAGINATION, FOREST, FURY, GLIMMER_LENS,
    GRIZZLY_BEARS, HEI_BAI_SPIRIT_OF_BALANCE, ISLAND, JOO_DEE_ONE_OF_MANY, MOUNTAIN,
    MULTIVERSAL_PASSAGE, NYXATHID, ORNITHOPTER, PLAINS, SORCEROUS_SPYGLASS, STUFFY_DOLL, SWAMP,
    TAPESTRY_WARDEN, TRINKET_MAGE, WARMAKER_GUNSHIP, WETLAND_SAMBAR, ZERO_POINT_BALLAD,
};
use vellum_scenario::Permanent;
use vellum_scenario::prelude::{ME, P0, P1, P2, Resolve, Scenario, TurnStep};
use vellum_session::prompt::{ButtonId, Click, Purpose, ShapeBody};
use vellum_session::protocol::{
    Candidate, GameEvent, Kind, Side, StackItem, Status, Step, ZoneName,
};
use vellum_session::script::Subject;

fn cast(scenario: &Scenario) -> Play {
    let mut play = Play::scenario(scenario);
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    play
}

/// With only a spell on the stack, the player can still leave it there. The opponent has
/// no mana to cast it again from exile, so the two answers end in different zones.
#[test]
fn airbend_offers_a_lone_spell_and_submit_zero() {
    use crate::play::Casts;
    use vellum_cards::names::{AANG_SWIFT_SAVIOR, MANA_CRYPT};

    const SCENE: Scenario = Scenario::new("airbend a spell or let it resolve")
        .at(2, P1, TurnStep::PrecombatMain)
        .hand(P0, &[AANG_SWIFT_SAVIOR])
        .battlefield(P0, &[PLAINS, PLAINS, ISLAND])
        .hand(P1, &[MANA_CRYPT])
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6]);
    for zone in [ZoneName::Exile, ZoneName::Battlefield] {
        let mut play = Play::against(&SCENE, Some(Box::new(Casts)));
        let spell = play.named(MANA_CRYPT, ZoneName::Stack, Side::OPPONENT)[0];
        let source = play.named(AANG_SWIFT_SAVIOR, ZoneName::Hand, Side::YOU)[0];
        assert_eq!(play.on(source), None);
        assert_eq!(
            english(&play.decision().prompt.title),
            "Target up to one other creature or spell."
        );
        let prompt = play.prompt();
        assert!(prompt.contains("decline[Submit 0]"), "{prompt}");
        if zone == ZoneName::Exile {
            assert_eq!(play.on(spell), None);
        } else {
            assert_eq!(play.press(ButtonId::Decline), None);
        }
        assert_eq!(play.named(MANA_CRYPT, zone, Side::OPPONENT), [spell]);
    }
}

fn proliferate() -> Play {
    use vellum_cards::names::{
        ADELINE_RESPLENDENT_CATHAR, DELVER_OF_SECRETS, FLUX_CHANNELER, MISHRAS_BAUBLE,
        NARSET_PARTER_OF_VEILS,
    };
    use vellum_cards::tokens::HUMAN_TOKEN;
    use vellum_engine::state::CounterKind;
    use vellum_scenario::Counters;

    const SCENE: Scenario = Scenario::new("Proliferate on both sides of the battlefield")
        .hand(P0, &[MISHRAS_BAUBLE])
        .permanents(
            P0,
            &[
                Permanent::new(FLUX_CHANNELER),
                Permanent::new(GRIZZLY_BEARS).counters(CounterKind::PlusOne, 1),
                Permanent::new(NARSET_PARTER_OF_VEILS).counters(CounterKind::Loyalty, 3),
                Permanent::new(ISLAND).counters(CounterKind::Charge, 1),
            ],
        )
        .permanents(
            P1,
            &[
                Permanent::token(HUMAN_TOKEN).counters(CounterKind::PlusOne, 1),
                Permanent::new(DELVER_OF_SECRETS)
                    .transformed()
                    .counters(CounterKind::PlusOne, 1),
            ],
        )
        .player_counters(
            P1,
            &[
                Counters {
                    kind: CounterKind::Poison,
                    count: 2,
                },
                Counters {
                    kind: CounterKind::Energy,
                    count: 4,
                },
            ],
        )
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND, ISLAND, ADELINE_RESPLENDENT_CATHAR]);
    let mut play = cast(&SCENE);
    while play.decision().kind == Kind::Priority {
        play.choose(|c| *c == Candidate::Pass);
    }
    assert!(play.decision().prompt.is(Purpose::Proliferate));
    play
}

#[test]
fn proliferate_counts_players_and_permanents_in_one_selection() {
    use vellum_cards::names::NARSET_PARTER_OF_VEILS;
    use vellum_cards::tokens::HUMAN_TOKEN;

    let mut play = proliferate();
    let prompt = &play.decision().prompt;
    assert_eq!(prompt.marks.len(), 6);
    assert_eq!(english(&prompt.title), "Proliferate");
    assert_eq!(english(&prompt.subtitle), "Choose players and permanents");
    assert!(play.prompt().contains("confirm[Submit 0]"));
    let opponent = Click::On {
        on: Subject::Player {
            player: Side::OPPONENT,
        },
    };
    let one = play.click(opponent).unwrap();
    assert!(one.contains("confirm[Submit 1]"), "{one}");
    for (name, side, count) in [
        (GRIZZLY_BEARS, Side::YOU, 2),
        (NARSET_PARTER_OF_VEILS, Side::YOU, 3),
        (ISLAND, Side::YOU, 4),
        (HUMAN_TOKEN, Side::OPPONENT, 5),
        ("Insectile Aberration", Side::OPPONENT, 6),
    ] {
        let slot = play.named(name, ZoneName::Battlefield, side)[0];
        let picked = play.on(slot).unwrap();
        assert!(
            picked.contains(&format!("confirm[Submit {count}]")),
            "{picked}"
        );
    }
    assert!(play.press(ButtonId::Confirm).is_none());
}

/// The avatar counts as one pick even with both poison and energy. The player can
/// take back either pick, including the last one, before submitting.
#[test]
fn proliferate_only_changes_the_holders_still_selected_at_submit() {
    let opponent = Subject::Player {
        player: Side::OPPONENT,
    };
    for (player, land) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut play = proliferate();
        let island = play.named(ISLAND, ZoneName::Battlefield, Side::YOU)[0];
        let avatar = Click::On { on: opponent };
        play.on(island).unwrap();
        play.click(avatar).unwrap();
        if !land {
            play.on(island).unwrap();
        }
        if !player {
            play.click(avatar).unwrap();
        }
        let count = u8::from(player) + u8::from(land);
        let prompt = play.prompt();
        assert!(
            prompt.contains(&format!("confirm[Submit {count}]")),
            "{prompt}"
        );
        assert!(!prompt.contains("decline"));
        assert!(play.press(ButtonId::Confirm).is_none());

        let counters = &play.view.players.at(Side::OPPONENT).named_counters;
        for (name, before) in [("poison", 2), ("energy", 4)] {
            let counter = counters.iter().find(|c| c.name == name).unwrap();
            assert_eq!(counter.count, before + i64::from(player), "{name}");
        }
        assert_eq!(play.object(island).counters[0].count, 1 + i64::from(land));
    }
}

#[test]
fn both_seats_see_toxic_before_the_trigger_and_proliferate_after_it() {
    use vellum_cards::library::zones::PROLIFERATE;
    use vellum_cards::names::{BLOATED_CONTAMINATOR, SAVANNAH_LIONS};
    use vellum_session::script::{Act, Tally};

    let frames = views(&PROLIFERATE[0], |_, _, _| {});
    for (seat, defender) in [(0, Side::OPPONENT), (1, Side::YOU)] {
        let mut poison = Vec::new();
        let mut triggered = false;
        let mut lions = Vec::new();
        for (beat, step) in frames
            .iter()
            .filter_map(|pair| pair[seat].script.as_ref())
            .flat_map(|script| &script.beats)
            .enumerate()
            .flat_map(|(index, steps)| steps.iter().map(move |step| (index, step)))
        {
            match &step.act {
                Act::Emerge {
                    item: StackItem::Ability { name, targets, .. },
                    ..
                } if name == BLOATED_CONTAMINATOR => {
                    assert!(targets.is_empty());
                    triggered = true;
                }
                Act::Count {
                    tally: Tally::PlayerCounters { player, counters },
                } => {
                    assert_eq!(*player, defender);
                    let counter = counters.iter().find(|c| c.name == "poison").unwrap();
                    poison.push((triggered, counter.count, beat));
                }
                Act::Count {
                    tally: Tally::Counters { object, .. },
                } if object.name.as_deref() == Some(SAVANNAH_LIONS) => {
                    assert!(triggered);
                    lions.push((object.counters[0].count, beat));
                }
                _ => {}
            }
        }
        let [(false, 9, _), (true, 10, resolution)] = poison[..] else {
            panic!("Expected toxic, the trigger and then proliferate, got {poison:?}");
        };
        assert_eq!(lions, [(2, resolution)]);
    }
}

#[test]
fn an_avatar_pick_can_change_until_submit() {
    let mut play = cast(
        &Scenario::new("choose a player")
            .battlefield(P0, &[PLAINS; 5])
            .hand(P0, &[STUFFY_DOLL, ISLAND]),
    );
    let prompt = &play.decision().prompt;
    assert!(prompt.is(Purpose::ChoosePlayer));
    assert!(prompt.title.is_empty());
    assert_eq!(english(&prompt.subtitle), "Choose a player.");
    assert!(play.prompt().contains("confirm(Submit 0)"));
    let avatar = |player| Click::On {
        on: Subject::Player { player },
    };
    for side in [Side::YOU, Side::OPPONENT] {
        assert!(
            play.click(avatar(side))
                .unwrap()
                .contains("confirm[Submit 1]")
        );
    }
    assert!(play.press(ButtonId::Confirm).is_none());
    let doll = play.named(STUFFY_DOLL, ZoneName::Battlefield, Side::YOU)[0];
    assert_eq!(play.object(doll).chosen.as_deref(), Some("Opponent"));
}

#[test]
fn each_seat_sees_the_chosen_player_by_name() {
    const SCENARIO: Scenario = Scenario::new("one opponent is chosen automatically")
        .battlefield(P0, &[SWAMP; 3])
        .hand(P0, &[NYXATHID])
        .hand(P1, &[ISLAND])
        .actions(&[ME.casts(NYXATHID), Resolve, ME.controls(NYXATHID, 1)]);
    let frames = views(&SCENARIO, |_, _, _| {});
    for (view, expected) in frames.last().unwrap().iter().zip(["Opponent", "You"]) {
        let card = view
            .objects
            .iter()
            .find(|o| o.name.as_deref() == Some(NYXATHID))
            .unwrap();
        assert!(card.chosen_player);
        assert_eq!(card.chosen.as_deref(), Some(expected));
    }
}

#[test]
fn catalog_instructions_name_the_source_and_offer_the_types() {
    const MIRAGE: Scenario = Scenario::new("land type")
        .battlefield(P0, &[ISLAND; 2])
        .hand(P0, &[CONVINCING_MIRAGE]);
    const TYPE: Scenario = Scenario::new("card type")
        .battlefield(P0, &[FOREST; 4])
        .hand(P0, &[FERTILE_IMAGINATION])
        .hand(P1, &[PLAINS]);
    const COLOR: Scenario = Scenario::new("color")
        .battlefield(P0, &[PLAINS; 2])
        .hand(P0, &[COLDSTEEL_HEART]);
    for (scenario, title, instruction, count) in [
        (
            &MIRAGE,
            "Choose Basic Land Type",
            "Choose a basic land type.",
            5,
        ),
        (&TYPE, "Choose Card Type", "Choose a card type.", 9),
        (&COLOR, "Choose One", "Choose a color.", 5),
    ] {
        let mut play = cast(scenario);
        if play.decision().prompt.is(Purpose::Target) {
            play.choose(|_| true);
        }
        let prompt = &play.decision().prompt;
        assert_eq!(english(&prompt.title), title, "{}", scenario.name);
        assert_eq!(english(&prompt.subtitle), instruction);
        assert!(
            matches!(&prompt.body, ShapeBody::Catalog { entries, .. } if entries.len() == count)
        );
        assert!(prompt.buttons.is_empty(), "{}", scenario.name);
        assert!(
            play.click(Click::Entry { index: 1 }).is_none(),
            "{}: a press on an entry answers",
            scenario.name
        );
    }
}

/// A basic land type is chosen with the card that asks in sight. A land that asks as it enters is
/// on no stack, so the prompt holds it up. An Aura spell that asks stands on the stack.
#[test]
fn a_land_that_asks_for_its_type_is_held_up() {
    let mut land = Play::scenario(&Scenario::new("a land asks").hand(P0, &[MULTIVERSAL_PASSAGE]));
    land.choose(|c| matches!(c, Candidate::PlayLand { .. }));
    let mut aura = cast(
        &Scenario::new("an Aura asks")
            .battlefield(P0, &[ISLAND; 2])
            .hand(P0, &[CONVINCING_MIRAGE]),
    );
    if aura.decision().prompt.is(Purpose::Target) {
        aura.choose(|_| true);
    }
    for (play, held_up) in [(&land, &[MULTIVERSAL_PASSAGE][..]), (&aura, &[])] {
        let prompt = &play.decision().prompt;
        assert!(prompt.is(Purpose::BasicLandType));
        let ShapeBody::Catalog { about, .. } = &prompt.body else {
            panic!("a list of land types, not {:?}", prompt.body);
        };
        let names: Vec<_> = (about.iter())
            .map(|&card| play.object(card).name.as_deref().unwrap())
            .collect();
        assert_eq!(names, held_up);
    }
}

/// A second look, at another opponent's hand, holds up only that hand, though the viewer still
/// knows the first one: nothing, where the second hand is empty.
#[test]
fn a_look_holds_up_only_the_hand_just_looked_at() {
    for second_hand in [&[FOREST, ISLAND][..], &[]] {
        let scenario = Scenario::new("two looks in a three-player game")
            .seats(3)
            .at(3, P0, TurnStep::Upkeep)
            .battlefield(P0, &[ISLAND; 4])
            .hand(P0, &[SORCEROUS_SPYGLASS; 2])
            .library(P0, &[ISLAND; 3])
            .hand(P1, &[GRIZZLY_BEARS])
            .hand(P2, second_hand);
        // Only the large layout seats a third player, so the game starts from a checkpoint.
        let (game, view) = recorded_among(&scenario, &[0], &[], |view| {
            matches!(&view.status, Status::Deciding { decision }
                if decision.candidates.iter().any(|c| matches!(c.option, Candidate::Cast { .. })))
        });
        let mut play = Play { game, view };
        for (opponent, hand) in [(1, &[GRIZZLY_BEARS][..]), (2, second_hand)] {
            play.choose(|c| matches!(c, Candidate::Cast { .. }));
            let player = Side::new(opponent);
            while play.decision().kind == Kind::Priority {
                play.choose(|c| *c == Candidate::Pass);
            }
            play.choose(|c| *c == Candidate::Player { player });
            let prompt = &play.decision().prompt;
            assert!(prompt.is(Purpose::CardName), "{:?}", prompt.purpose);
            let ShapeBody::Catalog { about, .. } = &prompt.body else {
                panic!("a list of card names, not {:?}", prompt.body);
            };
            let mut names: Vec<_> = (about.iter())
                .map(|&card| play.object(card).name.as_deref().unwrap())
                .collect();
            names.sort_unstable();
            assert_eq!(names, hand);
            play.click(Click::Entry { index: 0 });
            play.press(ButtonId::Confirm);
        }
    }
}

/// Each opponent reveals their hand, and one tray lays out every hand that has a card to name,
/// lands too, whichever opponent's hand the first of those cards is in.
#[test]
fn a_name_is_chosen_from_one_tray_of_every_revealed_hand() {
    for (first, second, laid_out, offered) in [
        (
            &[GRIZZLY_BEARS, FOREST][..],
            &[ORNITHOPTER, SWAMP][..],
            4,
            2,
        ),
        (&[FOREST], &[ORNITHOPTER, GRIZZLY_BEARS, SWAMP], 3, 2),
    ] {
        let scenario = Scenario::new("two opponents reveal their hands")
            .seats(3)
            .at(3, P0, TurnStep::Upkeep)
            .battlefield(P0, &[ISLAND; 7])
            .hand(P0, &[ALHAMMARRET_HIGH_ARBITER])
            .library(P0, &[ISLAND; 3])
            .hand(P1, first)
            .hand(P2, second);
        // Only the large layout seats a third player, so the game starts from a checkpoint.
        let (game, view) = recorded_among(&scenario, &[0], &[], |view| {
            matches!(&view.status, Status::Deciding { decision }
                if decision.candidates.iter().any(|c| matches!(c.option, Candidate::Cast { .. })))
        });
        let mut play = Play { game, view };
        play.choose(|c| matches!(c, Candidate::Cast { .. }));
        while play.decision().kind == Kind::Priority {
            play.choose(|c| *c == Candidate::Pass);
        }
        let decision = play.decision();
        assert!(decision.prompt.is(Purpose::Choose));
        assert_eq!(english(&decision.prompt.subtitle), "Choose a nonland card.");
        assert_eq!(decision.candidates.len(), offered);
        let ShapeBody::Pick { tray, .. } = &decision.prompt.body else {
            panic!("a pick of a card, not {:?}", decision.prompt.body);
        };
        assert_eq!(tray.len(), laid_out);
        for candidate in &decision.candidates {
            let Candidate::Object { slot } = candidate.option else {
                panic!("a card, not {:?}", candidate.option);
            };
            assert!(tray.contains(&slot), "each card to name is in the tray");
        }
    }
}

#[test]
fn equipment_entry_trigger_shows_only_its_keyword_and_clears_before_the_token() {
    use vellum_session::script::Act;

    const SCENARIO: Scenario = Scenario::new("create a Rebel and attach")
        .battlefield(P0, &[PLAINS; 2])
        .hand(P0, &[GLIMMER_LENS])
        .actions(&[ME.casts(GLIMMER_LENS), Resolve, Resolve]);
    let frames = views(&SCENARIO, |_, _, _| {});
    for seat in [0, 1] {
        assert!(frames.iter().flat_map(|pair| &pair[seat].events).any(|e| matches!(e,
            GameEvent::Ability { item: StackItem::Ability { name, triggered: true, text: Some(text), .. }, .. }
            if name == GLIMMER_LENS && text == "For Mirrodin!"
        )));
        let order: Vec<_> = frames
            .iter()
            .filter_map(|pair| pair[seat].script.as_ref())
            .flat_map(|script| script.beats.iter().flatten())
            .filter_map(|step| match &step.act {
                Act::Emerge { .. } => Some("trigger"),
                Act::Vanish {
                    subject: Subject::Ability { .. },
                    ..
                } => Some("resolve"),
                Act::Appear { object, .. } if object.token => Some("token"),
                Act::Fly { object, .. } if object.attached_to.is_some() => Some("attach"),
                _ => None,
            })
            .collect();
        assert_eq!(order, ["trigger", "resolve", "token", "attach"]);
    }
}

#[test]
fn for_mirrodin_attaches_to_either_new_rebel_with_one_click() {
    use vellum_cards::names::{DOUBLING_SEASON, GOLDWARDENS_HELM};
    use vellum_cards::tokens::REBEL_TOKEN;

    const SCENE: Scenario = Scenario::new("Only the chosen Rebel gets the toughness bonus")
        .hand(P0, &[GOLDWARDENS_HELM])
        .battlefield(
            P0,
            &[DOUBLING_SEASON, GRIZZLY_BEARS, PLAINS, PLAINS, PLAINS],
        )
        .permanents(P0, &[Permanent::token(REBEL_TOKEN).sick()])
        .library(P0, &[PLAINS; 4])
        .library(P1, &[ISLAND; 4]);
    for start in [Play::scenario, Play::large] {
        for index in [0, 1] {
            let mut play = start(&SCENE);
            let existing = play.named(REBEL_TOKEN, ZoneName::Battlefield, Side::YOU)[0];
            play.choose(|c| matches!(c, Candidate::Cast { .. }));
            while play.decision().kind == Kind::Priority && !play.view.stack.is_empty() {
                play.choose(|c| *c == Candidate::Pass);
            }
            let decision = play.decision();
            assert!(decision.prompt.is(Purpose::Attach));
            assert_eq!(english(&decision.prompt.title), "Choose a creature.");
            assert!(decision.prompt.buttons.is_empty());
            let mut rebels = play.named(REBEL_TOKEN, ZoneName::Battlefield, Side::YOU);
            rebels.retain(|&slot| slot != existing);
            assert_eq!(rebels.len(), 2);
            assert_eq!(decision.prompt.marks.len(), 2);
            assert!(
                decision.prompt.marks.iter().all(
                    |mark| matches!(mark.on, Subject::Object { slot } if rebels.contains(&slot))
                )
            );
            assert_eq!(decision.candidates.len(), 2);
            let helm = play.named(GOLDWARDENS_HELM, ZoneName::Battlefield, Side::YOU)[0];
            assert_eq!(play.object(helm).attached_to, None);
            for &slot in &rebels {
                assert_eq!(play.object(slot).pt.unwrap().toughness, 2);
            }
            let chosen = rebels[index];
            assert!(play.on(chosen).is_none());
            assert_eq!(play.object(helm).attached_to, Some(chosen));
            assert_eq!(play.object(chosen).pt.unwrap().toughness, 3);
            assert_eq!(play.object(rebels[1 - index]).pt.unwrap().toughness, 2);
        }
    }
}

#[test]
fn for_mirrodin_only_its_controller_chooses_in_a_four_player_game() {
    use vellum_cards::names::{DELVER_OF_SECRETS, DOUBLING_SEASON};
    use vellum_cards::tokens::REBEL_TOKEN;
    use vellum_scenario::P3;

    const BOARD: Scenario = Scenario::new("Only the two new Rebels are eligible")
        .seats(4)
        .at(3, P0, TurnStep::Upkeep)
        .hand(P0, &[GLIMMER_LENS])
        .battlefield(P0, &[DOUBLING_SEASON, PLAINS, PLAINS])
        .permanents(P0, &[Permanent::new(DELVER_OF_SECRETS).transformed()])
        .library(P0, &[PLAINS; 4])
        .library(P1, &[ISLAND; 4])
        .library(P2, &[ISLAND; 4])
        .library(P3, &[ISLAND; 4]);
    let (game, view) = recorded_among(&BOARD, &[0], &[], |view| {
        matches!(&view.status, Status::Deciding { decision }
            if decision.candidates.iter().any(|c| matches!(c.option, Candidate::Cast { .. })))
    });
    let mut play = Play { game, view };
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    while play.decision().kind == Kind::Priority && !play.view.stack.is_empty() {
        play.choose(|c| *c == Candidate::Pass);
    }
    assert!(play.decision().prompt.is(Purpose::Attach));
    assert_eq!(play.decision().candidates.len(), 2);
    let open = play.game.open().unwrap();
    for seat in [P1, P2, P3] {
        assert!(open.by(seat).is_err());
        assert!(!matches!(
            play.game.view_for(seat).status,
            Status::Deciding { .. }
        ));
    }
    let chosen = play.named(REBEL_TOKEN, ZoneName::Battlefield, Side::YOU)[1];
    assert!(play.on(chosen).is_none());
    for seat in [P0, P1, P2, P3] {
        let view = play.game.view_for(seat);
        let lens = view
            .objects
            .iter()
            .find(|o| o.name.as_deref() == Some(GLIMMER_LENS))
            .unwrap();
        assert_eq!(lens.attached_to, Some(chosen));
    }
}

#[test]
fn for_mirrodin_the_trigger_controller_chooses_after_the_equipment_changes_hands() {
    use vellum_cards::names::{DOUBLING_SEASON, MEMNARCH};
    use vellum_cards::tokens::REBEL_TOKEN;
    use vellum_scenario::prelude::THEM;

    const SCENE: Scenario = Scenario::new("The opponent takes the Equipment in response")
        .hand(P0, &[GLIMMER_LENS])
        .battlefield(P0, &[DOUBLING_SEASON, PLAINS, PLAINS])
        .battlefield(P1, &[MEMNARCH, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(GLIMMER_LENS),
            Resolve,
            ME.passes(),
            THEM.activates(MEMNARCH, 1),
            THEM.targets(GLIMMER_LENS),
            Resolve,
            Resolve,
            ME.picks(REBEL_TOKEN),
            ME.controls(REBEL_TOKEN, 2),
            THEM.controls(GLIMMER_LENS, 1),
        ]);
    let frames = views(&SCENE, |_, _, _| {});
    for view in frames.last().unwrap() {
        let lens = view
            .objects
            .iter()
            .find(|o| o.name.as_deref() == Some(GLIMMER_LENS))
            .unwrap();
        let host = lens.attached_to.unwrap();
        let rebel = view.objects.iter().find(|o| o.slot == host).unwrap();
        assert_eq!(rebel.name.as_deref(), Some(REBEL_TOKEN));
        assert_ne!(rebel.controller, lens.controller);
    }
}

/// A sacrifice asked as a spell or ability resolves names what its text lets the player choose:
/// the kinds of permanent, how many, and "another" where its source is no choice.
#[test]
fn a_resolving_sacrifice_names_what_may_be_chosen() {
    const JOO_DEE: Scenario = Scenario::new("an artifact or creature")
        .battlefield(P0, &[JOO_DEE_ONE_OF_MANY, ORNITHOPTER, SWAMP])
        .library(P0, &[ISLAND; 3]);
    const BARTER: Scenario = Scenario::new("two creatures")
        .battlefield(
            P0,
            &[
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                GRIZZLY_BEARS,
                ORNITHOPTER,
                WETLAND_SAMBAR,
            ],
        )
        .hand(P0, &[BARTER_IN_BLOOD]);
    const HEI_BAI: Scenario = Scenario::new("another creature or artifact")
        .battlefield(
            P0,
            &[SWAMP, SWAMP, PLAINS, PLAINS, GRIZZLY_BEARS, ORNITHOPTER],
        )
        .hand(P0, &[HEI_BAI_SPIRIT_OF_BALANCE]);
    for (scenario, title) in [
        (&JOO_DEE, "Sacrifice an artifact or creature."),
        (&BARTER, "Sacrifice two creatures."),
        (&HEI_BAI, "Sacrifice another artifact or creature?"),
    ] {
        let mut play = Play::scenario(scenario);
        play.choose(|c| matches!(c, Candidate::Cast { .. } | Candidate::Activate { .. }));
        if play.decision().prompt.is(Purpose::Surveil) {
            play.press(ButtonId::Confirm);
        }
        let prompt = &play.decision().prompt;
        assert!(prompt.is(Purpose::Sacrifice), "{:?}", prompt.purpose);
        assert_eq!(english(&prompt.title), title);
    }
}

/// Earth Kingdom Soldier's "up to two target creatures you control" has a printed limit, which
/// its prompt names. Fury divides 4 damage among "any number of" targets, and its prompt says so
/// although it can take at most four.
#[test]
fn a_target_prompt_says_any_number_only_without_a_printed_limit() {
    const PRINTED: Scenario = Scenario::new("up to two targets")
        .battlefield(
            P0,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                TRINKET_MAGE,
                TRINKET_MAGE,
            ],
        )
        .hand(P0, &[EARTH_KINGDOM_SOLDIER]);
    const DIVIDED: Scenario = Scenario::new("damage divided among any number")
        .battlefield(
            P0,
            &[
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                TRINKET_MAGE,
                TRINKET_MAGE,
            ],
        )
        .hand(P0, &[FURY]);
    for (scenario, title) in [
        (&PRINTED, "Target up to two creatures you control."),
        (
            &DIVIDED,
            "Target any number of creatures and/or planeswalkers.",
        ),
    ] {
        let mut play = cast(scenario);
        while !play.decision().prompt.is(Purpose::Target) {
            play.choose(|c| matches!(c, Candidate::Pass));
        }
        assert_eq!(english(&play.decision().prompt.title), title);
    }
}

/// Two creature cards were destroyed, so one is picked from a tray whose title says what becomes
/// of it.
#[test]
fn a_pick_among_destroyed_cards_says_where_the_card_goes() {
    const BALLAD: Scenario = Scenario::new("return a destroyed card")
        .battlefield(P0, &[SWAMP; 7])
        .hand(P0, &[ZERO_POINT_BALLAD])
        .battlefield(P1, &[GRIZZLY_BEARS, WETLAND_SAMBAR]);
    let mut play = cast(&BALLAD);
    while !play.decision().prompt.is(Purpose::Choose) {
        play.choose(|c| matches!(c, Candidate::Number { n: 6 } | Candidate::Pass));
    }
    let prompt = &play.decision().prompt;
    assert!(prompt.is(Purpose::Choose));
    assert_eq!(
        english(&prompt.title),
        "Return a creature card to the battlefield."
    );
    assert!(play.prompt().contains("tray"), "{}", play.prompt());
}

/// A cost that chooses a creature or a warped card in exile is picked where each lies: the
/// creature on the battlefield and the card in its owner's hand fan, with no tray over them.
#[test]
fn a_creature_or_a_warped_card_is_chosen_where_it_lies() {
    const SCENE: Scenario = Scenario::new("choose a creature or a warped card")
        .battlefield(
            P0,
            &[GRIZZLY_BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST, FOREST],
        )
        .hand(P0, &[BYGONE_COLOSSUS, CLOSE_ENCOUNTER])
        .battlefield(P1, &[ORNITHOPTER]);
    let mut play = Play::scenario(&SCENE);
    let colossus = play.named(BYGONE_COLOSSUS, ZoneName::Hand, Side::YOU)[0];
    play.choose(|c| matches!(c, Candidate::Cast { slot, .. } if *slot == colossus));
    // The Colossus is exiled at the end of this turn, and the lands untap for the next.
    while play
        .named(BYGONE_COLOSSUS, ZoneName::Exile, Side::YOU)
        .is_empty()
        || play.view.turn.step != Step::PrecombatMain
        || play.view.turn.active != Side::YOU
    {
        play.choose(|c| matches!(c, Candidate::Pass | Candidate::Done));
    }
    let encounter = play.named(CLOSE_ENCOUNTER, ZoneName::Hand, Side::YOU)[0];
    play.choose(|c| matches!(c, Candidate::Cast { slot, .. } if *slot == encounter));
    let target = play.named(ORNITHOPTER, ZoneName::Battlefield, Side::OPPONENT)[0];
    play.on(target);
    let prompt = &play.decision().prompt;
    assert_eq!(
        english(&prompt.title),
        "Choose a creature you control or a warped creature card you own in exile."
    );
    assert!(matches!(&prompt.body, ShapeBody::Pick { tray, .. } if tray.is_empty()));
    let warped = play.named(BYGONE_COLOSSUS, ZoneName::Exile, Side::YOU)[0];
    let bears = play.named(GRIZZLY_BEARS, ZoneName::Battlefield, Side::YOU)[0];
    let shown = play.prompt();
    for card in [warped, bears] {
        assert!(shown.contains(&format!("#{card}")), "{shown}");
    }
    // One click answers.
    assert!(play.on(warped).is_none());
    assert!(
        play.named(CLOSE_ENCOUNTER, ZoneName::Hand, Side::YOU)
            .is_empty()
    );
}

/// Tapestry Warden has a creature station with its toughness where that is greater than its
/// power, so the prompt stops saying "equal to its power" while it can tap such a creature.
#[test]
fn a_station_prompt_names_power_only_where_every_creature_uses_it() {
    const POWER: &str = "Tap a creature to add charge counters equal to its power.";
    const WARDEN: &[Permanent] = &[Permanent::new(TAPESTRY_WARDEN).tapped()];
    const EQUAL: &[&str] = &[WARMAKER_GUNSHIP, TRINKET_MAGE, GRIZZLY_BEARS];
    const MIXED: &[&str] = &[WARMAKER_GUNSHIP, ORNITHOPTER, GRIZZLY_BEARS];
    for (wardens, battlefield, title) in [
        (&[][..], MIXED, POWER),
        (WARDEN, EQUAL, POWER),
        (WARDEN, MIXED, "Tap a creature to add charge counters."),
    ] {
        let mut play = Play::scenario(
            &Scenario::new("station with one of two creatures")
                .permanents(P0, wardens)
                .battlefield(P0, battlefield),
        );
        play.choose(|c| matches!(c, Candidate::Activate { .. }));
        let prompt = &play.decision().prompt;
        assert!(prompt.is(Purpose::Station), "{battlefield:?}");
        assert_eq!(english(&prompt.title), title, "{battlefield:?}");
    }
}

#[test]
fn bolster_accepts_either_tied_creature_with_one_click() {
    use vellum_cards::{library::actions::bolster, props};

    let scene = bolster::SCENARIOS[0]
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4]);
    for name in [props::FLIER.card, props::VANILLA.card] {
        let mut play = cast(&scene);
        while play.decision().kind == Kind::Priority {
            play.choose(|c| *c == Candidate::Pass);
        }
        let decision = play.decision();
        assert!(decision.prompt.is(Purpose::Choose));
        assert_eq!(english(&decision.prompt.title), "Choose a creature.");
        assert!(decision.prompt.buttons.is_empty());
        assert_eq!(decision.candidates.len(), 2);
        let slot = play.named(name, ZoneName::Battlefield, Side::YOU)[0];
        assert!(play.on(slot).is_none());
        assert_eq!(play.object(slot).counters[0].count, 2);
    }
}

/// A stolen creature, a transformed card, a token with a counter and a face-down land
/// all tie the incoming 2/2. The opponent's 2/1 and the other copy in hand stay out.
#[test]
fn bolster_uses_current_creatures_and_control() {
    use vellum_cards::names::{
        ADELINE_RESPLENDENT_CATHAR, CONTROL_MAGIC, DELVER_OF_SECRETS, SANDSTEPPE_SCAVENGER,
    };
    use vellum_cards::tokens::HUMAN_TOKEN;
    use vellum_engine::state::CounterKind;

    const SCENE: Scenario = Scenario::new("Five creatures tie for least toughness")
        .hand(
            P0,
            &[CONTROL_MAGIC, SANDSTEPPE_SCAVENGER, SANDSTEPPE_SCAVENGER],
        )
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, FOREST, FOREST, FOREST, FOREST, FOREST,
            ],
        )
        .permanents(
            P0,
            &[
                Permanent::token(HUMAN_TOKEN).counters(CounterKind::PlusOne, 1),
                Permanent::new(DELVER_OF_SECRETS).transformed(),
                Permanent::new(FOREST).face_down(),
            ],
        )
        .battlefield(P1, &[GRIZZLY_BEARS, WETLAND_SAMBAR])
        .library(P0, &[PLAINS, PLAINS, ADELINE_RESPLENDENT_CATHAR])
        .library(P1, &[PLAINS; 4]);

    let mut play = Play::scenario(&SCENE);
    let bears = play.named(GRIZZLY_BEARS, ZoneName::Battlefield, Side::OPPONENT)[0];
    for name in [CONTROL_MAGIC, SANDSTEPPE_SCAVENGER] {
        let spell = play.named(name, ZoneName::Hand, Side::YOU)[0];
        play.choose(|c| matches!(c, Candidate::Cast { slot, .. } if *slot == spell));
        if name == CONTROL_MAGIC {
            play.choose(|c| *c == Candidate::Object { slot: bears });
        }
        while play.decision().kind == Kind::Priority && !play.view.stack.is_empty() {
            play.choose(|c| *c == Candidate::Pass);
        }
    }
    let decision = play.decision();
    assert!(decision.prompt.is(Purpose::Choose));
    assert_eq!(english(&decision.prompt.title), "Choose a creature.");
    assert_eq!(decision.candidates.len(), 5);
    for candidate in &decision.candidates {
        let Candidate::Object { slot } = candidate.option else {
            panic!("Expected a creature");
        };
        let creature = play.object(slot);
        assert_eq!(creature.controller, Side::YOU);
        assert_eq!(creature.zone, ZoneName::Battlefield);
        assert_eq!(creature.pt.unwrap().toughness, 2);
    }
    assert!(play.on(bears).is_none());
    assert_eq!(play.object(bears).counters[0].count, 2);
}

#[test]
fn both_seats_see_bolster_count_on_the_chosen_creature_without_targeting() {
    use vellum_cards::{library::actions::bolster, props};
    use vellum_session::protocol::Counter;
    use vellum_session::script::{Act, Arrow, Tally};

    let recorded = views(&bolster::SCENARIOS[0], |_, _, _| {});
    for seat in [0, 1] {
        let mut counts = Vec::new();
        for step in recorded
            .iter()
            .filter_map(|pair| pair[seat].script.as_ref())
            .flat_map(|script| script.beats.iter().flatten())
        {
            match &step.act {
                Act::Point { arrow, .. } => assert_eq!(*arrow, Arrow::Source),
                Act::Count {
                    tally:
                        Tally::Counters {
                            counter: Counter::PlusOne,
                            object,
                            ..
                        },
                } => counts.push((object.name.as_deref(), object.counters[0].count)),
                _ => {}
            }
        }
        assert_eq!(counts, [(Some(props::VANILLA.card), 2)]);
    }
}
