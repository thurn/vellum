//! What the views' events say of an ability put on the stack, for the game log: its source,
//! its loyalty cost and its targets, as the stack showed them when it was activated
//! ([CR 602.2b](https://yawgatog.com/resources/magic-rules/#R6022b)): "The remainder of the
//! process for activating an ability is identical to the process for casting a spell listed in
//! rules 601.2b-i." It may have resolved by the time a view shows.

use crate::common::fixtures::{
    CREW_RECONFIGURED_VEHICLE, JACE_MILLS_THEN_DRAWS, OUST, STAFF, TEFERI_RETURNS_ARTIFACT,
};
use vellum_cards::{CARDS, names, props};
use vellum_engine::{
    Choice, DecisionKind, Observation, Opt, Replay, Scratch, Seat, Step, apply, next,
};
use vellum_scenario::Action;
use vellum_scenario::prelude::{ME, P0, P1, Resolve, Scenario};
use vellum_session::StopsSetting;
use vellum_session::protocol::ObjectId;
use vellum_session::protocol::{GameEvent, Moment, Side, StackItem, TargetRef, player_view_said};

/// The events of the scenario as its first `actions` actions play out, and
/// the decisions with one answer after them, as `viewer` is told them; and the slot of each
/// card on the battlefield then, by name.
fn events(
    scenario: &vellum_scenario::Scenario,
    actions: usize,
    viewer: Seat,
) -> (Vec<GameEvent>, impl Fn(&str) -> ObjectId) {
    let (t, mut s) = vellum_scenario::position(&CARDS, scenario).unwrap_or_else(|e| panic!("{e}"));
    let mut x = Scratch::recording();
    let decide = |s: &mut vellum_engine::State, x: &mut Scratch| match next(s, &t, x, &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(o) => panic!("the game ended: {o:?}"),
    };
    for action in &scenario.actions[..actions] {
        if matches!(action, Action::Assert { .. }) {
            continue;
        }
        if matches!(action, Action::Resolve) {
            let mut d = decide(&mut s, &mut x);
            // The spell may have resolved already, where no one had anything but a pass.
            let Some(&top) = s.stack().last() else {
                continue;
            };
            // A spell that asks a question as it resolves (Crystal Spray's words) stops
            // here, for the next action to answer.
            while s.stack().last() == Some(&top) && d.kind == DecisionKind::Priority {
                assert_eq!(d.candidates.option(Choice(0)), Some(Opt::Pass));
                apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
                d = decide(&mut s, &mut x);
            }
            continue;
        }
        loop {
            let d = decide(&mut s, &mut x);
            if let Some(c) = vellum_scenario::answer(&t, &s, &d, action) {
                apply(&mut s, &t, &mut x, &mut Replay, c);
                break;
            }
            assert_eq!(d.len(), 1, "{}", vellum_scenario::describe(&t, &s, &d));
            apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
        }
    }
    loop {
        let d = decide(&mut s, &mut x);
        if d.len() != 1 || d.kind == DecisionKind::Priority {
            break;
        }
        apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
    }
    // What the engine said of each event as it happened, as the game session follows it.
    let tagged: Vec<_> = (x.events.events().iter().zip(x.events.tags()))
        .map(|(event, tag)| vellum_engine::event::Tagged {
            event: *event,
            tag: *tag,
        })
        .collect();
    let said = vellum_session::script::Names::default().follow(&t, &tagged);
    let view = player_view_said(
        &t,
        Observation::new(&s, viewer),
        Moment::Thinking {
            resolving: None,
            decision: None,
        },
        StopsSetting::SMART,
        x.events.events(),
        &said,
    );
    let slots: Vec<(String, ObjectId)> = view
        .objects
        .iter()
        .filter_map(|o| Some((o.name.clone()?, o.slot)))
        .collect();
    let slot = move |name: &str| {
        slots
            .iter()
            .find(|(n, _)| n == name)
            .unwrap_or_else(|| panic!("{name} is seen"))
            .1
    };
    (view.events, slot)
}

/// The abilities among `events`, with their loyalty costs.
fn abilities(events: &[GameEvent]) -> Vec<(&StackItem, Option<i8>)> {
    events
        .iter()
        .filter_map(|e| match e {
            GameEvent::Ability { item, loyalty } => Some((item, *loyalty)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_loyalty_activation_names_its_source_cost_and_target_player() {
    // Jace's +1 targeting P1, as P1 sees it.
    let (events, slot) = events(JACE_MILLS_THEN_DRAWS, 2, Seat::new(1));
    let jace = slot(names::JACE_WIELDER_OF_MYSTERIES);
    let seen = abilities(&events);
    let [(item, loyalty)] = seen.as_slice() else {
        panic!("one ability: {events:?}");
    };
    assert_eq!(*loyalty, Some(1));
    let StackItem::Ability {
        source,
        name,
        triggered,
        text,
        controller,
        targets,
        ..
    } = item
    else {
        panic!("an ability: {item:?}");
    };
    assert_eq!(*source, Some(jace));
    assert_eq!(name, names::JACE_WIELDER_OF_MYSTERIES);
    assert!(!triggered);
    // Jace prints the ability, so the UI lights its paragraph and needs no text.
    assert_eq!(text, &None);
    assert_eq!(*controller, Side::OPPONENT);
    assert_eq!(targets, &[TargetRef::Player { player: Side::YOU }]);
    // The loyalty counter paid comes before it, for the log to fold into its line.
    let at = events
        .iter()
        .position(|e| matches!(e, GameEvent::Ability { .. }))
        .expect("the ability");
    assert!(
        events[..at].iter().any(|e| matches!(
            e,
            GameEvent::CountersAdded { slot, amount: 1, .. } if *slot == jace
        )),
        "{events:?}"
    );
}

#[test]
fn both_seats_see_the_damage_text_of_each_reflexive_trigger() {
    use vellum_scenario::prelude::{CounterKind, Permanent, THEM};

    const DOUBLED: Scenario = Scenario::new("Both of Ajani’s damage triggers are on the stack")
        .battlefield(P0, &[names::SNEAK_ATTACK, names::DOUBLING_SEASON])
        .permanents(
            P0,
            &[Permanent::new(names::AJANI_NACATL_PARIAH)
                .transformed()
                .counters(CounterKind::Loyalty, 3)],
        )
        .actions(&[
            ME.activates("Ajani, Nacatl Avenger", 1),
            Resolve,
            ME.targets_player(THEM),
            ME.targets_player(THEM),
        ]);
    for viewer in [P0, P1] {
        let (events, _) = events(&DOUBLED, DOUBLED.actions.len(), viewer);
        let mut triggers = 0;
        for (item, _) in abilities(&events) {
            if let StackItem::Ability {
                triggered: true,
                text,
                ..
            } = item
            {
                let rules = text.as_deref().expect("the trigger needs its own text");
                assert!(
                    rules.contains("damage") && rules.contains("any target"),
                    "{rules}"
                );
                triggers += 1;
            }
        }
        assert_eq!(triggers, 2);
    }
}

#[test]
fn a_targeted_ability_names_its_source_cost_and_target_object() {
    // Teferi's −3 targeting P1's Staff, as P0 sees it.
    let (events, slot) = events(TEFERI_RETURNS_ARTIFACT, 2, Seat::new(0));
    let teferi = slot(names::TEFERI_TIME_RAVELER);
    let seen = abilities(&events);
    let [(item, loyalty)] = seen.as_slice() else {
        panic!("one ability: {events:?}");
    };
    assert_eq!(*loyalty, Some(-3));
    let StackItem::Ability {
        source,
        controller,
        targets,
        ..
    } = item
    else {
        panic!("an ability: {item:?}");
    };
    assert_eq!(*source, Some(teferi));
    assert_eq!(*controller, Side::YOU);
    let [TargetRef::Object { .. }] = targets.as_slice() else {
        panic!("one object targeted: {targets:?}");
    };
}

#[test]
fn a_cast_names_its_spell_and_targets_as_the_stack_showed_them() {
    // Oust aimed at P1's creature, as P1 sees it: a spell that resolves unanswered is gone from
    // the stack by the next view, which shows its cast from the event alone.
    let (events, slot) = events(OUST, 1, Seat::new(1));
    let oust = slot(names::OUST);
    let creature = slot(props::FLIER.card);
    let casts: Vec<_> = events
        .iter()
        .filter_map(|e| match e {
            GameEvent::Cast {
                slot,
                controller,
                item,
            } => Some((*slot, *controller, item)),
            _ => None,
        })
        .collect();
    let [(spell, controller, item)] = casts.as_slice() else {
        panic!("one cast: {events:?}");
    };
    assert_eq!((*spell, *controller), (oust, Side::OPPONENT));
    let StackItem::Spell { slot, targets, .. } = item else {
        panic!("a spell: {item:?}");
    };
    assert_eq!(*slot, oust);
    assert_eq!(targets, &[TargetRef::Object { slot: creature }]);
}

#[test]
fn an_unanswered_nontargeted_trigger_is_announced() {
    let (events, slot) = events(STAFF, 4, Seat::new(1));
    let staff = slot(names::STAFF_OF_THE_STORYTELLER);
    assert_eq!(
        abilities(&events)
            .iter()
            .filter(|(item, _)| matches!(
                item,
                StackItem::Ability {
                    source: Some(source),
                    name,
                    triggered: true,
                    nth: 1,
                    controller: Side::OPPONENT,
                    targets,
                    ..
                } if *source == staff && name == names::STAFF_OF_THE_STORYTELLER && targets.is_empty()
            ))
            .count(),
        1,
        "{events:?}"
    );
}

#[test]
fn both_seats_see_the_outlast_keyword_and_cost_while_the_opponent_can_respond() {
    const ENVOY: &str = names::ENVOY_OF_THE_ANCESTORS;
    const OUTLAST: Scenario = Scenario::new("Envoy of the Ancestors activates outlast")
        .battlefield(P0, &[ENVOY, names::PLAINS])
        .battlefield(P1, &[names::ISLAND])
        .hand(P1, &[names::STIFLE])
        .actions(&[ME.activates(ENVOY, 0), Resolve]);

    let views = crate::common::views(&OUTLAST, |_, _, _| {});
    let response = views
        .iter()
        .find(|pair| !pair[1].stack.is_empty())
        .expect("the opponent can respond to outlast");
    for view in response {
        let [StackItem::Ability { name, text, .. }] = view.stack.as_slice() else {
            panic!("expected one activated ability, got {:?}", view.stack);
        };
        assert_eq!(name, ENVOY);
        assert_eq!(text.as_deref(), Some("Outlast {W}"));
    }
}

#[test]
fn a_granted_ability_carries_its_rules_text() {
    // Swift Reconfiguration grants crew 5 to the permanent it enchants, whose printed text
    // has no paragraph for it, so the stack item says the ability in words.
    let (events, slot) = events(CREW_RECONFIGURED_VEHICLE, 5, Seat::new(0));
    let seen = abilities(&events);
    let [(item, _)] = seen.as_slice() else {
        panic!("one ability: {events:?}");
    };
    let StackItem::Ability {
        source,
        name,
        granted,
        crew,
        text,
        ..
    } = item
    else {
        panic!("an ability: {item:?}");
    };
    assert_eq!(*source, Some(slot(props::VANILLA.card)));
    assert_eq!(name, props::VANILLA.card);
    assert!(granted);
    assert_eq!(*crew, Some(5));
    assert_eq!(text.as_deref(), Some("Crew 5"));
}

/// Crystal Spray changes "Island" to "Plains" on Dandân, whose controller has only Islands, so
/// its sacrifice trigger goes on the stack and resolves ([CR 612.1]: "Some continuous effects
/// change an object's text"). The ability reads its text through its source's words as they
/// were when it triggered ([CR 113.7a]), and the log and the trigger's popup say it so, after
/// the trigger has resolved and Dandân has left the battlefield.
///
/// [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121
/// [CR 113.7a]: https://yawgatog.com/resources/magic-rules/#R1137a
const SPRAYED_DANDAN: &Scenario = &Scenario::new("Crystal Spray makes Dandân need Plains")
    .battlefield(
        P0,
        &[names::DANDAN, names::ISLAND, names::ISLAND, names::ISLAND],
    )
    .hand(P0, &[names::CRYSTAL_SPRAY])
    .library(P0, &[names::ISLAND, names::ISLAND])
    .library(P1, &[names::ISLAND, names::ISLAND])
    .actions(&[
        ME.casts(names::CRYSTAL_SPRAY),
        ME.targets(names::DANDAN),
        Resolve,
        ME.chooses_word(vellum_card::TextWord::LandType(
            vellum_engine::card::Subtype::Island,
        )),
        ME.chooses_word(vellum_card::TextWord::LandType(
            vellum_engine::card::Subtype::Plains,
        )),
        Resolve,
        Resolve,
    ]);

/// The text of the one Dandân trigger among `events`.
fn dandan_trigger_text(events: &[GameEvent]) -> Option<String> {
    let seen = abilities(events);
    let texts: Vec<_> = seen
        .iter()
        .filter_map(|(item, _)| match item {
            StackItem::Ability {
                name,
                triggered: true,
                text,
                ..
            } if name == names::DANDAN => Some(text.clone()),
            _ => None,
        })
        .collect();
    let [text] = texts.as_slice() else {
        panic!("one Dandân trigger: {events:?}");
    };
    text.clone()
}

#[test]
fn a_triggers_text_follows_a_land_word_change_on_the_stack() {
    let (events, _) = events(SPRAYED_DANDAN, 6, Seat::new(0));
    assert_eq!(
        dandan_trigger_text(&events).as_deref(),
        Some("When you control no Plains, sacrifice this creature."),
    );
}

#[test]
fn a_triggers_text_follows_a_land_word_change_after_it_resolves() {
    let (events, _) = events(SPRAYED_DANDAN, 7, Seat::new(0));
    assert_eq!(
        dandan_trigger_text(&events).as_deref(),
        Some("When you control no Plains, sacrifice this creature."),
    );
}

/// Magical Hack changes "Island" to "Swamp" in both of Dandân's abilities, and the card's
/// rules text says so, its attack restriction included ([CR 612.1]: "Some continuous effects
/// change an object's text").
///
/// [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121
#[test]
fn a_cards_text_follows_a_land_word_change() {
    const HACKED_DANDAN: &Scenario = &Scenario::new("Magical Hack makes Dandân need Swamps")
        .battlefield(
            P0,
            &[
                names::DANDAN,
                names::SWAMP,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[names::MAGICAL_HACK])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(names::MAGICAL_HACK),
            ME.targets(names::DANDAN),
            Resolve,
            ME.chooses_word(vellum_card::TextWord::LandType(
                vellum_engine::card::Subtype::Island,
            )),
            ME.chooses_word(vellum_card::TextWord::LandType(
                vellum_engine::card::Subtype::Swamp,
            )),
            Resolve,
        ]);
    let (t, mut s) =
        vellum_scenario::position(&CARDS, HACKED_DANDAN).unwrap_or_else(|e| panic!("{e}"));
    let mut x = Scratch::recording();
    for action in HACKED_DANDAN.actions {
        loop {
            let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
                panic!("the game ended");
            };
            if matches!(action, Action::Resolve) {
                // Pass until the spell resolves or asks a question of its own.
                if s.stack().is_empty() || d.kind != DecisionKind::Priority {
                    break;
                }
                assert_eq!(d.candidates.option(Choice(0)), Some(Opt::Pass));
                apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
                continue;
            }
            if let Some(c) = vellum_scenario::answer(&t, &s, &d, action) {
                apply(&mut s, &t, &mut x, &mut Replay, c);
                break;
            }
            apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
        }
    }
    let view = player_view_said(
        &t,
        Observation::new(&s, Seat::new(0)),
        Moment::Thinking {
            resolving: None,
            decision: None,
        },
        StopsSetting::SMART,
        &[],
        &[],
    );
    let dandan = view
        .objects
        .iter()
        .find(|o| o.name.as_deref() == Some(names::DANDAN))
        .expect("Dandân is seen");
    assert_eq!(
        dandan.text.as_deref(),
        Some(
            "This creature can't attack unless defending player controls a Swamp.\n\
             When you control no Swamps, sacrifice this creature."
        ),
    );
}

/// No player can respond after the mode is chosen. The next view already has both
/// spells in graveyards, but the stack must show what the caster chose until then.
#[test]
fn announced_modes_survive_a_cast_and_resolution_in_one_view() {
    use vellum_cards::props::Prop;
    use vellum_scenario::prelude::{Pick, THEM, TurnStep, advance_to};
    use vellum_session::protocol::ZoneName;

    const COUNTER: Scenario = Scenario::new("Both players see the counter mode before resolution")
        .hand(P0, &[names::WARPING_WAIL])
        .battlefield(
            P0,
            &[names::STRIP_MINE, names::STRIP_MINE, Prop::GreenCreature],
        )
        .hand(P1, &[Prop::Sorcery])
        .battlefield(P1, &[names::PLAINS])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(Prop::Sorcery),
            ME.casts(names::WARPING_WAIL),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            advance_to(2, TurnStep::BeginningOfCombat),
        ]);
    let views = crate::common::views(&COUNTER, |_, _, _| {});
    for seat in 0..2 {
        let spell = views
            .iter()
            .filter_map(|pair| pair[seat].script.as_ref())
            .flat_map(|script| script.beats.iter().flatten())
            .filter_map(|step| step.act.object())
            .find(|object| {
                object.zone == ZoneName::Stack
                    && object.name.as_deref() == Some(names::WARPING_WAIL)
                    && object.text.is_some()
            })
            .expect("the stack shows the announced mode");
        assert_eq!(
            spell.text.as_deref(),
            Some("Choose one —\n• Counter target sorcery spell.")
        );
    }
}

/// Shocker, Unshakable's enters trigger is printed after a flavor word: "Vibro-Shock Gauntlets
/// — When Shocker enters, he deals 2 damage ...".
const SHOCKER_ENTERS: &Scenario = &Scenario::new("Shocker, Unshakable enters")
    .battlefield(P0, &[names::MOUNTAIN; 6])
    .battlefield(P1, &[props::VANILLA.card])
    .hand(P0, &[names::SHOCKER_UNSHAKABLE])
    .actions(&[
        ME.casts(names::SHOCKER_UNSHAKABLE),
        Resolve,
        ME.targets(props::VANILLA.card),
    ]);

#[test]
fn a_trigger_after_a_flavor_word_is_said_by_its_printed_paragraph() {
    for viewer in [Seat::P0, Seat::P1] {
        let (events, _) = events(SHOCKER_ENTERS, 3, viewer);
        let seen = abilities(&events);
        let [(item, _)] = seen.as_slice() else {
            panic!("one ability: {events:?}");
        };
        let StackItem::Ability {
            triggered,
            nth,
            text,
            ..
        } = item
        else {
            panic!("an ability: {item:?}");
        };
        // No text of its own: the client finds the first triggered paragraph the card prints.
        assert_eq!((*triggered, *nth, text.as_deref()), (true, 0, None));
    }
}

/// The reminder card puts combat damage first and combines the two ventures. Both seats
/// should see the actual trigger, even when it resolves between decisions.
#[test]
fn both_seats_distinguish_the_three_initiative_triggers() {
    use vellum_cards::props::Prop;
    use vellum_scenario::prelude::{Pick, THEM, TurnStep, advance_to};
    use vellum_session::protocol::PlayerDesignation;

    const ADVENTURER: &str = names::CAVES_OF_CHAOS_ADVENTURER;
    const START: Scenario = Scenario::new("the first player takes the initiative")
        .hand(P0, &[ADVENTURER])
        .battlefield(P0, &[names::MOUNTAIN; 4])
        .library(P0, &[names::FOREST, names::ISLAND])
        .library(P1, &[names::ISLAND, names::FOREST, names::ISLAND]);
    const COMBAT: Scenario = START.battlefield(P1, &[Prop::Vanilla]).actions(&[
        ME.casts(ADVENTURER),
        Resolve,
        Resolve,
        Resolve,
        Resolve,
        ME.picks_up_to(names::FOREST),
        advance_to(2, TurnStep::BeginningOfCombat),
        THEM.passes(),
        THEM.attacks_with(Prop::Vanilla),
        ME.answers(DecisionKind::Blocker, Pick::Done),
        advance_to(2, TurnStep::CombatDamage),
        Resolve,
    ]);
    const UPKEEP: Scenario = START.actions(&[
        ME.casts(ADVENTURER),
        Resolve,
        Resolve,
        Resolve,
        Resolve,
        ME.picks_up_to(names::FOREST),
        advance_to(3, TurnStep::Upkeep),
        Resolve,
    ]);
    for (case, event, effect) in [
        (&COMBAT, "combat damage", "takes the initiative"),
        (&UPKEEP, "upkeep", "into Undercity"),
    ] {
        let views = crate::common::views(case, |_, _, _| {});
        for seat in [0, 1] {
            let texts: Vec<_> = views
                .iter()
                .flat_map(|pair| &pair[seat].events)
                .filter_map(|event| match event {
                    GameEvent::Ability {
                        item: StackItem::Ability { name, text, .. },
                        ..
                    } if name == PlayerDesignation::Initiative.title() => text.as_deref(),
                    _ => None,
                })
                .collect();
            for (cause, result) in [("takes the initiative", "into Undercity"), (event, effect)] {
                assert!(
                    texts
                        .iter()
                        .any(|text| text.contains(cause) && text.contains(result)),
                    "seat {seat} should see {cause} and {result} in one trigger: {texts:?}"
                );
            }
        }
    }
}
