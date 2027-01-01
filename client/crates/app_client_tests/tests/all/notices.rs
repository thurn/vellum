//! The verbs `announce` and `dwell` (docs/vellum-3d.md, "Verbs" and "Floats"): the turn banner
//! stands centred in the window for its step and goes on standing while the next beat plays
//! under it, a scry's pill stands above its player's life total, two notices at once neither
//! overlap nor share a name, a notice lays nothing out once shown, `Show::passed` is when the
//! banner ends, and a spell left to be read is drawn focused for its step.

use app_client::Input;
use app_client::driver::{Duration, Mode, Moment, Page, Recording};
use app_client::{Client, Config};
use game_play::play::record::Planted;
use glam::{Vec2, Vec3};
use kit_base::tokens::color;
use kit_frame::frame::{Frame, Material, Role, StateBits, Wake};
use kit_probe::agent::checks::{duplicates, overlap};
use kit_probe::agent::{Context, Rule};
use kit_ui::input::Input as DeviceInput;
use kit_ui::input::{Insets, Size};
use vellum_card_records::{TokenMakers, fixture_message};
use vellum_protocol::GameUpdate;
use vellum_protocol::ipc::FixtureMessage;
use vellum_protocol::protocol::{ObjectId, Side, StackItem, Why, ZoneName};
use vellum_protocol::script::{Act, Notice, Subject, Table as Played, time_script};
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder};

use crate::common::{MS, empty_frame, frame, show};

const WIDTH: f32 = 1440.0;
const HEIGHT: f32 = 900.0;

pub(crate) fn turn(active: Side) -> Act {
    Act::Announce {
        notice: Notice::Turn { active },
    }
}

fn scry(player: Side) -> Act {
    Act::Announce {
        notice: Notice::Scry {
            player,
            top: 1,
            bottom: 1,
        },
    }
}

/// The sample table with a reset script, and the same table after a script of one beat for
/// each of `beats`, timed as the session times them, where `change` makes the view the script
/// leads to.
pub(crate) fn scripted(
    beats: Vec<Vec<Act>>,
    change: impl FnOnce(&mut GameUpdate),
) -> [GameUpdate; 2] {
    let mut builder = ViewBuilder::sample();
    builder.script(ScriptBuilder::reset().build());
    let start = builder.update();
    let mut after = start.clone();
    change(&mut after);
    let mut script = ScriptBuilder::default();
    for beat in beats {
        script.beat(beat);
    }
    let mut script = script.build();
    script.timing = time_script(&script, &Played::of(&start.view));
    after.view.script = Some(script);
    [start, after]
}

/// A client at 1440 by 900 that shows `updates[0]` at the frame at 0 and is then given
/// `updates[1]`, whose script starts at the frame at 1 ms; and when each step of that script
/// begins and ends, in nanoseconds since the client started.
pub(crate) fn client(updates: [GameUpdate; 2]) -> (Client, Vec<(u64, u64)>) {
    client_with(updates, app_client::settings::Settings::default())
}

/// `client` for a player who saved `settings`, such as an enlarged font.
fn client_with(
    updates: [GameUpdate; 2],
    settings: app_client::settings::Settings,
) -> (Client, Vec<(u64, u64)>) {
    let mut client = Client::new(
        crate::test_data::data(),
        Config {
            elements: 256,
            draws: 1024,
            name_bytes: 4096,
            native_text_entry: false,
        },
    );
    client.handle(Input::Device(DeviceInput::Surface {
        size: Size {
            width: WIDTH,
            height: HEIGHT,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    }));
    client.handle(Input::Settings(settings));
    client.record();
    let [start, after] = updates;
    client.handle(Input::Update(Box::new(start)));
    client.frame(0);
    client.handle(Input::Update(Box::new(after)));
    client.frame(MS);
    let record = &client.history()[1];
    let begun = record.start.expect("the script has started");
    let steps = (record.steps.iter())
        .map(|step| (begun + step.from, begun + step.to))
        .collect();
    (client, steps)
}

/// The box of the text element showing `words` in the frame, if there is one: its least and
/// greatest corner, in logical points.
fn text_box(frame: &Frame, words: &str) -> Option<(Vec2, Vec2)> {
    let element = (frame.resolved.iter())
        .find(|element| element.role == Role::Text && frame.name(element.name) == words)?;
    let corners = element.corners;
    let min = corners.into_iter().reduce(Vec2::min).expect("four corners");
    let max = corners.into_iter().reduce(Vec2::max).expect("four corners");
    Some((min, max))
}

/// The box of the life total of the player `name`, which is named for them and its number.
fn life_box(frame: &Frame, name: &str) -> (Vec2, Vec2) {
    let element = (frame.resolved.iter())
        .find(|element| {
            element.role == Role::Player
                && frame
                    .name(element.name)
                    .strip_prefix(name)
                    .is_some_and(|rest| rest.starts_with(' '))
        })
        .expect("a life total for the player");
    let corners = element.corners;
    let min = corners.into_iter().reduce(Vec2::min).expect("four corners");
    let max = corners.into_iter().reduce(Vec2::max).expect("four corners");
    (min, max)
}

#[test]
fn a_fault_can_be_planted_while_a_banner_outlasts_its_script() {
    let [start, after] = scripted(vec![vec![turn(Side::YOU)]], |_| {});
    let mut messages = vec![
        FixtureMessage::game_update(&start),
        FixtureMessage::game_update(&after),
    ];
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    let size = Size {
        width: WIDTH,
        height: HEIGHT,
    };
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        size,
    )
    .unwrap();
    let banner = page.steps().pop().expect("the turn banner");
    page.plant(Planted::Crowded, banner.middle).unwrap();
    assert!(
        page.check_all(Mode::AtCheckTimes)
            .faults
            .iter()
            .any(|fault| fault.rule == Rule::Crowded)
    );
}

#[test]
fn the_turn_banner_stands_centred_for_its_step_and_then_goes() {
    let (mut client, steps) = client(scripted(vec![vec![turn(Side::YOU)]], |_| {}));
    let (from, to) = steps[0];
    assert!(text_box(client.frame(from - 1), "Your Turn").is_none());
    for now in [from, from + (to - from) / 2, to - 1] {
        let frame = client.frame(now);
        let (min, max) = text_box(frame, "Your Turn").expect("the banner");
        let middle = (min + max) / 2.0;
        // In the last fifth of its run the banner sinks 30 points toward the player whose turn it
        // is, so only its horizontal centre holds there.
        let sunk = if now == to - 1 { 30.0 } else { 0.0 };
        assert!(
            (middle - Vec2::new(WIDTH / 2.0, HEIGHT / 2.0 + sunk))
                .abs()
                .max_element()
                <= 1.0,
            "the banner is centred: {middle} at {now}"
        );
        assert!(text_box(frame, "Opponent's Turn").is_none());
    }
    let frame = client.frame(from + (to - from) / 2);
    let element = (frame.resolved.iter())
        .find(|element| frame.name(element.name) == "Your Turn")
        .expect("the banner");
    assert!(
        (element.opacity - 1.0).abs() < f32::EPSILON,
        "it stands whole mid-run"
    );
    assert!(
        text_box(client.frame(to), "Your Turn").is_none(),
        "the banner has gone at its end"
    );
}

#[test]
fn the_turn_banner_draws_counter_rotating_circles_for_both_players() {
    for (side, words, color) in [
        (Side::YOU, "Your Turn", color::CYAN),
        (Side::OPPONENT, "Opponent's Turn", color::GLOW),
    ] {
        let [start, after] = scripted(vec![vec![turn(side)]], |_| {});
        let mut messages = vec![
            FixtureMessage::game_update(&start),
            FixtureMessage::game_update(&after),
        ];
        messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
        for size in [
            Size {
                width: 1600.0,
                height: 900.0,
            },
            Size {
                width: 393.0,
                height: 759.0,
            },
        ] {
            let mut page = Page::new(
                crate::test_data::data(),
                Recording(messages.clone()).into(),
                Side::YOU,
                size,
            )
            .unwrap();
            let step = page.steps().pop().expect("the turn banner");
            page.set_looking(true);
            for share in [30, 60] {
                let time = step.from + (step.to - step.from) * share / 100;
                page.seek(&Moment::At(Duration(time))).unwrap();
                let frame = page.frame();
                let (title_min, title_max) = text_box(frame, words).expect("the banner title");
                let (owner, circles) = (frame.resolved.iter())
                    .enumerate()
                    .find(|(_, item)| frame.name(item.name) == "turn banner circles")
                    .expect("the banner circles");
                assert!(circles.state.has(StateBits::PASSES));
                let center = (circles.corners[0] + circles.corners[2]) / 2.0;
                assert!((center - (title_min + title_max) / 2.0).length() < 1.0);
                let layers: Vec<_> = (frame.draws.iter().zip(&frame.owners))
                    .filter(|(draw, index)| {
                        usize::try_from(**index) == Ok(owner)
                            && draw.material == Material::Icon as u8
                    })
                    .map(|(draw, _)| draw)
                    .collect();
                assert_eq!(
                    layers.len(),
                    3,
                    "two rotating groups and the stationary rims"
                );
                for draw in &layers {
                    assert_eq!(draw.tint[..3], color[..3]);
                }
                let axes = |index: usize| {
                    let model = layers[index].model;
                    (
                        Vec3::new(model[0], model[4], model[8]).normalize(),
                        Vec3::new(model[1], model[5], model[9]).normalize(),
                    )
                };
                let (rim_x, rim_y) = axes(2);
                let degrees = if share == 30 { 24.0_f32 } else { 48.0_f32 };
                for (stroke, angle) in [(0, -degrees), (1, degrees)] {
                    let x = axes(stroke).0;
                    let measured = x.dot(rim_y).atan2(x.dot(rim_x)).to_degrees();
                    assert!(
                        (measured - angle).abs() < 0.01,
                        "turn at {share}%: {measured}"
                    );
                }
            }
            page.seek(&Moment::At(Duration(step.to))).unwrap();
            let frame = page.frame();
            assert!(
                frame
                    .resolved
                    .iter()
                    .all(|item| { frame.name(item.name) != "turn banner circles" })
            );
        }
    }
}

#[test]
fn the_banner_stands_while_the_next_beat_draws_a_card() {
    let (updates, top) = banner_then_draw();
    let (mut client, steps) = client(updates);
    let (banner_from, banner_to) = steps[0];
    let (fly_from, fly_to) = steps[1];
    assert!(
        fly_from < banner_to,
        "the draw begins while the banner stands: {fly_from} before {banner_to}"
    );
    let now = fly_from + (fly_to.min(banner_to) - fly_from) / 2;
    assert!(now > banner_from);
    let frame = client.frame(now);
    assert!(
        text_box(frame, "Opponent's Turn").is_some(),
        "the banner stands"
    );
    let card = (frame.resolved.iter())
        .find(|element| element.role == Role::Card && element.id.0 == u32::from(top.0))
        .expect("the drawn card");
    assert!(card.state.has(StateBits::MOVING), "the card flies under it");
}

/// The opponent's turn banner, then a beat in which you draw the top card of your library, with
/// the slot of the card drawn.
fn banner_then_draw() -> ([GameUpdate; 2], ObjectId) {
    let sample = ViewBuilder::sample().update();
    let top = *sample.view.players.you().library.last().expect("a library");
    let mut card = (sample.view.objects.iter())
        .find(|object| object.slot == top)
        .expect("the top card")
        .clone();
    card.zone = ZoneName::Hand;
    let drawn = card.clone();
    let draw = Act::Fly {
        from: ZoneName::Library,
        why: Why::Draw,
        object: card,
        at: None,
        item: None,
        origin: None,
    };
    let updates = scripted(vec![vec![turn(Side::OPPONENT)], vec![draw]], |after| {
        let view = &mut after.view;
        view.players.you_mut().library.retain(|&slot| slot != top);
        if let Some(object) = view.objects.iter_mut().find(|o| o.slot == top) {
            *object = drawn;
        }
    });
    (updates, top)
}

/// The recorded reply to a view is due a fixed time after the table rests, so the table must
/// rest at the same time however its frames fall. A banner that outlasted its script kept the
/// table awake, but the rest was taken from the script's end, so a frame that first found the
/// banner gone gave the reply at once: checking every tick gave replies at other times than
/// checking at the check times, and the two disagreed about the steps that followed.
#[test]
fn the_table_rests_as_a_banner_that_outlasts_its_script_ends_however_the_frames_fall() {
    let (_, steps) = client(banner_then_draw().0);
    let (_, banner_to) = steps[0];
    let rest = steps.iter().map(|&(_, to)| to).max().expect("two steps");
    assert!(
        rest == banner_to,
        "the banner ends last: {banner_to} of {rest}"
    );
    for late in [0, 1, 17 * MS, 500 * MS] {
        let (mut client, _) = client(banner_then_draw().0);
        client.frame(banner_to + late);
        assert_eq!(client.wake(), Wake::Never, "drawn {late} ns late");
        assert_eq!(client.rested(), banner_to, "drawn {late} ns late");
    }
}

#[test]
fn a_scry_pill_clears_its_players_life_total_toward_the_table() {
    for (side, name) in [(Side::YOU, "You"), (Side::OPPONENT, "Opponent")] {
        let (mut client, steps) = client(scripted(vec![vec![scry(side)]], |_| {}));
        let (from, to) = steps[0];
        let frame = client.frame(from + (to - from) / 2);
        let (pill_min, pill_max) =
            text_box(frame, "Scry: 1 top, 1 bottom.").expect("the scry pill");
        let (life_min, life_max) = life_box(frame, name);
        match side {
            Side::YOU => assert!(
                pill_max.y <= life_min.y,
                "your pill stands above your total"
            ),
            Side::OPPONENT => {
                assert!(
                    pill_min.y >= life_max.y,
                    "the opponent's pill stands below their total"
                );
            }
            _ => unreachable!("two seats"),
        }
        let pill_middle = f32::midpoint(pill_min.x, pill_max.x);
        let life_middle = f32::midpoint(life_min.x, life_max.x);
        assert!(
            (pill_middle - life_middle).abs() <= 1.0,
            "{name}'s pill is centred over their total"
        );
    }
}

/// A scry by an opponent who also loses life in the same beat floats "Opponent -2" down from
/// their orb through the column the scry pill stands in. The autoplay found the pill drawn
/// over the loss ("Opponent -2" at 623,133 33x45 against "Scry: 0 top, 1 bottom." at
/// 601,173), so on every frame where both show, the pill must stand clear of the loss.
#[test]
fn a_scry_pill_stands_clear_of_the_opponents_life_loss() {
    use vellum_protocol::script::Tally;
    let loss = || Act::Count {
        tally: Tally::Life {
            player: Side::OPPONENT,
            life: 18,
        },
    };
    // The loss and the scry in one beat, the loss one beat before the scry, and after it.
    let orders = [
        vec![vec![scry(Side::OPPONENT), loss()]],
        vec![vec![loss()], vec![scry(Side::OPPONENT)]],
        vec![vec![scry(Side::OPPONENT)], vec![loss()]],
    ];
    let mut met = 0;
    for beats in orders {
        let count = beats.len();
        let (mut client, steps) = client(scripted(beats, |after| {
            after.view.players.at_mut(Side::OPPONENT).life = 18;
        }));
        let (from, _) = steps[0];
        let (_, to) = steps[count - 1];
        // The autoplay draws a frame every 100 ms or more, so the loss moves by more than the
        // pill's gap between two frames.
        for step in 0..=60 {
            let frame = client.frame(from + (to - from + 2_000 * MS) * step / 60);
            let (Some(pill), Some(change)) = (
                text_box(frame, "Scry: 1 top, 1 bottom."),
                text_box(frame, "Opponent -2"),
            ) else {
                continue;
            };
            met += 1;
            let apart = pill.1.x <= change.0.x
                || change.1.x <= pill.0.x
                || pill.1.y <= change.0.y
                || change.1.y <= pill.0.y;
            assert!(
                apart,
                "the pill {pill:?} overlaps the loss {change:?} at step {step} of {count} beats"
            );
        }
    }
    assert!(
        met > 0,
        "the pill and the loss were never on screen together"
    );
}

/// The pill reads where the loss float stands from the frame before, so a loss that drifts
/// further than the pill's gap between two frames was drawn through the pill. The autoplay draws
/// frames far apart, so each of these coarse spacings must keep the pill clear of the loss.
#[test]
fn a_scry_pill_stands_clear_of_a_loss_drifting_between_far_apart_frames() {
    use vellum_protocol::script::Tally;
    let mut met = 0;
    for frame_gap in [50, 100, 150, 250, 400] {
        let (mut client, steps) = client(scripted(
            vec![vec![
                scry(Side::OPPONENT),
                Act::Count {
                    tally: Tally::Life {
                        player: Side::OPPONENT,
                        life: 18,
                    },
                },
            ]],
            |after| after.view.players.at_mut(Side::OPPONENT).life = 18,
        ));
        let (from, to) = steps[0];
        let mut at = from;
        while at <= to + 2_000 * MS {
            let frame = client.frame(at);
            at += frame_gap * MS;
            let (Some(pill), Some(change)) = (
                text_box(frame, "Scry: 1 top, 1 bottom."),
                text_box(frame, "Opponent -2"),
            ) else {
                continue;
            };
            met += 1;
            let apart = pill.1.x <= change.0.x
                || change.1.x <= pill.0.x
                || pill.1.y <= change.0.y
                || change.1.y <= pill.0.y;
            assert!(
                apart,
                "the pill {pill:?} overlaps the loss {change:?} with frames {frame_gap} ms apart"
            );
        }
    }
    assert!(
        met > 0,
        "the pill and the loss were never on screen together"
    );
}

/// An opponent at -2 life, as the autoplay found one, with a scry pill under their total: the
/// generic overlap check finds nothing on any frame of the notice.
#[test]
fn a_scry_pill_does_not_overlap_an_opponent_at_negative_life() {
    use vellum_protocol::script::Tally;
    let context = Context {
        size_class: crate::REGULAR,
        audit: crate::test_data::data().audit,
        checks: crate::test_data::data()
            .profiles
            .for_size_class(crate::REGULAR)
            .checks,
        size: Size {
            width: WIDTH,
            height: HEIGHT,
        },
        safe_area: Insets::default(),
        at: 0,
    };
    let (mut client, steps) = client(scripted(
        vec![vec![
            scry(Side::OPPONENT),
            Act::Count {
                tally: Tally::Life {
                    player: Side::OPPONENT,
                    life: -2,
                },
            },
        ]],
        |after| after.view.players.at_mut(Side::OPPONENT).life = -2,
    ));
    let (from, to) = steps[0];
    let mut met = 0;
    for step in 0..=60 {
        let frame = client.frame(from + (to - from + 2_000 * MS) * step / 60);
        if text_box(frame, "Scry: 1 top, 1 bottom.").is_some() {
            met += 1;
        }
        assert_eq!(overlap(frame, &context), Vec::new(), "at step {step}");
    }
    assert!(met > 0, "the pill was never on screen");
}

/// Each player's answer to join forces announces a new total beside that player. The one before
/// leaves as it comes, since "X is 7" beside "X is 12" would leave the total unclear.
#[test]
fn a_new_total_replaces_the_one_before() {
    let total = |player, total| {
        vec![Act::Announce {
            notice: Notice::JoinedTotal { player, total },
        }]
    };
    let (mut client, steps) = client_with(
        scripted(vec![total(Side::YOU, 7), total(Side::OPPONENT, 12)], |_| {}),
        app_client::settings::Settings::default(),
    );
    let end = steps.last().unwrap().1;
    let mut seen = [0, 0];
    for step in 0..=200 {
        let frame = client.frame(end * step / 200);
        let shown = ["X is 7", "X is 12"].map(|words| text_box(frame, words).is_some());
        assert_ne!(shown, [true, true], "both totals at step {step}");
        for (count, shown) in seen.iter_mut().zip(shown) {
            *count += usize::from(shown);
        }
    }
    assert!(seen[0] > 0 && seen[1] > 0, "{seen:?}");
}

/// An opponent who names a card shows the name in a pill under their orb, and a creature that
/// costs them life at the same moment (an Orcish Bowmasters trigger, say) floats "Opponent -2"
/// down from the orb through the same column. The change was drawn through the name's text on the
/// frames where the two met.
#[test]
fn the_opponents_chosen_pill_stands_clear_of_their_life_loss() {
    use vellum_protocol::script::Tally;
    let settings = app_client::settings::Settings {
        font_scale: app_client::settings::FontScale::Percent150,
        ..app_client::settings::Settings::default()
    };
    let (mut client, steps) = client_with(
        scripted(
            vec![vec![
                Act::Announce {
                    notice: Notice::Chosen {
                        player: Side::OPPONENT,
                        value: "Orcish Bowmasters".to_owned(),
                    },
                },
                Act::Count {
                    tally: Tally::Life {
                        player: Side::OPPONENT,
                        life: 18,
                    },
                },
            ]],
            |after| after.view.players.at_mut(Side::OPPONENT).life = 18,
        ),
        settings,
    );
    let (from, to) = steps[0];
    let mut met = 0;
    for step in 0..=400 {
        let frame = client.frame(from + (to - from + 2_000 * MS) * step / 400);
        let (Some(pill), Some(change)) = (
            text_box(frame, "Orcish Bowmasters"),
            text_box(frame, "Opponent -2"),
        ) else {
            continue;
        };
        met += 1;
        // Either the columns differ or the pill stands a gap (`space::S`) under the loss.
        let apart = pill.1.x <= change.0.x
            || change.1.x <= pill.0.x
            || pill.0.y >= change.1.y + kit_base::tokens::space::S - 0.5;
        assert!(
            apart,
            "the pill {pill:?} stands too near the loss {change:?} at step {step}"
        );
    }
    assert!(
        met > 0,
        "the pill and the loss were never on screen together"
    );
}

#[test]
fn two_notices_at_once_do_not_overlap() {
    let (mut client, steps) = client(scripted(
        vec![vec![turn(Side::YOU), scry(Side::OPPONENT)]],
        |_| {},
    ));
    let (from, to) = steps[0];
    let frame = client.frame(from + (to - from) / 2);
    let banner = text_box(frame, "Your Turn").expect("the banner");
    let pill = text_box(frame, "Scry: 1 top, 1 bottom.").expect("the pill");
    let apart = banner.1.x <= pill.0.x
        || pill.1.x <= banner.0.x
        || banner.1.y <= pill.0.y
        || pill.1.y <= banner.0.y;
    assert!(apart, "the banner {banner:?} and the pill {pill:?} overlap");
    let context = Context {
        size_class: crate::REGULAR,
        audit: crate::test_data::data().audit,
        checks: crate::test_data::data()
            .profiles
            .for_size_class(crate::REGULAR)
            .checks,
        size: Size {
            width: WIDTH,
            height: HEIGHT,
        },
        safe_area: Insets::default(),
        at: 0,
    };
    assert_eq!(overlap(frame, &context), Vec::new());
    assert_eq!(duplicates(frame, &context), Vec::new());
}

#[test]
fn a_notice_lays_nothing_out_once_shown() {
    let die = Act::Announce {
        notice: Notice::DieRoll {
            player: Side::YOU,
            sides: 20,
            result: 14,
            natural: None,
            result_row: None,
        },
    };
    for notice in [turn(Side::YOU), die] {
        let (mut client, steps) = client(scripted(vec![vec![notice]], |_| {}));
        let (from, to) = steps[0];
        let mut now = from;
        while now <= to {
            let work = client.frame(now).work;
            assert_eq!(work.layout_nodes, 0, "layout at {now}");
            assert_eq!(work.text_runs, 0, "text shaped at {now}");
            now += 16 * MS;
        }
    }
}

/// A d20 comes from its roller's side of the table, lands beside the stack on that side, and
/// shows its number only once it has landed. A second roll straight after shows its own number.
#[test]
fn a_d20_shows_its_number_once_it_lands_on_its_rollers_side() {
    let roll = |player, result, natural, result_row| Act::Announce {
        notice: Notice::DieRoll {
            player,
            sides: 20,
            result,
            natural,
            result_row,
        },
    };
    let die = |frame: &Frame| {
        let element = (frame.resolved.iter())
            .find(|element| frame.name(element.name) == "die")
            .expect("the die is shown");
        element.corners.into_iter().sum::<Vec2>() / 4.0
    };
    let shown = |frame: &Frame, words: &str| {
        (frame.resolved.iter())
            .any(|element| frame.name(element.name) == words && element.opacity > 0.9)
    };
    for (roller, side) in [(Side::YOU, 1.0), (Side::OPPONENT, -1.0)] {
        let (mut client, steps) = client(scripted(
            vec![
                vec![roll(roller, 8, Some(15), Some([1, 9]))],
                vec![roll(roller, 7, None, None)],
            ],
            |_| {},
        ));
        assert!(steps[0].1 <= steps[1].0, "the second die waits: {steps:?}");
        for ((from, to), result) in steps.into_iter().zip(["15", "7"]) {
            let at = |share: u64| from + (to - from) * share / 100;
            let thrown = client.frame(at(3));
            let start = die(thrown);
            assert!(!shown(thrown, result), "the number shows in flight");
            let details = ["Modified to 8", "Result row 1–9"];
            for detail in details {
                assert!(!shown(thrown, detail), "{detail} shows in flight");
            }
            let landed = client.frame(at(30));
            let rest = die(landed);
            assert!(
                shown(landed, result),
                "the natural number stands over the die"
            );
            let has_details = result == "15";
            for detail in details {
                assert_eq!(shown(landed, detail), has_details, "{detail}");
            }
            assert!((rest.y - HEIGHT / 2.0) * side > 0.0, "it landed at {rest}");
            assert!((start.y - rest.y) * side > 0.0, "from {start} to {rest}");
            let still = client.frame(at(85));
            assert_eq!(die(still), rest, "the die moved after it landed");
            assert!(shown(still, result), "the number stays on the die");
        }
    }
}

/// One script can hold more coins than the show holds notices at once, and every one is shown.
#[test]
fn every_coin_of_a_long_run_is_shown() {
    let flip = Act::Announce {
        notice: Notice::Coin {
            player: Side::YOU,
            won: true,
            source: ObjectId(u16::MAX),
        },
    };
    let (mut client, steps) = client(scripted(vec![vec![flip]; 20], |_| {}));
    assert_eq!(steps.len(), 20);
    for (n, (from, to)) in steps.into_iter().enumerate() {
        let frame = client.frame(from + (to - from) * 3 / 4);
        let told = (frame.resolved.iter())
            .any(|element| frame.name(element.name) == "You won the flip" && element.opacity > 0.9);
        assert!(told, "flip {n} is not shown");
    }
}

/// A tossed coin rises from the middle of the table and falls back to the same spot, and only then
/// does its banner say who won. The next coin of the same ability is thrown once that banner has
/// gone.
#[test]
fn a_coin_lands_before_its_banner_says_who_won() {
    let flip = |won| Act::Announce {
        notice: Notice::Coin {
            player: Side::YOU,
            won,
            source: ObjectId(u16::MAX),
        },
    };
    let coin = |frame: &Frame| {
        let element = (frame.resolved.iter())
            .find(|element| frame.name(element.name) == "tossed coin")
            .expect("the coin is laid out");
        let middle = element.corners.into_iter().sum::<Vec2>() / 4.0;
        (middle, element.opacity)
    };
    let told = |frame: &Frame, words: &str| {
        (frame.resolved.iter())
            .any(|element| frame.name(element.name) == words && element.opacity > 0.0)
    };
    let (won, lost) = ("You won the flip", "You lost the flip");
    let (mut client, steps) = client(scripted(vec![vec![flip(true)], vec![flip(false)]], |_| {}));
    assert!(steps[0].1 <= steps[1].0, "the second coin waits: {steps:?}");
    for ((from, to), (result, other)) in steps.into_iter().zip([(won, lost), (lost, won)]) {
        let at = |share: u64| from + (to - from) * share / 100;
        let flying = client.frame(at(25));
        let (top, seen) = coin(flying);
        assert!(seen > 0.9, "the coin is seen in flight");
        assert!(!told(flying, won) && !told(flying, lost));
        let landing = client.frame(at(49));
        let (rest, _) = coin(landing);
        assert!((rest.x - top.x).abs() < 1.0, "from {top} to {rest}");
        assert!(rest.y - top.y > 50.0, "from {top} to {rest}");
        assert!(!told(landing, won) && !told(landing, lost));
        let landed = client.frame(at(75));
        assert!(told(landed, result) && !told(landed, other));
        assert!(coin(landed).1 <= 0.0, "the coin is gone");
    }
}

/// A coin that nobody wins or loses is tossed as any other, and its banner says which face came up
/// and which permanent it was for.
#[test]
fn a_coin_nobody_wins_says_heads_or_tails() {
    let flip = |heads, about: Option<&str>| Act::Announce {
        notice: Notice::CoinFace {
            player: Side::YOU,
            heads,
            source: ObjectId(u16::MAX),
            about: about.map(str::to_owned),
        },
    };
    let script = vec![
        vec![flip(true, None)],
        vec![flip(false, Some("Serra Angel"))],
    ];
    let (mut client, steps) = client(scripted(script, |_| {}));
    let results = ["You flipped heads", "You flipped tails for Serra Angel"];
    for ((from, to), result) in steps.into_iter().zip(results) {
        let mut told = |share: u64| {
            let frame = client.frame(from + (to - from) * share / 100);
            (frame.resolved.iter())
                .any(|element| frame.name(element.name) == result && element.opacity > 0.0)
        };
        assert!(!told(25), "{result} shows in flight");
        assert!(told(75), "{result} is not shown");
    }
}

#[test]
fn passed_is_when_the_banner_ends() {
    let [start, after] = scripted(vec![vec![turn(Side::YOU)]], |_| {});
    let timings = after.view.script.as_ref().expect("a script").timing.clone();
    let mut show = show();
    show.record();
    let mut scratch = empty_frame();
    show.push(Box::new(start), Vec::new());
    frame(&mut show, &mut scratch, 0);
    assert_eq!(show.passed(), 0, "no notice is held");
    show.push(Box::new(after), timings);
    frame(&mut show, &mut scratch, MS);
    let record = &show.history()[1];
    let begun = record.start.expect("the script has started");
    let end = begun + record.steps[0].to;
    assert_eq!(show.passed(), end);
    frame(&mut show, &mut scratch, end);
    assert_eq!(show.passed(), 0, "the banner has gone");
}

#[test]
fn a_spell_left_to_be_read_is_focused_for_its_step() {
    let sample = ViewBuilder::sample().update();
    let spell = (sample.view.stack.iter())
        .find_map(|item| match item {
            StackItem::Spell { slot, .. } => Some(*slot),
            StackItem::Ability { .. } => None,
        })
        .expect("a spell on the stack");
    let read = Act::Dwell {
        subject: Subject::Object { slot: spell },
        loss: None,
    };
    let (mut client, steps) = client(scripted(vec![vec![read]], |_| {}));
    let (from, to) = steps[0];
    let focused = |frame: &Frame| {
        (frame.resolved.iter())
            .find(|element| element.role == Role::Card && element.id.0 == u32::from(spell.0))
            .expect("the spell")
            .state
            .has(StateBits::FOCUSED)
    };
    assert!(!focused(client.frame(from - 1)), "not before its step");
    assert!(focused(client.frame(from)), "from its step's start");
    assert!(focused(client.frame(to - 1)), "until its end");
    assert!(!focused(client.frame(to)), "and no longer");
}

#[test]
fn the_result_flare_waits_for_the_game_ending_dwell() {
    use kit_base::data::effect::Vfx;
    use kit_ui::input::Tier;
    use vellum_protocol::protocol::{LossReason, OutcomeView, Status};

    let dwell = Act::Dwell {
        subject: Subject::Player { player: Side::YOU },
        loss: Some(LossReason::Life),
    };
    let [start, after] = scripted(vec![vec![dwell]], |update| {
        update.view.status = Status::Over {
            outcome: OutcomeView::Win {
                winner: Side::OPPONENT,
                reason: LossReason::Life,
                by: None,
                with: Vec::new(),
            },
        };
    });
    let mut messages = vec![
        FixtureMessage::game_update(&start),
        FixtureMessage::game_update(&after),
    ];
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        Size {
            width: WIDTH,
            height: HEIGHT,
        },
    )
    .unwrap()
    .with_tier(Tier::Enhanced);
    let dwell = page.steps().pop().expect("the game-ending dwell");
    // Generic interface checks do not distinguish a result flare from other visible effects.
    page.seek(&Moment::At(Duration(dwell.middle))).unwrap();
    assert!(
        !page
            .frame()
            .draws
            .iter()
            .any(|draw| draw.is_vfx() && draw.uv[0] == Vfx::ResultBanner as u16)
    );
    page.seek(&Moment::At(Duration(dwell.to + MS))).unwrap();
    assert!(
        page.frame()
            .draws
            .iter()
            .any(|draw| draw.is_vfx() && draw.uv[0] == Vfx::ResultBanner as u16)
    );
}

/// The result music starts when the result screen shows, not when the game's last view arrives:
/// while the game-ending script plays, the game's music goes on, and the loss music is asked for
/// once the script has ended, as the result flare begins.
#[test]
fn the_result_music_waits_for_the_game_ending_dwell() {
    use app_client::command::Request;
    use app_screens::screens::Music;
    use vellum_protocol::protocol::{LossReason, OutcomeView, Status};

    let dwell = Act::Dwell {
        subject: Subject::Player { player: Side::YOU },
        loss: Some(LossReason::Life),
    };
    let [start, after] = scripted(vec![vec![dwell]], |update| {
        update.view.status = Status::Over {
            outcome: OutcomeView::Win {
                winner: Side::OPPONENT,
                reason: LossReason::Life,
                by: None,
                with: Vec::new(),
            },
        };
    });
    let mut messages = vec![
        FixtureMessage::game_update(&start),
        FixtureMessage::game_update(&after),
    ];
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        Size {
            width: WIDTH,
            height: HEIGHT,
        },
    )
    .unwrap();
    let dwell = page.steps().pop().expect("the game-ending dwell");
    page.seek(&Moment::At(Duration(dwell.middle))).unwrap();
    let during: Vec<Request> = std::iter::from_fn(|| page.next_request()).collect();
    assert!(
        during.contains(&Request::Music(Some(Music::Game))),
        "the game's music plays while the script does: {during:?}"
    );
    assert!(
        !during.contains(&Request::Music(Some(Music::Loss))),
        "no result music while the script plays: {during:?}"
    );
    page.seek(&Moment::At(Duration(dwell.to + 3000 * MS)))
        .unwrap();
    let after: Vec<Request> = std::iter::from_fn(|| page.next_request()).collect();
    assert!(
        after.contains(&Request::Music(Some(Music::Loss))),
        "the result music starts once the result shows: {after:?}"
    );
}

/// Each kind of notice fades as the web stage's does (`.stage-notice` in
/// `ui/src/stage/stage.css`): a fifth of the way through its run, the turn banner is still
/// coming up, over its first 28%, while a scry's pill, which comes up over its first 5%, stands
/// whole.
#[test]
fn each_kind_of_notice_fades_as_the_webs_does() {
    let opacity_at = |act: Act, words: &str, share: u64| {
        let (mut client, steps) = client(scripted(vec![vec![act]], |_| {}));
        let (from, to) = steps[0];
        let frame = client.frame(from + (to - from) * share / 100);
        (frame.resolved.iter())
            .find(|element| frame.name(element.name) == words)
            .expect("the notice is shown")
            .opacity
    };
    let banner = opacity_at(turn(Side::YOU), "Your Turn", 20);
    assert!(
        (0.6..0.8).contains(&banner),
        "the banner is about 0.2 / 0.28 of the way up: {banner}"
    );
    let pill = opacity_at(scry(Side::YOU), "Scry: 1 top, 1 bottom.", 20);
    assert!(
        (pill - 1.0).abs() < f32::EPSILON,
        "the pill stands whole: {pill}"
    );
}

#[test]
fn the_turn_banner_stands_down_when_the_inspector_crosses_its_band() {
    use kit_ui::input::{Button, Modifiers, Pointer, PointerKind, PointerPhase};
    use vellum_card_records::card_records_among;
    use vellum_protocol::protocol::{Counter, CounterView};

    let mut target = None;
    let mut name = None;
    let [start, after] = scripted(vec![vec![turn(Side::OPPONENT)]], |update| {
        let card = (update.view.objects.iter_mut())
            .find(|object| {
                update.view.battlefield.contains(&object.slot)
                    && object.controller == Side::OPPONENT
            })
            .expect("an opponent permanent on the battlefield");
        name = card.name.clone();
        card.other_face = Some("Island".to_owned());
        card.transformed = true;
        card.counters = vec![CounterView {
            kind: Counter::Loyalty,
            count: 2,
        }];
        target = Some(card.slot);
    });
    let mut client = Client::new(
        crate::test_data::data(),
        Config {
            elements: 256,
            draws: 1024,
            name_bytes: 4096,
            native_text_entry: false,
        },
    );
    client.handle(Input::Device(DeviceInput::Surface {
        size: Size {
            width: 1440.0,
            height: 1000.0,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    }));
    client.record();
    client.handle(Input::Update(Box::new(start)));
    client.frame(0);
    client.handle(Input::Update(Box::new(after)));
    client.frame(MS);
    let record = &client.history()[1];
    let begun = record.start.expect("the script has started");
    let steps: Vec<(u64, u64)> = (record.steps.iter())
        .map(|step| (begun + step.from, begun + step.to))
        .collect();
    let records = card_records_among(
        [name.as_deref().expect("card name"), "Island"],
        TokenMakers::NONE,
    );
    client.handle(Input::Cards(Box::new(records)));
    let slot = target.expect("target slot");
    let (from, to) = steps[0];
    let mid = from + (to - from) / 2;
    let center = {
        let frame = client.frame(from);
        let card = (frame.resolved.iter())
            .find(|element| element.role == Role::Card && element.id.0 == u32::from(slot.0))
            .expect("the permanent is drawn");
        (card.corners[0] + card.corners[2]) / 2.0
    };
    client.handle(Input::Device(DeviceInput::Pointer(Pointer {
        id: 0,
        kind: PointerKind::Mouse,
        phase: PointerPhase::Move,
        position: center,
        button: Button::Primary,
        wheel: Vec2::ZERO,
        modifiers: Modifiers::default(),
    })));
    // Pointing updates hover after `frame` builds, so the next frame shows the inspector.
    client.frame(mid - 1);
    let frame = client.frame(mid);
    let loyalty =
        text_box(frame, "2 Loyalty Counters").expect("the inspector shows its loyalty line");
    assert!(
        text_box(frame, "Opponent's Turn").is_none(),
        "the turn banner stands down while the inspector's text ({loyalty:?}) crosses its band"
    );
}
