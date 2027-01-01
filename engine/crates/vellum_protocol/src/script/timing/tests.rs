//! The cases of the timing rules on hand-built steps: which case each act is of, and what a
//! case is made of where a reader looks. The rules that change a step's timing from its
//! case's values are in `rules.rs`.

use std::collections::BTreeSet;

use super::conventions::DATA;
use super::{BLOCKER_CHANGES_ATTACKER, case_of, effects_of, time_script, timing_of};
use crate::protocol::{
    CardHandling, Counter, CounterAction, Mana, ObjectId, ObjectRecord, ObjectView, PaidCost, Side,
    StackItem, Step as TurnStep, TargetRef, Why, ZoneName,
};
use crate::script::{
    Act, AffectTone, Arrow, Entry, Fact, Mark, Notice, Script, Span, Step, Stream, Subject, Table,
    Tally,
};

pub(super) fn card(slot: u16, zone: ZoneName, controller: Side) -> ObjectView {
    ObjectView::card(ObjectId(slot), "Card", zone, controller, controller)
}

pub(super) fn object(slot: u16) -> Subject {
    Subject::Object {
        slot: ObjectId(slot),
    }
}

pub(super) fn player(player: Side) -> Subject {
    Subject::Player { player }
}

pub(super) fn fly(from: ZoneName, why: Why, object: ObjectView) -> Act {
    Act::Fly {
        from,
        why,
        object,
        at: None,
        item: None,
        origin: None,
    }
}

pub(super) fn vanish(subject: Subject, why: Why, object: Option<ObjectView>) -> Act {
    Act::Vanish {
        subject,
        from: ZoneName::Battlefield,
        why,
        object,
        at: None,
    }
}

fn ability(triggered: bool) -> StackItem {
    StackItem::Ability {
        door: None,
        source: Some(ObjectId(1)),
        ability: 0,
        granted: false,
        name: "Ability".to_owned(),
        triggered,
        taps_to_pay: None,
        chapter: None,
        chapters: None,
        crew: None,
        station: false,
        speed: None,
        party: None,
        related_object: None,
        cycling: false,
        firebending: false,
        nth: 0,
        text: None,
        title: None,
        controller: Side::YOU,
        targets: Vec::new(),
        x: Some(0),
        count: 1,
    }
}

pub(super) fn point(span: Span, arrow: Arrow, to: Subject) -> Act {
    Act::Point {
        span,
        arrow,
        from: object(1),
        to,
        lane: 0,
    }
}

pub(super) fn mark(span: Span, mark: Mark) -> Act {
    Act::Mark {
        span,
        mark,
        on: object(1),
    }
}

/// The data's case names of every verb, as `verb/case`.
fn data_cases() -> BTreeSet<String> {
    let data: serde_json::Value = serde_json::from_str(DATA).unwrap();
    let mut cases = BTreeSet::new();
    for verb in data["verbs"].as_array().unwrap() {
        let name = verb["name"].as_str().unwrap();
        for case in verb["cases"].as_object().into_iter().flat_map(|c| c.keys()) {
            cases.insert(format!("{name}/{case}"));
        }
    }
    cases
}

#[test]
fn escape_case_requires_a_graveyard_cast_with_escape_paid() {
    let table = Table::empty(20);
    let mut act = fly(
        ZoneName::Graveyard,
        Why::Cast,
        card(1, ZoneName::Stack, Side::YOU),
    );
    let Act::Fly { ref mut item, .. } = act else {
        unreachable!()
    };
    *item = Some(StackItem::Spell {
        slot: ObjectId(1),
        targets: vec![],
        x: Some(0),
        paid: vec![PaidCost::Escape],
        taps_to_pay: None,
        count: 1,
    });
    assert_eq!(case_of(&act, &table, &[&act]), Some("escape"));
    let Act::Fly { ref mut item, .. } = act else {
        unreachable!()
    };
    *item = Some(StackItem::spell(ObjectId(1)));
    assert_eq!(case_of(&act, &table, &[&act]), None);
}

// The motion checks follow the card to the hand, but cannot tell whether the spell
// paid for the web effect that accompanies the same flight for web-slinging.
fn assert_plain_return(cost: PaidCost, owner: Side) {
    let mut table = Table::empty(20);
    let mut item = StackItem::spell(ObjectId(2));
    let StackItem::Spell { paid, .. } = &mut item else {
        unreachable!()
    };
    paid.push(cost);
    table.stack.push(Entry { item, id: None });
    let act = fly(
        ZoneName::Battlefield,
        Why::Effect,
        card(1, ZoneName::Hand, owner),
    );
    assert_eq!(case_of(&act, &table, &[&act]), None);
}

#[test]
fn a_beam_me_up_return_flies_without_a_web() {
    assert_plain_return(PaidCost::BeamMeUp, Side::OPPONENT);
}

#[test]
fn a_sneak_return_flies_without_a_web() {
    assert_plain_return(PaidCost::Sneak, Side::YOU);
}

mod examples;

/// Each flight must see the previous flight's result. The same Equipment
/// returns from the graveyard, attaches, moves to another creature and falls off.
fn attachment_flights(found: &mut BTreeSet<String>) {
    use crate::protocol::CardType;
    let mut table = Table::empty(20);
    let mut equipment = card(1, ZoneName::Graveyard, Side::YOU);
    equipment.types.push(CardType::Artifact);
    table
        .apply(&Act::Set {
            fact: Fact::Object {
                object: equipment.clone(),
            },
        })
        .unwrap();
    for slot in [2, 3] {
        let mut creature = card(slot, ZoneName::Battlefield, Side::YOU);
        creature.types.push(CardType::Creature);
        table
            .apply(&Act::Set {
                fact: Fact::Object { object: creature },
            })
            .unwrap();
    }
    let mut flight = |host| {
        let from = equipment.zone;
        equipment.zone = ZoneName::Battlefield;
        equipment.attached_to = host;
        fly(from, Why::Effect, equipment.clone())
    };
    record_sequence(
        found,
        &table,
        [
            ("graveyard to battlefield", flight(None)),
            ("attachment joins host", flight(Some(ObjectId(2)))),
            ("attachment changes host", flight(Some(ObjectId(3)))),
            ("attachment returns to row", flight(None)),
        ],
    );
}

/// Earthbend puts its counters on the land where it lies, and the update that follows moves the
/// land, now a creature with earthbend's badge, to the creatures' row.
fn earthbend(found: &mut BTreeSet<String>) {
    use crate::protocol::{CardType, CounterView, DesignationView};
    let mut table = Table::empty(20);
    let mut land = card(1, ZoneName::Battlefield, Side::YOU);
    land.types.push(CardType::Land);
    table
        .apply(&Act::Set {
            fact: Fact::Object {
                object: land.clone(),
            },
        })
        .unwrap();
    land.counters.push(CounterView {
        kind: Counter::PlusOne,
        count: 4,
    });
    let put = Act::Count {
        tally: Tally::Counters {
            counter: Counter::PlusOne,
            object: land.clone(),
            action: CounterAction::Earthbend,
        },
    };
    land.types.push(CardType::Creature);
    land.designations.push(DesignationView::Earthbent);
    let rises = Act::Count {
        tally: Tally::Stats { object: land },
    };
    record_sequence(
        found,
        &table,
        [("earthbend", put), ("earthbent land rises", rises)],
    );
}

/// A crew ability must leave the stack while its source is still in play.
/// The following update moves the Vehicle to the creature row.
fn crew_resolution(found: &mut BTreeSet<String>) {
    use crate::protocol::CardType;
    let mut table = Table::empty(20);
    let mut vehicle = card(1, ZoneName::Battlefield, Side::YOU);
    vehicle.types.push(CardType::Artifact);
    table
        .apply(&Act::Set {
            fact: Fact::Object {
                object: vehicle.clone(),
            },
        })
        .unwrap();
    let mut item = ability(false);
    let StackItem::Ability { crew, .. } = &mut item else {
        unreachable!()
    };
    *crew = Some(2);
    table.stack.push(Entry { item, id: Some(7) });
    vehicle.types.push(CardType::Creature);
    record_sequence(
        found,
        &table,
        [
            (
                "crew resolves",
                Act::Vanish {
                    subject: Subject::Ability { id: 7 },
                    from: ZoneName::Stack,
                    why: Why::Resolve,
                    object: None,
                    at: None,
                },
            ),
            (
                "creature row changes",
                Act::Count {
                    tally: Tally::Stats { object: vehicle },
                },
            ),
        ],
    );
}

/// An ability with a waterbend cost leaves the stack as a wave.
fn waterbend_resolution(found: &mut BTreeSet<String>) {
    let mut table = Table::empty(20);
    let mut item = ability(false);
    let StackItem::Ability { taps_to_pay, .. } = &mut item else {
        unreachable!()
    };
    *taps_to_pay = Some(true);
    table.stack.push(Entry { item, id: Some(7) });
    let leaves = |why| Act::Vanish {
        subject: Subject::Ability { id: 7 },
        from: ZoneName::Stack,
        why,
        object: None,
        at: None,
    };
    let names = |act: &Act| -> Vec<String> {
        (effects_of(act, &table, None).into_iter())
            .map(|effect| effect.name)
            .collect()
    };
    assert_eq!(names(&leaves(Why::Resolve)), ["water-wave"]);
    assert!(!names(&leaves(Why::Counter)).contains(&"water-wave".to_owned()));
    record_sequence(
        found,
        &table,
        [("waterbend resolves", leaves(Why::Resolve))],
    );
}

/// A spell with a waterbend cost leaves the same wave where it stood, besides what its card does
/// as it goes: a permanent spell on its way to the battlefield, and an instant or sorcery.
#[test]
fn a_waterbent_spell_leaves_a_wave_as_it_resolves() {
    let spell = object(1);
    let names = |act: &Act, taps_to_pay| -> Vec<String> {
        let mut table = Table::empty(20);
        table.stack.push(Entry {
            item: StackItem::Spell {
                slot: ObjectId(1),
                targets: Vec::new(),
                x: Some(0),
                paid: Vec::new(),
                taps_to_pay,
                count: 1,
            },
            id: None,
        });
        (effects_of(act, &table, None).into_iter())
            .map(|effect| effect.name)
            .collect()
    };
    let leaves = |why| Act::Vanish {
        subject: spell,
        from: ZoneName::Stack,
        why,
        object: None,
        at: None,
    };
    let landed = card(1, ZoneName::Battlefield, Side::YOU);
    let lands = fly(ZoneName::Stack, Why::Resolve, landed);
    let wave = "water-wave".to_owned();
    for act in [leaves(Why::Resolve), lands] {
        let mut with_wave = names(&act, None);
        assert!(!with_wave.contains(&wave));
        with_wave.push(wave.clone());
        assert_eq!(names(&act, Some(true)), with_wave);
    }
    assert!(!names(&leaves(Why::Counter), Some(true)).contains(&wave));
}

/// A station ability lights its source as it leaves it, and as it puts counters on it. Counters
/// from anything else have their own effect.
fn station_steps(found: &mut BTreeSet<String>) {
    let mut table = Table::empty(20);
    let ship = card(1, ZoneName::Battlefield, Side::YOU);
    table.objects.insert(ship.slot, ship.clone());
    let mut item = ability(false);
    let StackItem::Ability {
        station, source, ..
    } = &mut item
    else {
        unreachable!()
    };
    *station = true;
    *source = Some(ship.slot);
    let emerges = Act::Emerge {
        id: 7,
        item,
        at: None,
    };
    let counts = |action| {
        let mut object = ship.clone();
        object.counters.push(crate::protocol::CounterView {
            kind: Counter::Charge,
            count: 3,
        });
        Act::Count {
            tally: Tally::Counters {
                counter: Counter::Charge,
                object,
                action,
            },
        }
    };
    let on = |act: &Act| -> Vec<(String, Option<Subject>)> {
        (effects_of(act, &table, None).into_iter())
            .map(|effect| (effect.name, effect.on))
            .collect()
    };
    assert_eq!(
        on(&emerges),
        [("station-unfold".to_owned(), Some(object(1)))]
    );
    let filled = counts(CounterAction::Station);
    assert_eq!(on(&filled), [("station-fill".to_owned(), None)]);
    let plain = on(&counts(CounterAction::Plain));
    assert_eq!(plain, [("counter-add".to_owned(), None)]);
    record_sequence(found, &table, [("station activated", emerges)]);
    record_sequence(found, &table, [("station", filled)]);
}

/// Two blockers exchange the attackers they were blocking.
pub(super) fn reassigned_blockers() -> (Table, Act, Act) {
    use crate::protocol::Combat;

    let blocking = |slot: u16, target| {
        let mut object = card(slot, ZoneName::Battlefield, Side::YOU);
        object.combat = Some(Combat::Blocking {
            attacker: Some(ObjectId(target)),
            additional: Vec::new(),
        });
        object
    };
    let mut table = Table::empty(20);
    for blocker in [blocking(1, 3), blocking(2, 4)] {
        table.objects.insert(blocker.slot, blocker);
    }
    let set = |object| Act::Set {
        fact: Fact::Object { object },
    };
    let first = set(blocking(1, 4));
    let second = set(blocking(2, 3));
    (table, first, second)
}

fn record_sequence<const N: usize>(
    found: &mut BTreeSet<String>,
    table: &Table,
    acts: [(&str, Act); N],
) {
    let (expected, beats): (Vec<_>, Vec<_>) = acts
        .into_iter()
        .map(|(name, act)| (name, vec![Step { act, cause: None }]))
        .unzip();
    let script = Script {
        reset: None,
        beats,
        timing: Vec::new(),
    };
    let timings = time_script(&script, table);
    assert_eq!(timings.len(), expected.len());
    for ((beat, name), timing) in script.beats.iter().zip(expected).zip(timings) {
        assert_eq!(timing.case.as_deref(), Some(name), "{beat:?}");
        found.insert(format!("{}/{name}", beat[0].act.verb().name()));
    }
}

/// The tray and sort cases of lift only occur in the web stage's own steps.
/// All other timing cases must come from a concrete act.
#[test]
fn each_case_of_the_data_is_found_on_one_act() {
    let mut found = examples::individual_acts();
    attachment_flights(&mut found);
    crew_resolution(&mut found);
    waterbend_resolution(&mut found);
    station_steps(&mut found);
    earthbend(&mut found);
    let (table, first, _) = reassigned_blockers();
    record_sequence(&mut found, &table, [(BLOCKER_CHANGES_ATTACKER, first)]);
    let wanted: BTreeSet<String> = data_cases()
        .into_iter()
        .filter(|case| case != "lift/tray" && case != "lift/sort")
        .collect();
    assert_eq!(found, wanted);
}

/// The opponent's hand that they consider is held up at once only before the first turn, when
/// it lies under the opening; in a game it lifts at the verb's pace.
#[test]
fn a_hand_lifts_at_once_only_under_the_opening() {
    let look = Act::Lift {
        span: Span::Begin,
        handling: CardHandling::Hand {
            side: Side::OPPONENT,
        },
    };
    let mut table = Table::empty(20);
    assert_eq!(case_of(&look, &table, &[&look]), None);
    table.turn.number = 0;
    assert_eq!(case_of(&look, &table, &[&look]), Some("opening hand"));
}

/// A session's look at the top of a library is no case: it plays with the verb's values.
#[test]
fn a_look_at_a_library_is_no_case_and_lifts_each_card_in_turn() {
    let look = Act::Lift {
        span: Span::Begin,
        handling: CardHandling::Library {
            side: Side::OPPONENT,
            count: Some(3),
            scry: None,
        },
    };
    let table = Table::empty(20);
    assert_eq!(case_of(&look, &table, &[&look]), None);
    let timing = timing_of(&look, &table, None, &[&look]);
    let each = timing.each.unwrap();
    assert!((timing.duration - (each + 2.0 * timing.stagger)).abs() < 1e-9);
}

/// One timing for each step, in playing order, whatever the beats: the second beat's tap is
/// timed as the second step and the third beat's count as the last.
#[test]
fn a_script_of_three_beats_has_one_timing_per_step() {
    let step = |act| Step { act, cause: None };
    let mut lands = card(1, ZoneName::Battlefield, Side::YOU);
    let script = Script {
        reset: None,
        beats: vec![
            vec![step(fly(ZoneName::Hand, Why::Play, lands.clone()))],
            vec![step(Act::Tap {
                object: {
                    lands.tapped = true;
                    lands.clone()
                },
            })],
            vec![
                step(Act::Count {
                    tally: Tally::Life {
                        player: Side::YOU,
                        life: 18,
                    },
                }),
                step(Act::Count {
                    tally: Tally::Life {
                        player: Side::YOU,
                        life: 18,
                    },
                }),
            ],
        ],
        timing: Vec::new(),
    };
    let timings = time_script(&script, &Table::empty(20));
    let cases: Vec<_> = timings.iter().map(|t| t.case.as_deref()).collect();
    // The second count finds the table the first left: the life total no longer changes.
    assert_eq!(
        cases,
        [Some("land played"), Some("tap"), Some("life loss"), None]
    );
}

/// Every shape of step a client makes itself has one timing, and an arrow's says the client
/// names what it waits for.
#[test]
fn own_timings_has_an_entry_for_every_own_step() {
    use super::{OwnStep, own_timings};
    let timings = own_timings();
    let steps: Vec<OwnStep> = timings.entries.iter().map(|entry| entry.step).collect();
    assert_eq!(steps, OwnStep::all());
    for entry in &timings.entries {
        assert!(entry.timing.after.is_empty(), "{entry:?}");
        let begins_arrow = matches!(entry.step, OwnStep::ArrowBegins { .. });
        assert_eq!(entry.after_ends, begins_arrow, "{entry:?}");
    }
    let tray = |sorted| {
        timings
            .entries
            .iter()
            .find(|e| e.step == OwnStep::TrayLifts { sorted })
            .and_then(|e| e.timing.case.clone())
    };
    assert_eq!(tray(false).as_deref(), Some("tray"));
    assert_eq!(tray(true).as_deref(), Some("sort"));
}

/// The cards that stay in a hand regroup in a sixth of a second as a card is drawn into it,
/// whatever the draw's own time; a permanent's row makes room once it has turned, which is
/// `TURNED` of its step in `ui/src/stage/tracks.ts`, where the web stage turns the card; and a
/// strike sends where its creature dashes and where its blow lands.
#[test]
fn a_step_says_when_what_it_makes_room_among_moves_and_a_strike_its_phases() {
    use super::{Phase, Room};
    let table = Table::empty(20);
    let time = |act: &Act| timing_of(act, &table, None, &[act]);

    let draw = fly(
        ZoneName::Library,
        Why::Draw,
        card(1, ZoneName::Hand, Side::YOU),
    );
    assert_eq!(time(&draw).room, Room::For { ms: 250.0 });

    let mut land = card(2, ZoneName::Battlefield, Side::YOU);
    land.tapped = true;
    assert_eq!(
        time(&Act::Tap { object: land }).room,
        Room::From { share: 0.6 }
    );

    let strike = Act::Strike {
        source: ObjectId(3),
        to: player(Side::OPPONENT),
        amount: 2,
        object: None,
    };
    let phase = |name: &str, at| Phase {
        name: name.to_owned(),
        at,
    };
    let timing = time(&strike);
    // It deals 2 and the table shows no power for it: the band of power 2 to 3.
    assert_eq!(timing.phases, [phase("poise", 0.165), phase("hit", 0.301)]);
    assert_eq!(timing.profile, 1);
    assert_eq!(timing.room, Room::Step);

    // What leaves the battlefield for a graveyard touches no hand, and what vanishes from
    // one leaves its room to close once it has gone.
    let dies = vanish(
        object(2),
        Why::Destroy,
        Some(card(2, ZoneName::Graveyard, Side::YOU)),
    );
    assert_eq!(time(&dies).room, Room::Step);
    assert!(time(&draw).phases.is_empty());
}

#[test]
fn affect_cues_choose_a_tone_without_delaying_the_next_step() {
    for (tone, expected) in [
        (AffectTone::Helpful, "choice-helpful"),
        (AffectTone::Harmful, "choice-harmful"),
    ] {
        let act = Act::Affect {
            subject: object(1),
            tone,
        };
        let table = Table::empty(20);
        let timing = timing_of(&act, &table, None, &[]);
        let effects = super::effects_of(&act, &table, None);
        assert!(timing.duration.abs() < f64::EPSILON);
        assert_eq!(effects.len(), 1);
        assert_eq!(effects[0].name, expected);
        assert_eq!(effects[0].duration, Some(750.0));
    }
}

#[test]
fn spell_copy_pulses_original_spell_from_stack_trigger() {
    let mut table = Table::empty(20);
    let source = card(2, ZoneName::Stack, Side::YOU);
    table.objects.insert(source.slot, source);
    table.stack.push(Entry {
        item: StackItem::Spell {
            slot: ObjectId(2),
            targets: vec![],
            x: Some(0),
            paid: vec![],
            taps_to_pay: None,
            count: 1,
        },
        id: None,
    });
    table.stack.push(Entry {
        item: StackItem::Ability {
            door: None,
            source: Some(ObjectId(2)),
            ability: 0,
            granted: false,
            name: "Tendrils of Agony".to_owned(),
            triggered: true,
            taps_to_pay: None,
            chapter: None,
            chapters: None,
            crew: None,
            station: false,
            speed: None,
            party: None,
            related_object: None,
            cycling: false,
            firebending: false,
            nth: 0,
            text: Some("Storm".to_owned()),
            title: None,
            controller: Side::YOU,
            targets: vec![],
            x: Some(0),
            count: 1,
        },
        id: Some(1),
    });

    let copy = Act::Appear {
        from: ZoneName::Nowhere,
        why: Why::Created,
        object: ObjectView::from(ObjectRecord {
            token: true,
            ..card(512, ZoneName::Stack, Side::YOU).into_record()
        }),
        at: None,
        item: Some(StackItem::Spell {
            slot: ObjectId(512),
            targets: vec![],
            x: Some(0),
            paid: vec![],
            taps_to_pay: None,
            count: 1,
        }),
    };

    let from_trigger = time_script(
        &Script {
            beats: vec![vec![Step {
                act: copy.clone(),
                cause: Some(Subject::Ability { id: 1 }),
            }]],
            reset: None,
            timing: vec![],
        },
        &table,
    );
    assert_eq!(from_trigger[0].case.as_deref(), Some("spell copy"));
    assert_eq!(from_trigger[0].effects.len(), 1);
    assert_eq!(from_trigger[0].effects[0].name, "storm-pulse");
    assert_eq!(from_trigger[0].effects[0].on, Some(object(2)));

    let from_spell = time_script(
        &Script {
            beats: vec![vec![Step {
                act: copy,
                cause: Some(object(2)),
            }]],
            reset: None,
            timing: vec![],
        },
        &table,
    );
    assert_eq!(from_spell[0].effects.len(), 1);
    assert_eq!(from_spell[0].effects[0].name, "storm-pulse");
    assert_eq!(from_spell[0].effects[0].on, None);
}
