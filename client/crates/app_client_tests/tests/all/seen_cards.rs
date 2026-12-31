//! Seen Cards holds the script in place until its own button is pressed.

use app_client::Input;
use game_play::play::parts::STEPS_PER_ADVANCE;
use kit_base::atlas::Tier;
use kit_frame::frame::{Role, Wake};
use kit_ui::input::{Input as DeviceInput, Insets, Size};
use vellum_messages::Msg;
use vellum_protocol::protocol::{
    LossReason, ObjectId, ObjectView, OutcomeView, SeenCard, Side, Status, Why, ZoneName,
};
use vellum_protocol::script::{Act, Fact, SeenCards, Subject, Table};
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder};

use super::flat_layer::{centre, edges, find};
use super::hud::has;
use super::touch::{client_in, tap};

const MS: u64 = 1_000_000;

fn look_at(slot: ObjectId) -> Act {
    Act::Set {
        fact: Fact::SeenCards {
            look: SeenCards {
                title: Msg::literal("Seen Cards"),
                done: Msg::literal("Done"),
                cards: vec![SeenCard {
                    slot,
                    name: "Island".to_owned(),
                    other_face: None,
                }],
            },
        },
    }
}

fn appear(object: ObjectView) -> Act {
    Act::Appear {
        from: ZoneName::Nowhere,
        why: Why::Effect,
        object,
        at: None,
        item: None,
    }
}

#[test]
fn done_resumes_a_private_look_in_each_layout_and_tier() {
    for size in [
        Size {
            width: 1600.0,
            height: 900.0,
        },
        Size {
            width: 393.0,
            height: 852.0,
        },
    ] {
        for tier in [Tier::Baseline, Tier::Enhanced] {
            let mut builder = ViewBuilder::sample();
            builder.script(ScriptBuilder::reset().build());
            let start = builder.update();
            let seen = *start
                .view
                .players
                .at(Side::OPPONENT)
                .library
                .last()
                .unwrap();
            let later = builder
                .card(ZoneName::Graveyard, Side::OPPONENT, "Island")
                .clone();
            let mut script = ScriptBuilder::default();
            // The host prepares a frame before drawing it. Cross the start of the look
            // between frames so the previous frame still shows the preceding step.
            script.beat([Act::Dwell {
                subject: Subject::Player { player: Side::YOU },
                loss: None,
            }]);
            script.beat([look_at(seen)]);
            script.beat([appear(later.clone())]);
            builder.script(script.build().timed(&Table::of(&start.view)));
            let mut client = client_in(start, size, Insets::default());
            client.record();
            client.handle(Input::Device(DeviceInput::Tier(tier)));
            client.handle(Input::Update(Box::new(builder.update())));
            client.frame(MS);
            client.frame(2 * MS);
            let target_points = client.table().profile().data().checks.target_points;
            client.prepare(2_000 * MS);
            let frame = client.frame(2_000 * MS);
            assert!(has(frame, Role::Text, "Seen Cards"));
            assert!(has(frame, Role::Region, &format!("Island #{}", seen.0)));
            let done = find(frame, Role::Button, "Done");
            let (_, top, _, bottom) = edges(frame, done);
            assert!(bottom - top >= target_points);
            let at = centre(frame, done);
            assert!(client.table().rest(usize::from(later.slot.0)).is_none());
            assert!(client.next_command().is_none());

            assert!(
                client
                    .layer_mut()
                    .pointer_target(at, true, None)
                    .and_then(|target| target.press)
                    .is_some(),
                "Done at {at:?} should be reachable in {size:?}, {tier:?}"
            );
            tap(&mut client, 0, at);
            assert_eq!(
                client.history().first().map(|r| r.pauses.len()),
                Some(1),
                "the tap should acknowledge in {size:?}, {tier:?}"
            );
            client.frame(2_001 * MS);
            let frame = client.frame(3_000 * MS);
            assert!(!has(frame, Role::Text, "Seen Cards"));
            assert!(client.table().rest(usize::from(later.slot.0)).is_some());
            assert!(
                client.next_command().is_none(),
                "Done is not a game command"
            );
        }
    }
}

/// One update can hold both a private look and the end of the game, as when the player whose last
/// card was looked at then has to draw. The result waits until the look is acknowledged and the
/// script has played out: shown over the look, it covered Done, so the script could not go on.
#[test]
fn the_result_waits_for_a_private_look() {
    for size in [
        Size {
            width: 1600.0,
            height: 900.0,
        },
        Size {
            width: 393.0,
            height: 852.0,
        },
    ] {
        let mut builder = ViewBuilder::sample();
        builder.script(ScriptBuilder::reset().build());
        let start = builder.update();
        let seen = *start
            .view
            .players
            .at(Side::OPPONENT)
            .library
            .last()
            .unwrap();
        let later = builder
            .card(ZoneName::Graveyard, Side::OPPONENT, "Island")
            .clone();
        let mut script = ScriptBuilder::default();
        script.beat([look_at(seen)]);
        script.beat([appear(later)]);
        builder.script(script.build().timed(&Table::of(&start.view)));
        let mut last = builder.update();
        last.view.status = Status::Over {
            outcome: OutcomeView::Win {
                winner: Side::YOU,
                reason: LossReason::Library,
                by: None,
                with: Vec::new(),
            },
        };
        let mut client = client_in(start, size, Insets::default());
        client.handle(Input::Update(Box::new(last)));
        client.frame(MS);
        client.frame(2 * MS);
        let frame = client.frame(2_000 * MS);
        assert!(!has(frame, Role::Text, "Victory"));
        let at = centre(frame, find(frame, Role::Button, "Done"));
        tap(&mut client, 0, at);
        client.frame(2_001 * MS);
        client.frame(10_000 * MS);
        let frame = client.frame(10_001 * MS);
        assert!(!has(frame, Role::Text, "Seen Cards"));
        assert!(has(frame, Role::Text, "Victory"));
    }
}

/// A script with more steps than are compiled as it arrives is still compiling while the look
/// pauses it, and its clock cannot reach the steps left. The client once asked for a frame at
/// once for as long as the look stayed open, so a replay never found the table at rest and
/// never pressed Done. The test is here because no card in the tree writes this script.
#[test]
fn a_long_script_rests_at_a_private_look() {
    let mut builder = ViewBuilder::sample();
    builder.script(ScriptBuilder::reset().build());
    let start = builder.update();
    let seen = *start
        .view
        .players
        .at(Side::OPPONENT)
        .library
        .last()
        .unwrap();
    let mut script = ScriptBuilder::default();
    script.beat([look_at(seen)]);
    let mut last = None;
    for _ in 0..4 * STEPS_PER_ADVANCE {
        let card = builder
            .card(ZoneName::Graveyard, Side::OPPONENT, "Island")
            .clone();
        last = Some(usize::from(card.slot.0));
        script.beat([appear(card)]);
    }
    builder.script(script.build().timed(&Table::of(&start.view)));
    let size = Size {
        width: 1600.0,
        height: 900.0,
    };
    let mut client = client_in(start, size, Insets::default());
    client.handle(Input::Update(Box::new(builder.update())));
    client.frame(MS);
    client.frame(2 * MS);
    let frame = client.frame(2_000 * MS);
    let at = centre(frame, find(frame, Role::Button, "Done"));
    client.frame(3_000 * MS);
    assert_ne!(client.wake(), Wake::Now, "the look waits for the player");

    tap(&mut client, 0, at);
    client.frame(3_001 * MS);
    client.frame(60_000 * MS);
    assert!(client.table().rest(last.unwrap()).is_some());
}
