//! What a view says of a permanent's state that its card does not: phased out, the cards
//! merged under it, and the card a copy really is. And what the table reads of its card: that
//! it has a mana ability.

use crate::common::fixtures::{
    COPY_MERGED_CREATURE, GEMRAZER_OVER_FACE_DOWN_CARD, GEMRAZER_UNDER_CREATURE, TEFERIS_PROTECTION,
};
use vellum_cards::names;
use vellum_cards::props::Prop;
use vellum_engine::{Large, TurnStep};
use vellum_scenario::prelude::{DecisionKind, ME, Resolve, THEM, advance_to, stack};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_session::protocol::{Facing, ObjectView, PlayerView, Side, StackItem, ZoneName};

use crate::common;
use crate::play::Play;

/// The objects named `name` in `view`.
fn named<'a>(view: &'a PlayerView, name: &str) -> Vec<&'a ObjectView> {
    (view.objects.iter())
        .filter(|o| o.name.as_deref() == Some(name))
        .collect()
}

#[test]
fn both_seats_see_devotion_independently_of_creature_stats() {
    const DAXOS: &str = names::DAXOS_BLESSED_BY_THE_SUN;
    const GOD: &str = names::HELIOD_SUN_CROWNED;
    const BOARD: Scenario = Scenario::new("devotion and a counter")
        .permanents(
            P0,
            &[
                Permanent::new(DAXOS).counters(vellum_engine::state::CounterKind::PlusOne, 1),
                Permanent::new(GOD),
            ],
        )
        .battlefield(
            P1,
            &[names::SAVANNAH_LIONS, names::PURPHOROS_GOD_OF_THE_FORGE],
        );
    let (table, mut state) = vellum_scenario::position(&vellum_cards::CARDS, &BOARD).unwrap();
    vellum_engine::rederive(&mut state, &table).unwrap();
    for viewer in [P0, P1] {
        let view = vellum_session::protocol::player_view(
            &table,
            vellum_engine::Observation::new(&state, viewer),
            vellum_session::protocol::Moment::Playing,
            vellum_session::StopsSetting::SMART,
            &[],
        );
        let creature = named(&view, DAXOS)[0];
        assert_eq!(creature.devotion, Some(3));
        assert_eq!(creature.pt.unwrap().toughness, 4);
        let god = named(&view, GOD)[0];
        assert_eq!(god.devotion, Some(3));
        assert!(god.pt.is_none());
        assert_eq!(
            named(&view, names::PURPHOROS_GOD_OF_THE_FORGE)[0].devotion,
            Some(1)
        );
        assert_eq!(named(&view, names::SAVANNAH_LIONS)[0].devotion, None);
    }
}

/// Both players see which creature each card in exile haunts, whoever owns the card, until that
/// creature dies.
#[test]
fn both_seats_see_the_creature_that_each_exiled_card_haunts() {
    const THRULL: &str = names::ABSOLVER_THRULL;
    const CRY: &str = names::CRY_OF_CONTRITION;
    const BOLT: &str = names::LIGHTNING_BOLT;
    const MOUNTAIN: &str = names::MOUNTAIN;
    const HAUNTED: &str = Prop::GreenCreature;
    const PLAYED: Scenario = Scenario::new("two players' cards haunt one creature, which dies")
        .hand(P0, &[CRY, BOLT, BOLT])
        .hand(P1, &[names::FOREST, names::ISLAND])
        .battlefield(P0, &[names::SWAMP, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[THRULL, HAUNTED, Prop::Flier])
        .actions(&[
            ME.casts(CRY),
            ME.targets_player(THEM),
            Resolve,
            THEM.picks(names::FOREST),
            ME.targets(HAUNTED),
            Resolve,
            ME.casts(BOLT),
            ME.targets(THRULL),
            Resolve,
            THEM.targets(HAUNTED),
            Resolve,
            ME.casts(BOLT),
            ME.targets(HAUNTED),
            Resolve,
        ]);
    // For each seat, whether some view had both cards in exile with their creature alive, and
    // whether some view had both there after it died.
    let mut haunting = [false; 2];
    let mut ended = [false; 2];
    for seats in common::views(&PLAYED, |_, _, _| {}) {
        for (seat, view) in seats.iter().enumerate() {
            let exiled: Vec<_> = [THRULL, CRY]
                .into_iter()
                .flat_map(|name| named(view, name))
                .filter(|o| o.zone == ZoneName::Exile)
                .collect();
            let creature = named(view, HAUNTED)[0];
            let alive = creature.zone == ZoneName::Battlefield;
            for card in &exiled {
                assert_eq!(card.exiled_with, alive.then_some(creature.slot));
            }
            if exiled.len() == 2 {
                if alive {
                    haunting[seat] = true;
                } else {
                    ended[seat] = true;
                }
            }
        }
    }
    assert_eq!((haunting, ended), ([true; 2], [true; 2]));
}

/// Both players see a Spacecraft's charge counters, none included, and which of its station
/// symbols they reach. No other permanent shows any.
#[test]
fn both_seats_see_which_station_symbols_are_reached() {
    use vellum_engine::state::CounterKind;
    use vellum_session::protocol::StationView;

    const GUNSHIP: &str = names::WARMAKER_GUNSHIP;
    const SAWSHIP: &str = names::GALVANIZING_SAWSHIP;
    const BOARD: Scenario = Scenario::new("two Spacecraft")
        .permanents(
            P0,
            &[
                Permanent::new(GUNSHIP),
                Permanent::new(names::SAVANNAH_LIONS),
            ],
        )
        .permanents(
            P1,
            &[Permanent::new(SAWSHIP).counters(CounterKind::Charge, 3)],
        );
    let (table, mut state) = vellum_scenario::position(&vellum_cards::CARDS, &BOARD).unwrap();
    vellum_engine::rederive(&mut state, &table).unwrap();
    for viewer in [P0, P1] {
        let view = vellum_session::protocol::player_view(
            &table,
            vellum_engine::Observation::new(&state, viewer),
            vellum_session::protocol::Moment::Playing,
            vellum_session::StopsSetting::SMART,
            &[],
        );
        let station = |name| named(&view, name)[0].station.clone();
        assert_eq!(station(GUNSHIP), StationView::of(0, [6]));
        assert_eq!(station(SAWSHIP), StationView::of(3, [3]));
        assert!(station(SAWSHIP).unwrap().reached() && !station(GUNSHIP).unwrap().reached());
        assert_eq!(station(names::SAVANNAH_LIONS), None);
    }
}

/// A flier that gained defender and lost flying, and a creature that can neither attack nor
/// block, say so to both seats. A creature with no change says nothing, and neither does one
/// whose own card prints the keyword.
#[test]
fn both_seats_see_the_abilities_a_creature_gained_and_lost() {
    use vellum_session::protocol::{AbilityChange, MarkedAbility};

    const AURAS: Scenario = Scenario::new("a flier loses its abilities, another can't fight")
        .battlefield(
            P0,
            &[names::ISLAND, names::ISLAND, names::PLAINS, names::PLAINS],
        )
        .battlefield(P1, &[Prop::Flier, Prop::Vanilla, names::ORNITHOPTER])
        .hand(P0, &[names::SPIDER_MAN_NO_MORE, names::PACIFISM])
        .actions(&[
            ME.casts(names::SPIDER_MAN_NO_MORE),
            ME.targets(Prop::Flier),
            Resolve,
            ME.casts(names::PACIFISM),
            ME.targets(Prop::Vanilla),
            Resolve,
        ]);
    let gained = |ability| AbilityChange {
        ability,
        lost: false,
    };
    let lost = AbilityChange {
        ability: MarkedAbility::Flying,
        lost: true,
    };
    let views = common::views(&AURAS, |_, _, _| {});
    for view in views.last().expect("the scenario has views") {
        let changes = |name| &named(view, name)[0].ability_changes[..];
        assert_eq!(
            changes(Prop::Flier),
            [gained(MarkedAbility::Defender), lost]
        );
        assert_eq!(
            changes(Prop::Vanilla),
            [
                gained(MarkedAbility::CantAttack),
                gained(MarkedAbility::CantBlock),
            ]
        );
        assert_eq!(changes(names::ORNITHOPTER), []);
    }
}

/// A creature that prints phasing still wears its mark, so that either player can tell on any
/// turn that it will be gone after its controller's next untap step.
#[test]
fn both_seats_see_that_a_creature_has_printed_phasing() {
    use vellum_session::protocol::{AbilityChange, MarkedAbility};

    const PRINTED: Scenario =
        Scenario::new("printed phasing").battlefield(P0, &[names::BREEZEKEEPER]);
    let (table, mut state) = vellum_scenario::position(&vellum_cards::CARDS, &PRINTED).unwrap();
    vellum_engine::rederive(&mut state, &table).unwrap();
    for viewer in [P0, P1] {
        let view = vellum_session::protocol::player_view(
            &table,
            vellum_engine::Observation::new(&state, viewer),
            vellum_session::protocol::Moment::Playing,
            vellum_session::StopsSetting::SMART,
            &[],
        );
        assert_eq!(
            named(&view, names::BREEZEKEEPER)[0].ability_changes,
            [AbilityChange {
                ability: MarkedAbility::Phasing,
                lost: false,
            }]
        );
    }
}

/// A spell's arrow goes once its target phases out, in both seats' views.
#[test]
fn a_spell_names_no_target_that_phased_out() {
    const GUARD: &str = names::TEFERIS_HONOR_GUARD;
    const BOLTED: Scenario = Scenario::new("phasing out in response to a bolt")
        .battlefield(P0, &[GUARD, names::MOUNTAIN, names::ISLAND, names::ISLAND])
        .hand(P0, &[names::LIGHTNING_BOLT])
        .actions(&[
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets(GUARD),
            ME.activates(GUARD, 0),
            Resolve,
            stack(1),
        ]);
    let views = common::views(&BOLTED, |_, _, _| {});
    for view in views.last().expect("the scenario has views") {
        assert!(named(view, GUARD)[0].phased_out);
        let [StackItem::Spell { targets, .. }] = &view.stack[..] else {
            panic!("the bolt waits alone: {:?}", view.stack);
        };
        assert_eq!(targets, &[]);
    }
}

#[test]
fn both_seats_see_the_controllers_delirium_progress() {
    const CARD: &str = names::DRAGONS_RAGE_CHANNELER;
    const THREE: &[&str] = &[
        names::ISLAND,
        names::BRAINSTORM,
        names::COUNTERSPELL,
        names::PONDER,
    ];
    const FOUR: &[&str] = &[
        names::ISLAND,
        names::BRAINSTORM,
        names::PONDER,
        names::BLOODGHAST,
    ];
    const BELOW: Scenario = Scenario::new("three types in one graveyard")
        .battlefield(P0, &[CARD])
        .graveyard(P0, THREE)
        .graveyard(P1, &[names::BLOODGHAST]);
    const MET: Scenario = Scenario::new("four types in one graveyard")
        .battlefield(P0, &[CARD])
        .graveyard(P0, FOUR);
    for (scenario, count, power) in [(&BELOW, 3, 1), (&MET, 4, 3)] {
        let (table, mut state) = vellum_scenario::position(&vellum_cards::CARDS, scenario).unwrap();
        vellum_engine::rederive(&mut state, &table).unwrap();
        for viewer in [P0, P1] {
            let view = vellum_session::protocol::player_view(
                &table,
                vellum_engine::Observation::new(&state, viewer),
                vellum_session::protocol::Moment::Playing,
                vellum_session::StopsSetting::SMART,
                &[],
            );
            let card = named(&view, CARD)[0];
            let [fact] = card.condition_progress.as_slice() else {
                panic!(
                    "one progress entry for the ability: {:?}",
                    card.condition_progress
                );
            };
            assert_eq!(fact.label, "Delirium");
            assert_eq!((fact.count, fact.of), (count, 4));
            assert_eq!(fact.items.len() as u32, count);
            assert_eq!(fact.items.iter().any(|kind| kind == "Creature"), count == 4);
            assert_eq!(card.pt.unwrap().power, power);
        }
    }
}

/// A condition that holds while a count stays low has no progress toward it: Quantum Riddler's
/// "one or fewer cards in hand" never reads as "Cards in your hand 3/1".
#[test]
fn a_condition_on_a_low_count_shows_no_progress() {
    const CARD: &str = names::QUANTUM_RIDDLER;
    const SCENARIO: Scenario = Scenario::new("three cards in hand")
        .battlefield(P0, &[CARD])
        .hand(P0, &[names::ISLAND, names::BRAINSTORM, names::PONDER]);
    let (table, mut state) = vellum_scenario::position(&vellum_cards::CARDS, &SCENARIO).unwrap();
    vellum_engine::rederive(&mut state, &table).unwrap();
    let view = vellum_session::protocol::player_view(
        &table,
        vellum_engine::Observation::new(&state, P0),
        vellum_session::protocol::Moment::Playing,
        vellum_session::StopsSetting::SMART,
        &[],
    );
    assert_eq!(named(&view, CARD)[0].condition_progress, []);
}

#[test]
fn the_other_face_is_sent_only_for_known_cards() {
    const JACE: &str = names::JACE_VRYNS_PRODIGY;
    const BACK: &str = names::JACE_TELEPATH_UNBOUND;
    const SCENARIO: Scenario = Scenario::new("both faces of a known card")
        .hand(P0, &[JACE])
        .permanents(P0, &[Permanent::new(JACE).transformed()]);
    let (table, mut state) = vellum_scenario::position(&vellum_cards::CARDS, &SCENARIO).unwrap();
    vellum_engine::rederive(&mut state, &table).unwrap();
    let [mine, theirs] = [P0, P1].map(|seat| {
        vellum_session::protocol::player_view(
            &table,
            vellum_engine::Observation::new(&state, seat),
            vellum_session::protocol::Moment::Thinking {
                resolving: None,
                decision: None,
            },
            vellum_session::StopsSetting::SMART,
            &[],
        )
    });

    let [front] = named(&mine, JACE)[..] else {
        panic!("one Jace in hand");
    };
    assert_eq!(front.zone, ZoneName::Hand);
    assert_eq!(front.other_face.as_deref(), Some(BACK));
    let hidden = theirs
        .objects
        .iter()
        .find(|object| object.slot == front.slot)
        .unwrap();
    assert!(hidden.name.is_none());
    assert!(hidden.other_face.is_none());
    for view in [&mine, &theirs] {
        let [back] = named(view, BACK)[..] else {
            panic!("one Jace on the battlefield");
        };
        assert_eq!(back.facing, Facing::Up);
        assert_eq!(back.other_face.as_deref(), Some(JACE));
    }
}

/// Both players see a transforming permanent change its face, even though it stays face up.
#[test]
fn transforming_a_permanent_emits_a_flip_for_both_seats() {
    const SCENARIO: Scenario = Scenario::new("a transforming permanent's flip")
        .at(2, P1, TurnStep::End)
        .battlefield(P0, &[names::DELVER_OF_SECRETS])
        .library(P0, &[names::LIGHTNING_BOLT, names::ISLAND])
        .actions(&[advance_to(3, TurnStep::Upkeep), Resolve, ME.yes()]);
    let scripts = common::scripts(&SCENARIO);
    for seat in 0..2 {
        assert!(
            scripts.iter().any(|views| {
                views[seat]
                    .lines()
                    .any(|line| line.contains("flip ") && line.contains("Insectile Aberration"))
            }),
            "seat {seat} did not see the transformation: {scripts:?}"
        );
    }
}

/// Gemrazer mutating under Blood Artist leaves Gemrazer's card in the merged zone, and both
/// seats' views send it as part of the permanent ([CR 731.2b]): "As an object merges with a
/// permanent, that object leaves its previous zone and becomes part of an object on the
/// battlefield".
///
/// [CR 731.2b]: https://yawgatog.com/resources/magic-rules/#R7312b
#[test]
fn a_merged_permanents_other_cards_are_sent_as_part_of_it() {
    let views = common::views(GEMRAZER_UNDER_CREATURE, |_, _, _| {});
    for view in views.last().expect("a view") {
        let [artist] = named(view, "Blood Artist")[..] else {
            panic!("one Blood Artist");
        };
        let [gemrazer] = named(view, "Gemrazer")[..] else {
            panic!("one Gemrazer");
        };
        assert_eq!(artist.zone, ZoneName::Battlefield);
        assert_eq!(gemrazer.zone, ZoneName::Merged);
        assert_eq!(gemrazer.part_of, Some(artist.slot));
        assert!(!view.battlefield.contains(&gemrazer.slot));
    }
}

/// Glasspool Mimic entering as a copy of Gemrazer's merged creature shows Gemrazer, and says
/// it is really Glasspool Mimic ([CR 707.2]). The merged creature itself, though a copy effect
/// gives it its values, says nothing: its cards are drawn under it.
///
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
#[test]
fn a_copy_says_what_card_it_really_is() {
    let views = common::views(COPY_MERGED_CREATURE, |_, _, _| {});
    let copied = |view: &PlayerView| {
        named(view, "Gemrazer")
            .into_iter()
            .filter(|o| o.zone == ZoneName::Battlefield)
            .filter_map(|o| o.really.clone())
            .collect::<Vec<_>>()
    };
    let seen = views
        .iter()
        .find(|seats| seats.iter().all(|v| !copied(v).is_empty()))
        .expect("a view with the copy on the battlefield");
    for view in seen {
        assert_eq!(copied(view), vec!["Glasspool Mimic".to_owned()]);
    }
}

#[test]
fn both_seats_see_the_subtype_and_flying_a_copy_gained() {
    use vellum_session::protocol::Keyword;

    const COPY: Scenario = Scenario::new("Mockingbird copies Mother of Runes")
        .battlefield(P0, &[names::ISLAND])
        .battlefield(P1, &[names::MOTHER_OF_RUNES])
        .hand(P0, &[names::MOCKINGBIRD])
        .actions(&[
            ME.casts(names::MOCKINGBIRD),
            Resolve,
            ME.picks_up_to(names::MOTHER_OF_RUNES),
        ]);
    let views = common::views(&COPY, |_, _, _| {});
    let after = views.last().expect("a view after the copy choice");
    for view in after {
        let copy = named(view, names::MOTHER_OF_RUNES)
            .into_iter()
            .find(|object| object.really.as_deref() == Some(names::MOCKINGBIRD))
            .expect("Mockingbird entered as a copy");
        assert_eq!(
            copy.type_line.as_deref(),
            Some("Creature — Human Cleric Bird")
        );
        assert!(copy.keywords.contains(&Keyword::Flying));
    }
}

/// Gemrazer mutating over a creature Abhorrent Oculus manifested makes a face-up Gemrazer that
/// both seats see, while the card under it stays face down: its controller's view names it, and
/// the opponent's draws it face down with no name ([CR 731.2e]): "If a merged permanent contains face-up
/// and face-down components, the permanent's status is determined by its topmost component."
///
/// [CR 731.2e]: https://yawgatog.com/resources/magic-rules/#R7312e
#[test]
fn a_face_down_card_under_a_merged_permanent_stays_hidden() {
    let views = common::views(GEMRAZER_OVER_FACE_DOWN_CARD, |_, _, _| {});
    // The card drawn under the merged Gemrazer: its name and whether it is face down.
    let under = |view: &PlayerView| {
        let [gemrazer] = named(view, "Gemrazer")[..] else {
            panic!("one Gemrazer in {:?}", view.objects);
        };
        assert_eq!(gemrazer.zone, ZoneName::Battlefield);
        assert_eq!(gemrazer.facing, Facing::Up);
        let [card] = (view.objects.iter())
            .filter(|o| o.part_of == Some(gemrazer.slot))
            .collect::<Vec<_>>()[..]
        else {
            panic!("one card under Gemrazer");
        };
        (card.name.clone(), card.facing)
    };
    let [mine, theirs] = views.last().expect("a view");
    assert_eq!(
        under(mine),
        (Some("Wetland Sambar".to_owned()), Facing::Up),
        "its controller knows the card under it"
    );
    assert_eq!(
        under(theirs),
        (None, Facing::Down),
        "the opponent never saw the card under it"
    );
}

/// Teferi's Protection phases out its controller's permanents ([CR 702.26b]): they stay on
/// the battlefield, marked phased out in both seats' views.
///
/// [CR 702.26b]: https://yawgatog.com/resources/magic-rules/#R70226b
#[test]
fn phased_out_permanents_stay_on_the_battlefield_marked() {
    let views = common::views(TEFERIS_PROTECTION, |_, _, _| {});
    let phased = |view: &PlayerView| {
        (view.objects.iter())
            .filter(|o| o.phased_out)
            .map(|o| (o.zone, o.controller))
            .collect::<Vec<_>>()
    };
    let [mine, theirs] = views
        .iter()
        .find(|seats| seats.iter().all(|v| !phased(v).is_empty()))
        .expect("a view with phased-out permanents");
    assert!(
        (phased(mine).iter())
            .all(|&(zone, side)| zone == ZoneName::Battlefield && side == Side::YOU)
    );
    assert!(
        (phased(theirs).iter())
            .all(|&(zone, side)| zone == ZoneName::Battlefield && side == Side::OPPONENT)
    );
}

/// A permanent with phasing and the opponent's Aura on it phase out and in where they lie: the
/// scripts of those untap steps move no permanent.
#[test]
fn nothing_moves_as_a_creature_and_its_aura_phase_out_and_in() {
    const SCENARIO: Scenario = Scenario::new("an opponent's Aura phases out with a creature")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::SANDBAR_CROCODILE, names::MUTAVAULT])
        .battlefield(P1, &[names::PLAINS])
        .hand(P1, &[names::HOLY_STRENGTH])
        .library(P0, &[names::ISLAND; 3])
        .library(P1, &[names::ISLAND; 3])
        .actions(&[
            THEM.casts(names::HOLY_STRENGTH),
            Resolve,
            advance_to(3, TurnStep::Upkeep),
            advance_to(5, TurnStep::Upkeep),
        ]);
    let marks = common::views(&SCENARIO, |_, _, _| {});
    assert!(
        (marks.iter()).any(|[mine, _]| mine.objects.iter().filter(|o| o.phased_out).count() == 2)
    );
    assert!(
        marks.last().unwrap()[0]
            .objects
            .iter()
            .all(|o| !o.phased_out)
    );
    for [mine, theirs] in common::scripts(&SCENARIO) {
        for script in [mine, theirs] {
            assert!(!script.contains("battlefield>battlefield"), "{script}");
        }
    }
}

/// A phased-out Saga has no layer results to read its subtypes from ([CR 702.26b]): "a
/// phased-out permanent is treated as though it does not exist". Building a view that holds one
/// once panicked with "derived characteristics of a permanent".
///
/// [CR 702.26b]: https://yawgatog.com/resources/magic-rules/#R70226b
#[test]
fn a_phased_out_saga_still_has_a_view() {
    const PHASED_SAGA: Scenario = Scenario::new("a Saga phased out by Teferi's Protection")
        .at(2, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::THE_ELDEST_REBORN,
            ],
        )
        .hand(P0, &[names::TEFERIS_PROTECTION])
        .library(P0, &[names::PLAINS; 3])
        .library(P1, &[names::PLAINS; 3])
        .actions(&[ME.casts(names::TEFERIS_PROTECTION), Resolve]);
    let views = common::views(&PHASED_SAGA, |_, _, _| {});
    assert!(views.iter().flatten().any(|v| {
        named(v, names::THE_ELDEST_REBORN)
            .iter()
            .any(|o| o.phased_out)
    }));
}

/// Mana Crypt and an Island have mana abilities ([CR 605.1a]): "An activated ability is a
/// mana ability if it meets all of the following criteria". Leonin Scimitar has none.
///
/// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
#[test]
fn a_view_says_which_permanents_have_a_mana_ability() {
    const ARTIFACTS: Scenario = Scenario::new("artifacts")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(names::MANA_CRYPT),
                Permanent::new(names::LEONIN_SCIMITAR),
            ],
        )
        .permanents(P1, &[Permanent::new(names::ISLAND)])
        .library(P0, &[names::PLAINS; 6])
        .library(P1, &[names::PLAINS; 6]);
    let play = Play::against(&ARTIFACTS, None);
    for (name, side, has) in [
        (names::MANA_CRYPT, Side::YOU, true),
        (names::LEONIN_SCIMITAR, Side::YOU, false),
        (names::ISLAND, Side::OPPONENT, true),
    ] {
        let [slot] = play.named(name, ZoneName::Battlefield, side)[..] else {
            panic!("one {name}");
        };
        assert_eq!(play.object(slot).mana_ability, has, "{name}");
    }
}

/// Infernal Darkness has every land make {B}, so both seats are told that of either side's
/// Island and nothing of a Swamp, which makes what it did.
#[test]
fn both_seats_see_the_mana_a_changed_land_makes() {
    const DARKNESS: Scenario = Scenario::new("Infernal Darkness over both players' lands")
        .battlefield(P0, &[names::INFERNAL_DARKNESS, names::ISLAND])
        .battlefield(P1, &[names::ISLAND, names::SWAMP]);
    let (table, mut state) = vellum_scenario::position(&vellum_cards::CARDS, &DARKNESS).unwrap();
    vellum_engine::rederive(&mut state, &table).unwrap();
    for viewer in [P0, P1] {
        let view = vellum_session::protocol::player_view(
            &table,
            vellum_engine::Observation::new(&state, viewer),
            vellum_session::protocol::Moment::Playing,
            vellum_session::StopsSetting::SMART,
            &[],
        );
        let islands = named(&view, names::ISLAND);
        assert_eq!(islands.len(), 2);
        for island in islands {
            let made = island.makes_mana.as_ref().expect("a changed Island");
            assert_eq!(
                (made.symbols.as_str(), made.ability.as_str()),
                ("{B}", "{T}: Add {B}.")
            );
        }
        assert_eq!(named(&view, names::SWAMP)[0].makes_mana, None);
    }
}

/// Both seats are told the mana that Ice Cauldron noted as its cost was paid.
#[test]
fn both_seats_see_the_mana_a_cauldron_noted() {
    const NOTED: Scenario =
        Scenario::new("a Cauldron with a note").battlefield(P0, &[names::ICE_CAULDRON]);
    // The Small layout has no room for the note, and a game that needs it goes on in Large.
    let (table, mut state) =
        vellum_scenario::position_in::<Large>(&vellum_cards::CARDS, &NOTED).unwrap();
    let cauldron = state.object_ref(state.battlefield()[0]);
    state
        .note_mana_amounts(cauldron, [0, 2, 0, 0, 0, 0])
        .expect("room for the note");
    vellum_engine::rederive(&mut state, &table).unwrap();
    for viewer in [P0, P1] {
        let view = vellum_session::protocol::player_view(
            &table,
            vellum_engine::Observation::new(&state, viewer),
            vellum_session::protocol::Moment::Playing,
            vellum_session::StopsSetting::SMART,
            &[],
        );
        let noted = named(&view, names::ICE_CAULDRON)[0].noted.as_deref();
        assert_eq!(noted, Some("{U}{U}"));
    }
}

#[test]
fn both_seats_see_the_abilities_a_permanent_is_granted() {
    // The Tabernacle at Pendrell Vale gives every creature an upkeep trigger, which no
    // paragraph of the creature's printed text says. The battlefield is public, so each seat
    // is told it for either side's creature, and a permanent with nothing granted gets none.
    const GRANTING: Scenario = Scenario::new("the Tabernacle over each side's creature")
        .battlefield(
            P0,
            &[
                names::THE_TABERNACLE_AT_PENDRELL_VALE,
                names::HILL_GIANT,
                names::ISLAND,
            ],
        )
        .battlefield(P1, &[names::GRIZZLY_BEARS]);
    let (table, mut state) = vellum_scenario::position(&vellum_cards::CARDS, &GRANTING).unwrap();
    vellum_engine::rederive(&mut state, &table).unwrap();
    for viewer in [P0, P1] {
        let view = vellum_session::protocol::player_view(
            &table,
            vellum_engine::Observation::new(&state, viewer),
            vellum_session::protocol::Moment::Playing,
            vellum_session::StopsSetting::SMART,
            &[],
        );
        for creature in [names::HILL_GIANT, names::GRIZZLY_BEARS] {
            let [object] = named(&view, creature)[..] else {
                panic!("one {creature}");
            };
            assert_eq!(
                object.granted,
                ["At the beginning of your upkeep, destroy this permanent unless you pay {1}."],
                "{creature} seen by {viewer:?}"
            );
            assert_eq!(object.text, None, "nothing changed its text");
        }
        assert!(named(&view, names::ISLAND)[0].granted.is_empty());
    }
}

/// How many unused exhaust abilities `view` says that the permanent `name` has.
fn exhausts_left(view: &PlayerView, name: &str) -> Option<u8> {
    named(view, name)[0].exhausts_left()
}

/// The size of the stack and what [`exhausts_left`] says in each seat's views, without repeats.
fn exhaust_counts(scenario: &Scenario, name: &str) -> [Vec<(usize, Option<u8>)>; 2] {
    let views = common::views(scenario, |_, _, _| {});
    [0, 1].map(|seat| {
        let mut counts: Vec<_> = (views.iter())
            .map(|seats| (seats[seat].stack.len(), exhausts_left(&seats[seat], name)))
            .collect();
        counts.dedup();
        counts
    })
}

/// The number falls as an exhaust ability is put on the stack, or as a mana ability makes its
/// mana, and no number is left once every ability is used.
#[test]
fn both_seats_see_unused_exhaust_abilities_run_out() {
    const LOOT: &str = names::LOOT_THE_PATHFINDER;
    const ENGINEER: &str = names::SKYSTREAK_ENGINEER;
    // Shock keeps its owner's priority open while the ability is on the stack.
    const DRAW: Scenario = Scenario::new("Loot exhausts to draw three")
        .hand(P0, &[names::SHOCK])
        .battlefield(P0, &[LOOT, names::ISLAND, names::MOUNTAIN])
        .library(P0, &[names::ISLAND; 5])
        .actions(&[ME.activates(LOOT, 1), stack(1)]);
    const MANA: Scenario = Scenario::new("Loot exhausts for mana")
        .battlefield(P0, &[LOOT, names::FOREST])
        .actions(&[
            ME.activates(LOOT, 0),
            ME.chooses_color(vellum_engine::card::Colors::RED),
        ]);
    const ONLY: Scenario = Scenario::new("an exhaust ability with no other beside it")
        .hand(P0, &[names::SHOCK])
        .battlefield(
            P0,
            &[
                ENGINEER,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::MOUNTAIN,
            ],
        )
        .actions(&[ME.activates(ENGINEER, 0), stack(1), Resolve]);
    for (scenario, name, seen) in [
        (&DRAW, LOOT, &[(0, Some(3)), (1, Some(2))][..]),
        (&MANA, LOOT, &[(0, Some(3)), (0, Some(2))]),
        (&ONLY, ENGINEER, &[(0, Some(1)), (1, None), (0, None)]),
    ] {
        for counts in exhaust_counts(scenario, name) {
            assert_eq!(counts, seen, "{}", scenario.name);
        }
    }
}

/// While an opponent still pays for an exhaust ability by tapping permanents, the ability is
/// not on the viewer's stack yet, and it still counts as unused.
#[test]
fn an_exhaust_ability_being_paid_for_counts_as_unused_to_the_opponent() {
    use vellum_engine::card::Purpose;
    use vellum_session::protocol::{
        Moment, hold_back_activation_being_paid, keep_exhaust_unused, player_view,
    };

    const VEHICLE: &str = names::INVASION_SUBMERSIBLE;
    const BEND: Scenario = Scenario::new("waterbend for an exhaust ability")
        .battlefield(
            P0,
            &[
                VEHICLE,
                Prop::Vanilla,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .actions(&[
            ME.activates(VEHICLE, 1),
            ME.chooses(DecisionKind::ManaPayment, Prop::Vanilla),
        ]);
    let (table, _) = vellum_scenario::position(&vellum_cards::CARDS, &BEND).unwrap();
    let mut paying = 0;
    vellum_scenario::visit(&vellum_cards::CARDS, &BEND, |_, state, decision| {
        if decision.prompt.purpose != Purpose::Waterbend {
            return;
        }
        paying += 1;
        let seen = [P0, P1].map(|viewer| {
            let mut view = player_view(
                &table,
                vellum_engine::Observation::new(state, viewer),
                Moment::Playing,
                vellum_session::StopsSetting::SMART,
                &[],
            );
            let source = hold_back_activation_being_paid(&mut view, &table, state);
            keep_exhaust_unused(&mut view, source);
            (view.stack.len(), exhausts_left(&view, VEHICLE))
        });
        assert_eq!(seen, [(1, None), (0, Some(1))]);
    })
    .unwrap();
    assert!(paying > 0, "the payment was asked for");
}
