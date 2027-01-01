//! Cards a script leaves outside a scrolled row or stack on the phone layout: from the step
//! that leaves a card outside its container's window until a step moves it into view, it is
//! not drawn and takes no press, whatever later steps do to the cards around it.

use game_play::play::Show;
use game_probe::agent::steps::{no_jumps, rest_equals_placement};
use game_table::table::{Place, Scroller, Table};
use kit_frame::frame::{ElementId, Frame, Resolved, Role, StateBits};
use kit_probe::agent::checks::reachable;
use vellum_protocol::GameUpdate;
use vellum_protocol::protocol::{
    CardType, ObjectId, PlayerView, RowName, Side, StackItem, Why, ZoneName,
};
use vellum_protocol::script::{
    Act, Arrow, Fact, Span as Edge, Subject, Table as Played, time_script,
};
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder, object};

use crate::common::{MS, empty_frame, frame, window};
use crate::table_compact::{bounds, card_faults, compact_window};

/// Every frame, one every 10 ms, that a show in a `width` by `height` window draws while
/// `after`'s script plays over `before`, in which no element moves: the frames between steps.
fn still_frames(width: f32, height: f32, before: &GameUpdate, after: &GameUpdate) -> Vec<Frame> {
    let window = compact_window(width, height);
    let mut show = Show::new(Table::new(crate::test_data::data(), window));
    let mut scratch = empty_frame();
    show.push(Box::new(before.clone()), Vec::new());
    frame(&mut show, &mut scratch, 0);
    let script = after.view.script.as_ref().expect("a script");
    let timings = time_script(script, &Played::of(&before.view));
    show.push(Box::new(after.clone()), timings);
    let mut frames = Vec::new();
    let mut now = 10 * MS;
    while now < 10_000 * MS {
        let drawn = frame(&mut show, &mut scratch, now);
        let still = !(drawn.resolved.iter()).any(|element| element.state.has(StateBits::MOVING));
        if still && !show.settled() {
            frames.push(drawn);
        }
        now += 10 * MS;
    }
    assert!(!frames.is_empty(), "a frame between steps was drawn");
    frames
}

/// The drawn cards of `frame` at `place`.
fn drawn_at(frame: &Frame, place: Place) -> Vec<&Resolved> {
    (frame.resolved.iter())
        .filter(|element| element.role == Role::Card && element.place == place.into())
        .filter(|element| element.opacity > 0.0)
        .collect()
}

/// `before`'s view with the script `acts`, one beat each, after `change`.
fn scripted(
    before: &GameUpdate,
    acts: Vec<Act>,
    change: impl FnOnce(&mut PlayerView),
) -> GameUpdate {
    let mut script = ScriptBuilder::default();
    for act in acts {
        script.beat([act]);
    }
    let mut view = before.view.clone();
    change(&mut view);
    view.script = Some(script.build());
    GameUpdate {
        session: before.session,
        view,
    }
}

/// A triggered ability of the viewer's with no source on the table.
fn trigger() -> StackItem {
    StackItem::Ability {
        door: None,
        source: None,
        ability: 0,
        granted: false,
        name: "Storm".to_owned(),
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
        text: None,
        title: None,
        controller: Side::YOU,
        targets: Vec::new(),
        x: Some(0),
        count: 1,
    }
}

fn stack_case() -> (GameUpdate, GameUpdate) {
    let mut view = ViewBuilder::new();
    // Seven spells, of which the phone's stack shows five and scrolls the rest.
    for index in 0..7 {
        view.card(ZoneName::Stack, Side::YOU, &format!("Spell {index}"));
    }
    view.script(ScriptBuilder::reset().build());
    let before = view.update();
    let first = u16::try_from(before.view.objects.len()).expect("few cards");
    let copies: Vec<ObjectId> = (first..first + 3).map(ObjectId).collect();
    // As Storm puts each copy on the stack, its trigger goes on the stack above the spells,
    // the copy appears, and the trigger leaves. Each step pushes the item at the window's
    // nearer end out of view where it stands, or brings one back, and moves every item.
    let mut acts = Vec::new();
    for (index, &slot) in copies.iter().enumerate() {
        let id = 100 + u32::try_from(index).expect("few copies");
        acts.push(Act::Emerge {
            id,
            item: trigger(),
            at: None,
        });
        acts.push(Act::Appear {
            from: ZoneName::Nowhere,
            why: Why::Created,
            object: object(slot, ZoneName::Stack, Side::YOU, Some("Copy")),
            at: None,
            item: Some(StackItem::spell(slot)),
        });
        acts.push(Act::Vanish {
            subject: Subject::Ability { id },
            from: ZoneName::Stack,
            why: Why::Resolve,
            object: None,
            at: None,
        });
    }
    let after = scripted(&before, acts, |view| {
        for &slot in &copies {
            view.objects
                .push(object(slot, ZoneName::Stack, Side::YOU, Some("Copy")));
            view.stack.push(StackItem::spell(slot));
        }
    });
    (before, after)
}

#[test]
fn a_stack_item_pushed_out_of_view_stays_undrawn_as_more_copies_arrive() {
    let (before, after) = stack_case();
    let stack = Place::Card {
        zone: ZoneName::Stack,
        side: Side::YOU,
        row: None,
    };
    let window = compact_window(393.0, 759.0);
    for frame in still_frames(393.0, 759.0, &before, &after) {
        let boxes: Vec<[f32; 4]> = drawn_at(&frame, stack).into_iter().map(bounds).collect();
        for (index, a) in boxes.iter().enumerate() {
            assert!(
                !boxes[index + 1..].contains(a),
                "two stack cards share the box {a:?}"
            );
        }
        assert_eq!(card_faults(&frame, window, reachable), Vec::<String>::new());
    }
}

/// The window of [`tucked_exile_case`].
const TUCKED_WINDOW: (f32, f32) = (1440.0, 900.0);

/// The opponent's other permanents, which overflow once Portable Hole joins them, then without
/// it, then with it back. How many cards fill a row depends on how closely the table lays them,
/// so the row gets as many planeswalkers as it takes.
fn tucked_exile_case() -> (GameUpdate, GameUpdate, GameUpdate) {
    let row = Scroller::Row(Side::OPPONENT, RowName::Others);
    let window = window(TUCKED_WINDOW.0, TUCKED_WINDOW.1);
    (0..40)
        .map(tucked_exile_views)
        .find(|(full, ..)| {
            let mut show = Show::new(Table::new(crate::test_data::data(), window));
            show.push(Box::new(full.clone()), Vec::new());
            frame(&mut show, &mut empty_frame(), 0);
            show.table().row_window(row).scrolls()
        })
        .expect("enough planeswalkers overflow the row")
}

fn tucked_exile_views(planeswalkers: u16) -> (GameUpdate, GameUpdate, GameUpdate) {
    let mut view = ViewBuilder::new();
    let host = view.card(ZoneName::Battlefield, Side::OPPONENT, "Currency Converter");
    host.tapped = true;
    host.types = vec![CardType::Artifact];
    let host = host.slot;
    for name in [
        "Reprieve",
        "Island",
        "Plains",
        "Opt",
        "Counterspell",
        "Oust",
    ] {
        view.card(ZoneName::Exile, Side::OPPONENT, name).exiled_with = Some(host);
    }
    for index in 0..planeswalkers {
        let name = format!("Planeswalker {index}");
        view.card(ZoneName::Battlefield, Side::OPPONENT, &name)
            .types = vec![CardType::Planeswalker];
    }
    let extra = view.card(ZoneName::Battlefield, Side::OPPONENT, "Portable Hole");
    extra.types = vec![CardType::Artifact];
    let extra = extra.clone();
    view.script(ScriptBuilder::reset().build());
    let full = view.update();
    let short = scripted(
        &full,
        vec![Act::Vanish {
            subject: Subject::Object { slot: extra.slot },
            from: ZoneName::Battlefield,
            why: Why::Exile,
            object: None,
            at: None,
        }],
        |view| {
            view.battlefield.retain(|&slot| slot != extra.slot);
            view.objects.retain(|object| object.slot != extra.slot);
        },
    );
    let after = scripted(
        &short,
        vec![
            Act::Appear {
                from: ZoneName::Nowhere,
                why: Why::Created,
                object: extra.clone(),
                at: None,
                item: None,
            },
            Act::Dwell {
                subject: Subject::Object { slot: extra.slot },
                loss: None,
            },
        ],
        |view| {
            view.battlefield.push(extra.slot);
            view.objects.push(extra);
        },
    );
    (full, short, after)
}

#[test]
fn tucked_exile_leaves_view_with_its_host_when_the_row_fills() {
    let (full, short, after) = tucked_exile_case();
    // The saved scroll position only takes effect when the row overflows. A recording of
    // session updates alone cannot set up that scroll position before the script runs.
    let window = window(TUCKED_WINDOW.0, TUCKED_WINDOW.1);
    let mut show = Show::new(Table::new(crate::test_data::data(), window));
    let mut scratch = empty_frame();
    show.push(Box::new(full.clone()), Vec::new());
    frame(&mut show, &mut scratch, 0);
    assert!(show.scroll_row(Scroller::Row(Side::OPPONENT, RowName::Others), 1));
    show.advance_slide(0);
    let play = |show: &mut Show, update: &GameUpdate, before: &GameUpdate| {
        let script = update.view.script.as_ref().expect("a script");
        show.push(
            Box::new(update.clone()),
            time_script(script, &Played::of(&before.view)),
        );
    };
    play(&mut show, &short, &full);
    frame(&mut show, &mut scratch, 200 * MS);
    let before = frame(&mut show, &mut scratch, 2000 * MS);
    let tucks = Place::Card {
        zone: ZoneName::Exile,
        side: Side::OPPONENT,
        row: Some(RowName::Others),
    };
    assert_eq!(drawn_at(&before, tucks).len(), 6);
    play(&mut show, &after, &short);
    let mut checked = false;
    for at in (2010..3000).step_by(10) {
        let frame = frame(&mut show, &mut scratch, at * MS);
        if show.settled()
            || frame
                .resolved
                .iter()
                .any(|e| e.state.has(StateBits::MOVING))
        {
            continue;
        }
        if drawn_at(
            &frame,
            Place::Card {
                zone: ZoneName::Battlefield,
                side: Side::OPPONENT,
                row: Some(RowName::Others),
            },
        )
        .iter()
        .any(|card| frame.name(card.name) == "Portable Hole")
        {
            checked = true;
            assert!(card_faults(&frame, window, reachable).is_empty());
            assert!(drawn_at(&frame, tucks).is_empty());
        }
    }
    assert!(checked, "the filled row was drawn during the dwell");
}

#[test]
fn scrolling_another_row_while_a_script_is_compiling() {
    let (mut before, _, _) = tucked_exile_case();
    let slot = ObjectId(u16::try_from(before.view.objects.len()).expect("few cards"));
    let mut land = object(slot, ZoneName::Battlefield, Side::YOU, Some("Island"));
    land.types = vec![CardType::Land];
    before.view.objects.push(land.clone());
    before.view.battlefield.push(slot);
    // These steps leave the opponent's row alone, so the script keeps its previous placement.
    let acts = (0..13)
        .map(|_| {
            land.tapped = !land.tapped;
            Act::Tap {
                object: land.clone(),
            }
        })
        .collect();
    let after = scripted(&before, acts, |view| {
        view.objects
            .iter_mut()
            .find(|object| object.slot == land.slot)
            .expect("the Island")
            .tapped = land.tapped;
    });
    let script = after.view.script.as_ref().expect("a script");
    let timings = time_script(script, &Played::of(&before.view));
    let steps = timings.len();

    let window = window(TUCKED_WINDOW.0, TUCKED_WINDOW.1);
    let row = Scroller::Row(Side::OPPONENT, RowName::Others);
    let mut show = Show::new(Table::new(crate::test_data::data(), window));
    let mut scratch = empty_frame();
    show.push(Box::new(before), Vec::new());
    frame(&mut show, &mut scratch, 0);
    assert!(show.table().row_window(row).scrolls());
    show.record();
    show.take_compiled();
    show.push(Box::new(after), timings);
    frame(&mut show, &mut scratch, 10 * MS);
    let compiled = usize::try_from(show.take_compiled()).expect("few steps compiled");
    assert!(
        compiled > 0 && compiled < steps,
        "the script is still compiling"
    );
    assert!(!show.scroll_row(row, 0));
    assert_eq!(show.take_compiled(), 0, "the row did not move");
    assert!(show.scroll_row(row, 1));
    assert_eq!(show.table().row_window(row).first(), 1);
    show.advance_slide(10 * MS);
    frame(&mut show, &mut scratch, 20 * MS);
    frame(&mut show, &mut scratch, 10_000 * MS);

    let record = show.history().last().expect("the script was recorded");
    assert_eq!(record.steps.len(), steps);
    assert_eq!(no_jumps(record), Vec::new());
    assert_eq!(rest_equals_placement(record), Vec::new());
}

fn lands_case() -> (GameUpdate, GameUpdate) {
    let mut view = ViewBuilder::new();
    let lands: Vec<ObjectId> = (0..8)
        .map(|_| {
            let land = view.card(ZoneName::Battlefield, Side::YOU, "Mountain");
            land.types = vec![CardType::Land];
            land.tapped = true;
            land.slot
        })
        .collect();
    view.card(ZoneName::Battlefield, Side::YOU, "Life and Limb")
        .types = vec![CardType::Enchantment];
    view.script(ScriptBuilder::reset().build());
    let before = view.update();
    let exiled = |slot: ObjectId| {
        let mut record = (before.view.objects.iter())
            .find(|object| object.slot == slot)
            .expect("the land is in the view")
            .clone();
        record.zone = ZoneName::Exile;
        record.tapped = false;
        record
    };
    let acts = (lands.iter())
        .map(|&slot| Act::Vanish {
            subject: Subject::Object { slot },
            from: ZoneName::Battlefield,
            why: Why::Exile,
            object: Some(exiled(slot)),
            at: None,
        })
        .collect();
    let after = scripted(&before, acts, |view| {
        view.battlefield.retain(|slot| !lands.contains(slot));
        for object in &mut view.objects {
            if lands.contains(&object.slot) {
                *object = exiled(object.slot);
            }
        }
    });
    (before, after)
}

#[test]
fn lands_beyond_a_scrolled_row_stay_undrawn_while_the_lands_before_them_leave() {
    let (before, after) = lands_case();
    let window = compact_window(375.0, 647.0);
    for frame in still_frames(375.0, 647.0, &before, &after) {
        assert_eq!(card_faults(&frame, window, reachable), Vec::<String>::new());
    }
}

/// The opponent's lands row with `alone` different lands and a pile of two Islands, tapped but
/// for the first two, and the same row once one Island no longer piles with the other.
fn split_pile_case(alone: usize) -> (GameUpdate, GameUpdate) {
    let mut view = ViewBuilder::new();
    let mut last = ObjectId(0);
    for index in 0..alone + 2 {
        // The pile stands inside the row: at its right end it would take more room than the
        // two Islands do apart.
        let pile = (2..4).contains(&index);
        let name = if pile {
            "Island".to_owned()
        } else {
            format!("Land {index}")
        };
        let land = view.card(ZoneName::Battlefield, Side::OPPONENT, &name);
        land.types = vec![CardType::Land];
        land.tapped = index >= 2;
        if pile {
            last = land.slot;
        }
    }
    view.script(ScriptBuilder::reset().build());
    let piled = view.update();
    let mut island = (piled.view.objects.iter())
        .find(|object| object.slot == last)
        .expect("the Island is in the view")
        .clone();
    island.summoning_sick = !island.summoning_sick;
    let set = Act::Set {
        fact: Fact::Object {
            object: island.clone(),
        },
    };
    let split = scripted(&piled, vec![set], |view| {
        *(view.objects.iter_mut())
            .find(|object| object.slot == last)
            .expect("the Island is in the view") = island;
    });
    (piled, split)
}

/// A `set` moves a row's cards to their new places as it begins. The land it pushed out of a
/// full row stayed drawn until the step ended, over the land that had taken its place, so that
/// a press could not reach that land. A recording of session updates cannot scroll the row
/// first, as this needs.
#[test]
fn a_land_a_split_pile_pushes_out_of_a_scrolled_row_is_hidden_at_once() {
    let window = window(1440.0, 900.0);
    let row = Scroller::Row(Side::OPPONENT, RowName::Lands);
    let place = Place::Card {
        zone: ZoneName::Battlefield,
        side: Side::OPPONENT,
        row: Some(RowName::Lands),
    };
    let mut scratch = empty_frame();
    let scrolls = |update: &GameUpdate| {
        let mut show = Show::new(Table::new(crate::test_data::data(), window));
        show.push(Box::new(update.clone()), Vec::new());
        frame(&mut show, &mut empty_frame(), 0);
        show.table().row_window(row).scrolls()
    };
    // As many lands as the row shows at once, so that splitting its pile makes it scroll.
    let (piled, split) = (3..40)
        .map(split_pile_case)
        .find(|(piled, split)| !scrolls(piled) && scrolls(split))
        .expect("splitting the pile of a full row makes it scroll");
    let lands = piled.view.battlefield.len();

    let mut show = Show::new(Table::new(crate::test_data::data(), window));
    show.push(Box::new(split.clone()), Vec::new());
    frame(&mut show, &mut scratch, 0);
    assert!(show.scroll_row(row, 1), "the split row scrolls");
    show.advance_slide(0);
    // The row keeps its scroll position while it is short enough to show every land.
    show.push(Box::new(piled.clone()), Vec::new());
    frame(&mut show, &mut scratch, 1000 * MS);
    let before = frame(&mut show, &mut scratch, 2000 * MS);
    assert_eq!(drawn_at(&before, place).len(), lands);

    let script = split.view.script.as_ref().expect("a script");
    let timings = time_script(script, &Played::of(&piled.view));
    show.push(Box::new(split), timings);
    let mut playing = 0;
    for at in 2001..2100 {
        let frame = frame(&mut show, &mut scratch, at * MS);
        playing += usize::from(!show.settled());
        assert_eq!(
            card_faults(&frame, window, reachable),
            Vec::<String>::new(),
            "at {at} ms"
        );
    }
    assert!(playing > 0, "a frame was drawn while the pile split");
    assert!(show.table().row_window(row).scrolls());
}

#[test]
fn a_relayed_script_hiding_and_revealing_a_scrolled_card_does_not_jump() {
    let mut view = ViewBuilder::new();
    let creatures: Vec<ObjectId> = (0..5)
        .map(|index| {
            let creature = view.card(
                ZoneName::Battlefield,
                Side::OPPONENT,
                &format!("Creature {index}"),
            );
            creature.types = vec![CardType::Creature];
            creature.slot
        })
        .collect();
    let arriving = view.card(ZoneName::Stack, Side::OPPONENT, "Sixth Creature");
    arriving.types = vec![CardType::Creature];
    let arriving = arriving.slot;
    view.script(ScriptBuilder::reset().build());
    let before = view.update();

    let mut landed = (before.view.objects.iter())
        .find(|object| object.slot == arriving)
        .expect("the spell is on the stack")
        .clone();
    landed.zone = ZoneName::Battlefield;

    let leaving = creatures[0];
    let mut exiled = (before.view.objects.iter())
        .find(|object| object.slot == leaving)
        .expect("the creature is on the battlefield")
        .clone();
    exiled.zone = ZoneName::Exile;

    let point = |span| Act::Point {
        span,
        arrow: Arrow::FriendlyTarget,
        from: Subject::Object { slot: arriving },
        to: Subject::Object { slot: leaving },
        lane: 0,
    };
    let acts = vec![
        point(Edge::Begin),
        point(Edge::End),
        Act::Fly {
            from: ZoneName::Stack,
            why: Why::Resolve,
            object: landed.clone(),
            at: None,
            item: None,
            origin: None,
        },
        Act::Vanish {
            subject: Subject::Object { slot: leaving },
            from: ZoneName::Battlefield,
            why: Why::Exile,
            object: Some(exiled.clone()),
            at: None,
        },
    ];
    let after = scripted(&before, acts, |view| {
        view.stack.clear();
        view.battlefield.retain(|&slot| slot != leaving);
        view.battlefield.push(arriving);
        for object in &mut view.objects {
            if object.slot == arriving {
                *object = landed.clone();
            } else if object.slot == leaving {
                *object = exiled.clone();
            }
        }
    });

    let window = compact_window(375.0, 647.0);
    let mut show = Show::new(Table::new(crate::test_data::data(), window));
    show.record();
    let mut scratch = empty_frame();
    show.push(Box::new(before.clone()), Vec::new());
    frame(&mut show, &mut scratch, 0);
    let script = after.view.script.as_ref().expect("a script");
    let timings = time_script(script, &Played::of(&before.view));
    show.push(Box::new(after), timings);

    let mut frames = Vec::new();
    let mut now = 10 * MS;
    while now < 10_000 * MS {
        let drawn = frame(&mut show, &mut scratch, now);
        let still = !(drawn.resolved.iter()).any(|element| element.state.has(StateBits::MOVING));
        if still && !show.settled() {
            frames.push(drawn);
        }
        now += 10 * MS;
    }
    assert_eq!(show.relays(), 1, "the span hold relays the script");
    assert!(!frames.is_empty(), "a frame between steps was drawn");
    for record in show.history() {
        assert_eq!(no_jumps(record), Vec::new());
        assert_eq!(rest_equals_placement(record), Vec::new());
    }
    for frame in frames {
        assert_eq!(card_faults(&frame, window, reachable), Vec::<String>::new());
    }
}

#[test]
fn tapping_lands_in_a_scrolled_row_does_not_jump_across_hide_and_show() {
    let mut view = ViewBuilder::new();
    let lands: Vec<ObjectId> = (0..14)
        .map(|index| {
            let land = view.card(ZoneName::Battlefield, Side::YOU, &format!("Land {index}"));
            land.types = vec![CardType::Land];
            land.slot
        })
        .collect();
    view.script(ScriptBuilder::reset().build());
    let before = view.update();

    let mut script = ScriptBuilder::default();
    script.beat(lands.iter().map(|&slot| {
        let mut tapped = (before.view.objects.iter())
            .find(|object| object.slot == slot)
            .expect("the land is in the view")
            .clone();
        tapped.tapped = true;
        Act::Tap { object: tapped }
    }));
    let mut after_view = before.view.clone();
    for object in &mut after_view.objects {
        if lands.contains(&object.slot) {
            object.tapped = true;
        }
    }
    after_view.script = Some(script.build());
    let after = GameUpdate {
        session: before.session,
        view: after_view,
    };

    let mut show = Show::new(Table::new(crate::test_data::data(), window(1440.0, 900.0)));
    show.record();
    let mut scratch = empty_frame();
    show.push(Box::new(before.clone()), Vec::new());
    frame(&mut show, &mut scratch, 0);
    let script = after.view.script.as_ref().expect("a script");
    let timings = time_script(script, &Played::of(&before.view));
    show.push(Box::new(after), timings);
    let mut now = 10 * MS;
    while now < 10_000 * MS && !show.settled() {
        frame(&mut show, &mut scratch, now);
        now += 10 * MS;
    }
    assert!(show.settled(), "the tap beat settled");
    for record in show.history() {
        assert_eq!(no_jumps(record), Vec::new());
        assert_eq!(rest_equals_placement(record), Vec::new());
    }
}

#[test]
fn scrolling_a_row_into_a_vanish_keeps_the_extended_end() {
    let mut view = ViewBuilder::new();
    let creatures: Vec<ObjectId> = (0..20)
        .map(|index| {
            let creature = view.card(
                ZoneName::Battlefield,
                Side::OPPONENT,
                &format!("Creature {index}"),
            );
            creature.types = vec![CardType::Creature];
            creature.slot
        })
        .collect();
    view.script(ScriptBuilder::reset().build());
    let before = view.update();

    let leaving = creatures[0];
    let mut exiled = (before.view.objects.iter())
        .find(|object| object.slot == leaving)
        .expect("the leaving creature is in the view")
        .clone();
    exiled.zone = ZoneName::Exile;
    let mut tapped = (before.view.objects.iter())
        .find(|object| object.slot == creatures[1])
        .expect("the tapped creature is in the view")
        .clone();
    tapped.tapped = true;

    let mut script = ScriptBuilder::default();
    script.beat([Act::Vanish {
        subject: Subject::Object { slot: leaving },
        from: ZoneName::Battlefield,
        why: Why::Exile,
        object: Some(exiled.clone()),
        at: None,
    }]);
    script.beat([Act::Tap {
        object: tapped.clone(),
    }]);

    let mut after_view = before.view.clone();
    after_view.battlefield.retain(|&slot| slot != leaving);
    for object in &mut after_view.objects {
        if object.slot == leaving {
            *object = exiled.clone();
        } else if object.slot == creatures[1] {
            *object = tapped.clone();
        }
    }
    after_view.script = Some(script.build());
    let after = GameUpdate {
        session: before.session,
        view: after_view,
    };

    let row = Scroller::Row(Side::OPPONENT, RowName::Creatures);
    let mut show = Show::new(Table::new(crate::test_data::data(), window(1440.0, 900.0)));
    show.record();
    let mut scratch = empty_frame();
    show.push(Box::new(before.clone()), Vec::new());
    frame(&mut show, &mut scratch, 0);
    assert!(show.scroll_row(row, 1), "the row scrolls before the vanish");

    let script = after.view.script.as_ref().expect("a script");
    let timings = time_script(script, &Played::of(&before.view));
    show.push(Box::new(after), timings);
    frame(&mut show, &mut scratch, 10 * MS);
    assert!(
        show.scroll_row(row, 0),
        "scrolling back into the vanish extends the beat"
    );

    let mut now = 20 * MS;
    while now < 10_000 * MS && !show.settled() {
        frame(&mut show, &mut scratch, now);
        now += 10 * MS;
    }
    assert!(show.settled(), "the scrolled vanish settled");
    for record in show.history() {
        assert_eq!(no_jumps(record), Vec::new());
        assert_eq!(rest_equals_placement(record), Vec::new());
    }
}

/// A spell that resolves into the graveyard and may be cast from there is drawn in the hand row
/// as its vanish ends, where the exiled card it pushes out of the row lay. The exiled card
/// stayed drawn there until the step's slides ended, so a press could not reach one of the two.
#[test]
fn a_card_a_resolved_spell_pushes_out_of_the_hand_row_is_hidden_as_the_spell_arrives() {
    let mut view = ViewBuilder::new();
    for name in ["Plains", "Wetland Sambar", "Oust", "Opt"] {
        view.card(ZoneName::Hand, Side::YOU, name);
    }
    let exiled = view.card(ZoneName::Exile, Side::YOU, "Island");
    exiled.castable_from_exile = true;
    let exiled = exiled.slot;
    let spell = view.card(ZoneName::Stack, Side::YOU, "Lidless Gaze").slot;
    view.script(ScriptBuilder::reset().build());
    let before = view.update();
    let mut buried = before.view.objects[usize::from(spell.0)].clone();
    buried.zone = ZoneName::Graveyard;
    buried.castable_from_graveyard = true;
    let resolve = Act::Vanish {
        subject: Subject::Object { slot: spell },
        from: ZoneName::Stack,
        why: Why::Resolve,
        object: Some(buried.clone()),
        at: None,
    };
    let after = scripted(&before, vec![resolve], |view| {
        view.stack.clear();
        view.players.you_mut().graveyard.push(spell);
        view.objects[usize::from(spell.0)] = buried;
    });

    let window = compact_window(375.0, 647.0);
    let mut show = Show::new(Table::new(crate::test_data::data(), window));
    let mut scratch = empty_frame();
    show.push(Box::new(before.clone()), Vec::new());
    frame(&mut show, &mut scratch, 0);
    let script = after.view.script.as_ref().expect("a script");
    let timings = time_script(script, &Played::of(&before.view));
    show.push(Box::new(after), timings);
    for at in (10..3000).step_by(10) {
        let drawn = frame(&mut show, &mut scratch, at * MS);
        assert_eq!(
            card_faults(&drawn, window, reachable),
            Vec::<String>::new(),
            "at {at} ms"
        );
    }
    let last = frame(&mut show, &mut scratch, 3000 * MS);
    let shown = |slot: ObjectId| {
        (last.resolved.iter())
            .any(|element| element.id == ElementId(u32::from(slot.0)) && element.opacity > 0.0)
    };
    assert!(shown(spell), "the spell is offered");
    assert!(
        !shown(exiled),
        "the hand row is too full to show the exiled card"
    );
}
