//! The object states the session sends that the table shows: a merged permanent's other cards,
//! a phased-out permanent, a copy, a card picked in a hidden pick, and a decision made for the
//! controlled opponent. One board holds all five, seen from the viewer's seat, and the interface
//! checks run on it.

use app_client::Input;
use game_table::table::Place;
use game_table::table::labels::{COPY_NOTE, FACE_NOTE, PHASED_OUT, PICKED};
use kit_frame::frame::{Frame, Resolved, Role, StateBits};
use kit_probe::agent::Context;
use kit_probe::agent::checks::{duplicates, on_screen, reachable};
use kit_probe::agent::tree::{TreeOptions, tree};
use kit_ui::input::{Insets, Size};
use vellum_protocol::protocol::{CardType, Facing, ObjectId, Side, Status, Why, ZoneName};
use vellum_protocol::script::{Act, Table, time_script};
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder};

use super::flat_layer::{client, deciding, prompt};

/// The slots of the board's cards that each test looks at.
struct Slots {
    host: ObjectId,
    under: ObjectId,
    phased: ObjectId,
    there: ObjectId,
    copy: ObjectId,
    mine_picked: ObjectId,
    theirs_picked: ObjectId,
}

/// The sample table with a merged creature of the viewer's and the card under it, a phased-out
/// creature of the opponent's, a copy of the viewer's, and a card each player picked from their
/// hand, while the viewer pays a cost for the opponent, whose turn they control.
fn board() -> (Input, Slots) {
    let mut builder = ViewBuilder::sample();
    let creature = |builder: &mut ViewBuilder, side, name: &str| {
        let card = builder.card(ZoneName::Battlefield, side, name);
        card.types = vec![CardType::Creature];
        card.slot
    };
    let host = creature(&mut builder, Side::YOU, "Gemrazer");
    let under = {
        let card = builder.card(ZoneName::Merged, Side::YOU, "Blood Artist");
        card.part_of = Some(host);
        card.slot
    };
    let phased = creature(&mut builder, Side::OPPONENT, "Wetland Sambar");
    let there = creature(&mut builder, Side::OPPONENT, "Grizzly Bears");
    let copy = creature(&mut builder, Side::YOU, "Mother of Runes");
    let mine_picked = builder.card(ZoneName::Hand, Side::YOU, "Griselbrand").slot;
    let theirs_picked = builder.card(ZoneName::Hand, Side::OPPONENT, "Emrakul").slot;
    let mut view = builder.build();
    for object in &mut view.objects {
        if object.slot == phased {
            object.phased_out = true;
        } else if object.slot == copy {
            object.really = Some("Phantasmal Image".to_owned());
        } else if object.slot == mine_picked || object.slot == theirs_picked {
            object.hidden_pick = true;
        }
    }
    let Input::Update(mut update) = deciding(prompt("Pay {1}{U}")) else {
        unreachable!("`deciding` makes an update");
    };
    let Status::Deciding { mut decision } = update.view.status else {
        unreachable!("`deciding` makes a decision");
    };
    decision.acting_for = Some(Side::OPPONENT);
    view.status = Status::Deciding { decision };
    view.script = Some(ScriptBuilder::reset().build());
    update.view = view;
    let slots = Slots {
        host,
        under,
        phased,
        there,
        copy,
        mine_picked,
        theirs_picked,
    };
    (Input::Update(update), slots)
}

fn frame() -> (Frame, Slots) {
    let mut client = client();
    let (update, slots) = board();
    client.handle(update);
    (client.frame(0).clone(), slots)
}

fn card(frame: &Frame, slot: ObjectId) -> &Resolved {
    frame
        .resolved
        .iter()
        .find(|r| r.role == Role::Card && r.id.0 == u32::from(slot.0))
        .unwrap_or_else(|| panic!("slot {} is drawn", slot.0))
}

/// The middle of an element's box on screen.
fn middle(element: &Resolved) -> glam::Vec2 {
    element.corners.iter().copied().sum::<glam::Vec2>() / 4.0
}

#[test]
fn the_tree_names_each_state() {
    let (frame, _) = frame();
    let printed = tree(&frame, &TreeOptions::default()).unwrap();
    for expected in [
        "card \"Blood Artist\" #",
        "merged.yours.creatures",
        "phased-out",
        "faded(60%)",
        "copy(\"Phantasmal Image\")",
        "picked",
        "text \"For opponent: Pay {1}{U}\"",
    ] {
        assert!(printed.contains(expected), "{expected} in\n{printed}");
    }
}

#[test]
fn the_card_under_a_merged_permanent_peeks_out_to_its_left_and_away() {
    let (frame, slots) = frame();
    let (host, under) = (card(&frame, slots.host), card(&frame, slots.under));
    assert_eq!(
        under.place,
        Place::Card {
            zone: ZoneName::Merged,
            side: Side::YOU,
            row: Some(vellum_protocol::protocol::RowName::Creatures),
        }
        .into()
    );
    let (host_at, under_at) = (middle(host), middle(under));
    assert!(under_at.x < host_at.x, "{under_at} left of {host_at}");
    assert!(under_at.y < host_at.y, "{under_at} above {host_at}");
    assert!(under.depth > host.depth, "the permanent lies over its card");
    assert!(!under.interactive);
}

// A layout check cannot tell which player may read a card exiled face down.
#[test]
fn only_the_player_allowed_to_play_a_private_exile_sees_its_face_in_hand() {
    for owner in [Side::OPPONENT, Side::YOU] {
        let mut builder = ViewBuilder::new();
        let exiled = builder.card(ZoneName::Exile, owner, "Island");
        exiled.facing = Facing::Down;
        if owner == Side::OPPONENT {
            exiled.castable_from_exile = true;
        } else {
            exiled.name = None;
        }
        let slot = exiled.slot;
        builder.script(ScriptBuilder::reset().build());
        let mut client = client();
        client.handle(Input::Update(Box::new(builder.update())));
        let frame = client.frame(0);
        let shown = card(frame, slot);
        if owner == Side::OPPONENT {
            assert_eq!(shown.place.label(), "hand.yours");
            assert_eq!(frame.name(shown.name), "Island");
            assert!(!shown.state.has(StateBits::FACE_DOWN));
            assert!(shown.interactive);
        } else {
            assert_eq!(shown.place.label(), "exile.yours");
            assert!(frame.name(shown.name).is_empty());
            assert!(shown.state.has(StateBits::FACE_DOWN));
            assert!(!shown.interactive);
        }
    }
}

// The layout checks cannot tell when a note would disclose a card before its reveal.
#[test]
fn a_lands_public_note_waits_until_its_face_turns_up() {
    let mut builder = ViewBuilder::new();
    let hidden = builder.card(ZoneName::Hand, Side::OPPONENT, "Cryptic Spires");
    hidden.types = vec![CardType::Land];
    hidden.name = None;
    let slot = hidden.slot;
    builder.script(ScriptBuilder::reset().build());
    let before = builder.update();
    let mut after = before.clone();
    let land = after
        .view
        .objects
        .iter_mut()
        .find(|o| o.slot == slot)
        .unwrap();
    land.zone = ZoneName::Battlefield;
    land.name = Some("Cryptic Spires".to_owned());
    land.chosen = Some("White and Blue".to_owned());
    land.tapped = true;
    let mut script = ScriptBuilder::default()
        .beat([Act::Fly {
            from: ZoneName::Hand,
            why: Why::Play,
            object: land.clone(),
            at: None,
            item: None,
            origin: None,
        }])
        .build();
    script.timing = time_script(&script, &Table::of(&before.view));
    after.view.battlefield.push(slot);
    after.view.script = Some(script);

    let mut client = client();
    client.handle(Input::Update(Box::new(before)));
    client.frame(0);
    client.handle(Input::Update(Box::new(after)));
    let frame = client.frame(0);
    let hidden = card(frame, slot);
    assert!(hidden.state.has(StateBits::FACE_DOWN));
    assert!(frame.name(hidden.annotations[FACE_NOTE]).is_empty());

    let frame = client.frame(1_000_000_000);
    let revealed = card(frame, slot);
    assert!(!revealed.state.has(StateBits::FACE_DOWN));
    assert_eq!(
        frame.name(revealed.annotations[FACE_NOTE]),
        "White and Blue"
    );
}

#[test]
fn a_card_exiled_under_a_permanent_is_interactive_and_not_the_exile_pile() {
    let mut builder = ViewBuilder::sample();
    let host = {
        let card = builder.card(ZoneName::Battlefield, Side::YOU, "Currency Converter");
        card.types = vec![CardType::Artifact];
        card.slot
    };
    let exiled = {
        let card = builder.card(ZoneName::Exile, Side::YOU, "Reprieve");
        card.exiled_with = Some(host);
        card.slot
    };
    let mut view = builder.build();
    view.script = Some(ScriptBuilder::reset().build());
    let mut client = client();
    client.handle(Input::Update(Box::new(vellum_protocol::GameUpdate {
        session: vellum_protocol::protocol::SessionId(1),
        view,
    })));
    let frame = client.frame(0).clone();
    let under = card(&frame, exiled);
    assert_eq!(
        under.place,
        Place::Card {
            zone: ZoneName::Exile,
            side: Side::YOU,
            row: Some(vellum_protocol::protocol::RowName::Others),
        }
        .into()
    );
    assert!(under.interactive, "tucked exiled card takes pointer input");
    // Pressing the tucked card must not open the exile pile viewer.
    let at = middle(under);
    let pointer = |phase| {
        Input::Device(kit_ui::input::Input::Pointer(kit_ui::input::Pointer {
            id: 0,
            kind: kit_ui::input::PointerKind::Mouse,
            phase,
            position: at,
            button: kit_ui::input::Button::Primary,
            wheel: glam::Vec2::ZERO,
            modifiers: kit_ui::input::Modifiers::default(),
        }))
    };
    client.handle(pointer(kit_ui::input::PointerPhase::Down));
    client.handle(pointer(kit_ui::input::PointerPhase::Up));
    let after = client.frame(16_000_000).clone();
    let printed = tree(&after, &TreeOptions::default()).unwrap();
    assert!(
        !printed.contains("Exile"),
        "clicking a tucked exiled card must not open the exile pile viewer:\n{printed}"
    );
}

#[test]
fn a_phased_out_permanent_ends_its_row_unfaded_and_a_copy_names_its_card() {
    let (frame, slots) = frame();
    let phased = card(&frame, slots.phased);
    assert!(phased.state.has(PHASED_OUT));
    assert!((phased.opacity - 1.0).abs() < 1e-6, "{}", phased.opacity);
    // It came first in the view and stands after the creature that is there.
    let there = card(&frame, slots.there);
    assert!(middle(phased).x > middle(there).x);
    let copy = card(&frame, slots.copy);
    assert_eq!(frame.name(copy.name), "Mother of Runes");
    assert_eq!(frame.name(copy.annotations[COPY_NOTE]), "Phantasmal Image");
}

#[test]
fn a_picked_card_stays_in_its_hand_and_is_marked_only_for_its_player() {
    let (frame, slots) = frame();
    let mine = card(&frame, slots.mine_picked);
    let theirs = card(&frame, slots.theirs_picked);
    assert!(mine.state.has(PICKED));
    assert!(!theirs.state.has(PICKED));
    assert!(!mine.state.has(StateBits::FACE_DOWN));
    assert!(theirs.state.has(StateBits::FACE_DOWN));
    // Both cards remain in their hands: yours at the bottom, the opponent's at the top.
    let (mine_at, theirs_at) = (middle(mine), middle(theirs));
    assert!(theirs_at.y < mine_at.y, "{theirs_at} above {mine_at}");
    assert!(mine_at.y > 700.0, "your pick stays in your hand: {mine_at}");
    assert!(
        theirs_at.y < 100.0,
        "opponent pick stays in opponent hand: {theirs_at}"
    );
}

#[test]
fn the_board_passes_the_interface_checks() {
    let (frame, _) = frame();
    let context = Context {
        size_class: crate::REGULAR,
        audit: crate::test_data::data().audit,
        checks: crate::test_data::data()
            .profiles
            .for_size_class(crate::REGULAR)
            .checks,
        size: Size {
            width: 1440.0,
            height: 900.0,
        },
        safe_area: Insets::default(),
        at: 0,
    };
    let mut faults = on_screen(&frame, &context);
    faults.extend(reachable(&frame, &context));
    faults.extend(duplicates(&frame, &context));
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn choosing_blocks_focuses_the_defending_seat_on_a_compact_table() {
    use kit_ui::input::Input as DeviceInput;
    use vellum_protocol::prompt::{ButtonId, Marked, Purpose, ShapeBody};
    use vellum_protocol::protocol::{Kind, PlayerState};
    use vellum_protocol::script::{Arrow, Mark, Subject};
    use vellum_protocol::testing;

    let defender = Side::new(3);
    let mut builder = ViewBuilder::new();
    let blocker = builder.card(ZoneName::Battlefield, Side::OPPONENT, "Wetland Sambar");
    blocker.controller = defender;
    blocker.owner = defender;
    blocker.types = vec![CardType::Creature];
    let blocker = blocker.slot;
    let mut view = builder.build();
    view.players
        .seats
        .resize_with(4, || PlayerState::neutral(20));
    let mut block = testing::prompt(
        Purpose::Block,
        "Choose blockers.",
        vec![super::flat_layer::prompt_button(
            ButtonId::Decline,
            "No Blocks",
            true,
        )],
        ShapeBody::Declare {
            arrow: Arrow::Block,
            pairs: Vec::new(),
            lined: true,
            aiming: Vec::new(),
        },
    );
    block.marks.push(Marked {
        on: Subject::Object { slot: blocker },
        mark: Mark::Eligible,
    });
    let Input::Update(mut update) = deciding(block) else {
        unreachable!("deciding makes an update");
    };
    let Status::Deciding { mut decision } = update.view.status else {
        unreachable!("deciding makes a decision");
    };
    decision.kind = Kind::Blocker;
    decision.acting_for = Some(defender);
    view.status = Status::Deciding { decision };
    view.script = Some(ScriptBuilder::reset().build());
    update.view = view;

    let mut client = client();
    client.handle(Input::Device(DeviceInput::Surface {
        size: Size {
            width: 393.0,
            height: 759.0,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    }));
    client.handle(Input::Update(update));
    let frame = client.frame(0);
    let printed =
        tree(frame, &TreeOptions::default()).expect("the compact table draws the block prompt");
    assert!(printed.contains("text \"Choose blockers.\""), "{printed}");
    assert!(printed.contains("card \"Wetland Sambar\""), "{printed}");
}

struct BlockingTable {
    view: vellum_protocol::PlayerView,
    first: ObjectId,
    second: ObjectId,
    independent: ObjectId,
    mage: ObjectId,
    lions: ObjectId,
}

fn blocking_table() -> BlockingTable {
    use vellum_protocol::protocol::PlayerState;
    let mut builder = ViewBuilder::new();
    let mut creature = |side, name| {
        let card = builder.card(ZoneName::Battlefield, Side::OPPONENT, name);
        card.controller = side;
        card.owner = side;
        card.types = vec![CardType::Creature];
        card.slot
    };
    let first = creature(Side::OPPONENT, "Grizzly Bears");
    let second = creature(Side::new(2), "Wetland Sambar");
    let independent = creature(Side::new(3), "Wall of Omens");
    let mage = creature(Side::YOU, "Snapcaster Mage");
    let lions = creature(Side::YOU, "Savannah Lions");
    builder.card(ZoneName::Hand, Side::OPPONENT, "Island");
    let mut view = builder.build();
    view.players
        .seats
        .resize_with(4, || PlayerState::neutral(20));
    view.script = Some(ScriptBuilder::reset().build());

    BlockingTable {
        view,
        first,
        second,
        independent,
        mage,
        lions,
    }
}

impl BlockingTable {
    fn open(
        &self,
        client: &mut app_client::Client,
        own: bool,
    ) -> vellum_protocol::protocol::DecisionId {
        use vellum_protocol::protocol::Kind;
        let Input::Update(mut update) = deciding(self.prompt(own, &[])) else {
            unreachable!()
        };
        let Status::Deciding { mut decision } = update.view.status else {
            unreachable!()
        };
        decision.kind = Kind::Blocker;
        decision.acting_for = (!own).then_some(Side::OPPONENT);
        update.view = self.view.clone();
        if own {
            // The third defender sees the attacker as their first opponent.
            decision.id.seq += 1;
            for object in &mut update.view.objects {
                let side = [Side::OPPONENT, Side::new(2), Side::new(3), Side::YOU]
                    [object.controller.index()];
                object.owner = side;
                object.controller = side;
            }
            update.view.turn.active = Side::OPPONENT;
        }
        let id = decision.id;
        update.view.status = Status::Deciding { decision };
        client.handle(Input::Update(update));
        id
    }

    fn prompt(&self, own: bool, picks: &[ObjectId]) -> vellum_protocol::prompt::PromptView {
        use super::flat_layer::prompt_button;
        use vellum_protocol::prompt::{ButtonId, Marked, Pair, Purpose, ShapeBody};
        use vellum_protocol::script::{Arrow, Mark, Subject};
        use vellum_protocol::testing;
        let Self {
            first,
            second,
            independent,
            mage,
            lions,
            ..
        } = *self;
        let subject = |slot| Subject::Object { slot };
        let eligible = if own {
            &[independent][..]
        } else {
            &[first, second][..]
        };
        let pairs = picks
            .iter()
            .map(|&from| Pair {
                from,
                to: subject(if from == first { mage } else { lions }),
            })
            .collect();
        let button = match picks.len() {
            0 => prompt_button(ButtonId::Decline, "No Blocks", true),
            1 => prompt_button(ButtonId::Confirm, "1 Blocker", true),
            _ => prompt_button(ButtonId::Confirm, "2 Blockers", true),
        };
        let mut prompt = testing::prompt(
            Purpose::Block,
            "Choose blockers.",
            vec![button],
            ShapeBody::Declare {
                arrow: Arrow::Block,
                pairs,
                lined: true,
                aiming: Vec::new(),
            },
        );
        prompt.marks = eligible
            .iter()
            .map(|&slot| Marked {
                on: subject(slot),
                mark: if picks.contains(&slot) {
                    Mark::Selected
                } else {
                    Mark::Eligible
                },
            })
            .collect();
        prompt
    }
}

/// The attacking player assigns the first two defenders' blockers. The third
/// defender chooses independently. Phone badges change only the visible board.
#[test]
fn one_chooser_can_revisit_each_defenders_blockers_across_layouts() {
    use super::flat_layer::{centre, find, pointer};
    use app_client::command::{Reply, SessionCommand};
    use kit_ui::input::{Input as DeviceInput, PointerPhase};
    use vellum_protocol::prompt::{ButtonId, Click, ClickReply};
    use vellum_protocol::script::Subject;
    let board = blocking_table();
    let BlockingTable {
        first,
        second,
        independent,
        ..
    } = board;
    for (paged, own) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut client = client();
        if paged {
            client.handle(Input::Device(DeviceInput::Surface {
                size: Size {
                    width: 393.0,
                    height: 759.0,
                },
                scale: 2.0,
                safe_area: Insets::default(),
            }));
        }
        let id = board.open(&mut client, own);
        let mut now = 0;
        let mut press = |client: &mut app_client::Client, role, name: &str| {
            client.frame(now);
            now += 1_000_000_000;
            let frame = client.frame(now);
            let point = centre(frame, find(frame, role, name));
            client.handle(pointer(PointerPhase::Down, point));
            client.handle(pointer(PointerPhase::Up, point));
        };
        let shared = [
            (first, "Grizzly Bears", None),
            (second, "Wetland Sambar", Some("opponent 2's badge")),
            (first, "Grizzly Bears", Some("opponent's badge")),
            (first, "Grizzly Bears", None),
        ];
        let separate = [(independent, "Wall of Omens", None)];
        let path = if own { &separate[..] } else { &shared[..] };
        let mut picks = Vec::new();
        for &(slot, name, badge) in path {
            if paged && let Some(label) = badge {
                press(&mut client, Role::Region, label);
            }
            press(&mut client, Role::Card, name);
            let Some(SessionCommand::Click(request)) = client.next_command() else {
                panic!("pressing {name} should send a prompt click");
            };
            assert_eq!(request.decision, id);
            assert_eq!(
                request.click,
                Click::On {
                    on: Subject::Object { slot }
                }
            );
            if picks.contains(&slot) {
                picks.retain(|&picked| picked != slot);
            } else {
                picks.push(slot);
            }
            let mut next = board.prompt(own, &picks);
            next.revision = request.revision + 1;
            client.handle(Input::Reply(Reply::Click(Ok(ClickReply::Open {
                prompt: Box::new(next),
            }))));
        }
        press(
            &mut client,
            Role::Button,
            if own { "1 Blocker" } else { "2 Blockers" },
        );
        let Some(SessionCommand::Click(request)) = client.next_command() else {
            panic!("the declaration has one confirmation");
        };
        assert_eq!(request.decision, id);
        assert_eq!(
            request.click,
            Click::Button {
                button: ButtonId::Confirm
            }
        );
    }
}
