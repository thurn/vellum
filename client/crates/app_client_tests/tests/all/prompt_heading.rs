//! Where a prompt's question is written on the desktop table: across the middle over the
//! prompt heading's dark band, or in the lower-right dock.

use app_client::Input;
use kit_scene::hit::bounds;
use kit_ui::input::{Input as DeviceInput, Insets, Size};
use vellum_protocol::prompt::{ButtonId, Purpose, ShapeBody};
use vellum_protocol::protocol::{CardType, Side, ZoneName};
use vellum_protocol::testing::{self, ViewBuilder};

use super::flat_layer::{centre, client, deciding, edges, find, prompt_button};
use kit_frame::frame::Role;

const WIDTH: f32 = 1440.0;
const HEIGHT: f32 = 900.0;

const LEGEND_RULE: &str = "Choose the legendary permanent that you wish to keep. All others will go to their owner's graveyard.";

/// The legend rule picks permanents on the battlefield, so its question once fell through to
/// the dock, where its two lines stood over the hand with no band behind them. Arena writes it
/// across the middle of the table with the table darkened behind the whole text
/// (`krskVfn2v5Q 27:53.0`). The generic checks find overlap, not a question with nothing
/// behind it, so this asserts that the words lie inside the band.
#[test]
fn the_legend_rule_question_is_centred_over_the_heading_band() {
    let mut legend = testing::prompt(
        Purpose::LegendRule,
        LEGEND_RULE,
        vec![prompt_button(ButtonId::Confirm, "Submit 0", true)],
        ShapeBody::Pick {
            tray: Vec::new(),
            least: 1,
            most: 1,
            picked: Vec::new(),
            warned: Vec::new(),
            blocked: Vec::new(),
            aim: None,
        },
    );
    legend.revision = 2;
    let mut client = client();
    client.handle(deciding(legend));
    let frame = client.frame(0);
    let band = find(frame, Role::Region, "prompt heading");
    let (left, top, right, bottom) = edges(frame, band);
    assert!(
        (centre(frame, band).x - WIDTH / 2.0).abs() < 2.0,
        "the band is centred across the table, not at {}",
        centre(frame, band)
    );
    let (text_left, text_top, text_right, text_bottom) =
        edges(frame, find(frame, Role::Text, LEGEND_RULE));
    assert!(
        left <= text_left && text_right <= right && top <= text_top && text_bottom <= bottom,
        "the question ({text_left}, {text_top})-({text_right}, {text_bottom}) lies inside the \
         band ({left}, {top})-({right}, {bottom})"
    );
    let submit = centre(frame, find(frame, Role::Button, "Submit 0"));
    assert!(
        submit.x > WIDTH * 0.75,
        "Submit stays in the dock, not at {submit}"
    );
}

/// The layout checks cannot tell a question in the dock from one over the table. The
/// controller must be able to pick either token by its position even though both have
/// the same name, and the opponent's token must stay unmarked.
#[test]
fn empower_jace_asks_over_the_table_and_picks_each_token_in_place() {
    use kit_frame::frame::StateBits;
    use vellum_protocol::prompt::{Click, Marked};
    use vellum_protocol::protocol::{Candidate, Counter, CounterView, Kind, Status};
    use vellum_protocol::script::{Mark, Subject};

    let mut board = ViewBuilder::new();
    let tokens = [(Side::YOU, 1), (Side::YOU, 5), (Side::OPPONENT, 3)].map(|(side, count)| {
        let token = board.card(ZoneName::Battlefield, side, "Jace Token");
        token.token = true;
        token.types = vec![CardType::Planeswalker];
        token.counters = vec![CounterView {
            kind: Counter::Loyalty,
            count,
        }];
        token.slot
    });
    let title = "Choose a Jace token to empower";
    let mut question = super::prompts::prompt(
        Purpose::EmpowerJace,
        title,
        Vec::new(),
        ShapeBody::Pick {
            tray: Vec::new(),
            least: 1,
            most: 1,
            picked: Vec::new(),
            warned: Vec::new(),
            blocked: Vec::new(),
            aim: None,
        },
    );
    question.marks = tokens[..2]
        .iter()
        .map(|&slot| Marked {
            on: Subject::Object { slot },
            mark: Mark::Eligible,
        })
        .collect();
    let candidates = tokens[..2]
        .iter()
        .map(|&slot| super::stack_targets::target("Jace Token", Candidate::Object { slot }))
        .collect();
    let Input::Update(mut update) = super::prompts::deciding(&board, question, candidates) else {
        unreachable!("deciding supplies an update")
    };
    let Status::Deciding { decision } = &mut update.view.status else {
        unreachable!("deciding supplies a decision")
    };
    decision.kind = Kind::ChooseObject;

    for (width, height, touch) in [(WIDTH, HEIGHT, false), (393.0, 759.0, true)] {
        let size = Size { width, height };
        let mut client = super::touch::client_in(*update.clone(), size, Insets::default());
        // The marks start to appear in the frame that first shows the prompt.
        client.frame(500_000_000);
        let frame = client.frame(1_500_000_000);
        let text = centre(frame, find(frame, Role::Text, title));
        if !touch {
            let heading = find(frame, Role::Region, "prompt heading");
            let (_, top, _, bottom) = edges(frame, heading);
            assert!(top <= text.y && text.y <= bottom);
        }
        let positions = tokens.map(|slot| {
            let card = frame
                .resolved
                .iter()
                .find(|e| e.role == Role::Card && e.id.0 == u32::from(slot.0))
                .expect("each token is visible");
            assert!(card.place.label().starts_with("battlefield."));
            assert_eq!(
                card.state.has(StateBits::ELIGIBLE),
                slot != tokens[2],
                "{size:?} {slot:?}"
            );
            bounds(card).centre()
        });
        for (&slot, at) in tokens[..2].iter().zip(positions) {
            let on = Subject::Object { slot };
            if touch {
                super::collapsed_row::tap(&mut client, at);
                assert_eq!(
                    super::collapsed_row::clicks(&mut client),
                    [Click::On { on }]
                );
            } else {
                assert_eq!(
                    super::prompts::press(&mut client, at),
                    Some(Click::On { on })
                );
            }
        }
    }
}

/// A question written across the table once stood at a fixed share of the window's height,
/// which put its words and band over the bottom of the opponent's creatures and hid their power
/// and toughness. Arena writes it in the gap between the two creature rows
/// (`UrGalw_f35w 57:17.0`). The generic checks leave out text over the table's cards, since a
/// long question may have to lie on them, so this asserts that a one-line question does not.
#[test]
fn a_one_line_question_stands_between_the_creature_rows() {
    let mut builder = ViewBuilder::new();
    for side in [Side::YOU, Side::OPPONENT] {
        for index in 0..5 {
            let creature = builder.card(ZoneName::Battlefield, side, &format!("Dandân {index}"));
            creature.types = vec![CardType::Creature];
        }
    }
    for (width, height) in [(1600.0, 900.0), (1440.0, 900.0), (1728.0, 1117.0)] {
        let question = super::prompts::prompt(
            Purpose::MayShuffle,
            "Shuffle?",
            vec![
                prompt_button(ButtonId::Option { index: 0 }, "Take Action", true),
                prompt_button(ButtonId::Option { index: 1 }, "Decline", false),
            ],
            ShapeBody::YesNo {
                about: Vec::new(),
                places: None,
            },
        );
        let mut client = client();
        client.handle(Input::Device(DeviceInput::Surface {
            size: Size { width, height },
            scale: 2.0,
            safe_area: Insets::default(),
        }));
        client.handle(super::prompts::deciding(&builder, question, Vec::new()));
        client.frame(0);
        let frame = client.frame(5_000_000_000);
        let row = |place: &str| {
            let cards: Vec<_> = frame
                .resolved
                .iter()
                .filter(|element| element.role == Role::Card && element.place.label() == place)
                .map(bounds)
                .collect();
            assert_eq!(cards.len(), 5, "{place} holds the five creatures");
            cards
        };
        let theirs = row("battlefield.theirs.creatures")
            .iter()
            .map(|card| card.bottom())
            .fold(f32::MIN, f32::max);
        let yours = row("battlefield.yours.creatures")
            .iter()
            .map(|card| card.y)
            .fold(f32::MAX, f32::min);
        let (_, top, _, bottom) = edges(frame, find(frame, Role::Text, "Shuffle?"));
        assert!(
            theirs <= top && bottom <= yours,
            "{width}x{height}: the question ({top} to {bottom}) lies between the opponent's \
             creatures, which end at {theirs}, and the viewer's, which start at {yours}"
        );
    }
}

/// A sacrifice prompt's question stands in the dock, where its one line was wider than the buttons
/// and reached left over the planeswalkers at the end of the viewer's back row, with nothing
/// behind its letters. It wraps right of the row, and where a full row leaves it no room it has
/// the heading's dark band. The interface check "bare words" holds this on every frame of a
/// recording. No recording has a row that fills the table, so this plays rows of each length.
///
/// The question of an X stands over a stepper wider than the buttons. It was made narrow enough
/// for the room beside the row, but at the dock's left edge, where it still lay on the row.
#[test]
fn a_question_in_the_dock_clears_the_back_row_or_has_a_band() {
    let sacrifice = super::prompts::prompt(
        Purpose::Sacrifice,
        "Sacrifice a creature or a planeswalker.",
        vec![
            prompt_button(ButtonId::Confirm, "Submit 0", true),
            prompt_button(ButtonId::Cancel, "Cancel", false),
        ],
        ShapeBody::Pick {
            tray: Vec::new(),
            least: 1,
            most: 1,
            picked: Vec::new(),
            warned: Vec::new(),
            blocked: Vec::new(),
            aim: None,
        },
    );
    question_clears_the_back_row("Sacrifice a creature or a planeswalker.", &sacrifice);
    // The second is as long as a translation can be, so it is set in the compact type.
    for asks in [
        "Select a value for X.",
        "Select a value for X, from zero to seven of your mana.",
    ] {
        let number = super::prompts::prompt(
            Purpose::X,
            asks,
            vec![
                prompt_button(ButtonId::Confirm, "Pay", true),
                prompt_button(ButtonId::Cancel, "Cancel", false),
            ],
            ShapeBody::Number {
                range_max: None,
                values: (0..=7).collect(),
                value: 2,
                detail: None,
                symbols: Vec::new(),
            },
        );
        question_clears_the_back_row(asks, &number);
    }
}

fn question_clears_the_back_row(asks: &str, question: &vellum_protocol::prompt::PromptView) {
    use kit_frame::frame::StateBits;
    let mut outcomes = [0; 2];
    for (width, height) in [(1600.0, 900.0), (1440.0, 900.0), (1024.0, 640.0)] {
        for count in 0..=12 {
            let mut builder = ViewBuilder::new();
            for index in 0..count {
                let walker = builder.card(
                    ZoneName::Battlefield,
                    Side::YOU,
                    &format!("Planeswalker {index}"),
                );
                walker.types = vec![CardType::Planeswalker];
            }
            let mut client = client();
            client.handle(Input::Device(DeviceInput::Surface {
                size: Size { width, height },
                scale: 2.0,
                safe_area: Insets::default(),
            }));
            client.handle(super::prompts::deciding(
                &builder,
                question.clone(),
                Vec::new(),
            ));
            client.frame(0);
            let frame = client.frame(5_000_000_000);
            let words = find(frame, Role::Text, asks);
            let banded = frame.resolved[words].state.has(StateBits::PAINTED);
            let clear = frame
                .lines
                .iter()
                .filter(|line| line.element as usize == words)
                .all(|line| {
                    !frame.resolved.iter().any(|card| {
                        card.role == Role::Card
                            && kit_scene::hit::intersection(line.rect, bounds(card)).is_some()
                    })
                });
            assert!(
                clear || banded,
                "{width}x{height} with {count} planeswalkers: {asks:?} lies on a card with \
                 no band"
            );
            assert!(
                count > 0 || !banded,
                "{width}x{height}: a question over the bare table has no band"
            );
            outcomes[usize::from(banded)] += 1;
        }
    }
    assert!(
        outcomes.iter().all(|&count| count > 0),
        "both a clear and a banded question were laid out, not {outcomes:?}"
    );
}

const CONVOKE: &str = "Tap creatures to Convoke ({B/G}{B/G})";

/// A hybrid symbol in a heading drew its letters "B/G" in one disc, so the cost text ran out
/// of the disc and was cut off (the Convoke heading of a Hogaak game). A text tree lists the
/// string whether or not the symbols are whole, so this reads the frame's draws: each hybrid
/// symbol is two discs, one of each colour, and every disc lies inside the heading's line.
#[test]
fn hybrid_symbols_in_a_heading_are_drawn_as_whole_discs_on_the_line() {
    use kit_base::tokens::symbol;
    use kit_frame::frame::Material;

    let mut convoke = testing::prompt(
        Purpose::LegendRule,
        CONVOKE,
        vec![prompt_button(ButtonId::Decline, "Cancel", false)],
        ShapeBody::Pick {
            tray: Vec::new(),
            least: 0,
            most: 1,
            picked: Vec::new(),
            warned: Vec::new(),
            blocked: Vec::new(),
            aim: None,
        },
    );
    convoke.revision = 2;
    let mut client = client();
    client.handle(deciding(convoke));
    let frame = client.frame(0);
    let (_, line_top, _, line_bottom) = edges(frame, find(frame, Role::Text, CONVOKE));
    let discs: Vec<_> = frame
        .draws
        .iter()
        .filter(|draw| draw.material == Material::Panel as u8)
        .filter(|draw| [symbol::B, symbol::G].contains(&draw.tint))
        .collect();
    let of = |colour: [u8; 4]| discs.iter().filter(|draw| draw.tint == colour).count();
    assert_eq!(
        (of(symbol::B), of(symbol::G)),
        (2, 2),
        "each of the two {{B/G}} symbols is a black disc and a green disc"
    );
    for disc in discs {
        let clip = frame.view_projection
            * glam::Vec4::new(disc.model[3], disc.model[7], disc.model[11], 1.0);
        let y = f32::midpoint(1.0, -clip.y / clip.w) * HEIGHT;
        assert!(
            line_top <= y && y <= line_bottom,
            "a disc centred at y {y} lies on the heading's line ({line_top}, {line_bottom})"
        );
    }
}

/// The tree keeps a button's whole name even when the last line lost its mana symbol.
/// Check the painted disc and the positions of the costs against the actual choices.
#[test]
fn choice_costs_are_drawn_with_their_faces() {
    use kit_base::tokens::symbol;
    use kit_frame::frame::Material;

    let mut page = super::focus_look::story("story/game_table/choice-offspring");
    let frame = page.frame();
    let (left, top, right, bottom) = edges(frame, find(frame, Role::Text, "with offspring {4}"));
    assert!(
        frame.draws.iter().any(|draw| {
            if draw.material != Material::Panel as u8 || draw.tint != symbol::GENERIC {
                return false;
            }
            let clip = frame.view_projection
                * glam::Vec4::new(draw.model[3], draw.model[7], draw.model[11], 1.0);
            let x = f32::midpoint(1.0, clip.x / clip.w) * 2560.0;
            let y = f32::midpoint(1.0, -clip.y / clip.w) * 1440.0;
            (left..=right).contains(&x) && (top..=bottom).contains(&y)
        }),
        "the generic mana disc is on the offspring line"
    );

    let mut page = super::focus_look::story("story/game_table/choice-loyalty");
    let frame = page.frame();
    let costs = ["+1", "−3"].map(|cost| {
        let label = centre(frame, find(frame, Role::Text, cost));
        let name = format!("Teferi, Time Raveler: {cost}");
        let button = centre(frame, find(frame, Role::Button, &name));
        assert!((label.x - button.x).abs() < 1.0);
        label.y
    });
    assert!((costs[0] - costs[1]).abs() < 1.0);
}

/// A way with no caption of its own once had "Cast Thundertrap Trainer" as a heading over
/// "with offspring {4}". At a large text size the heading shrank to fit its card, so the line
/// under it was larger. The generic heading check skips text inside an enabled button, so
/// this compares the sizes itself.
#[test]
fn a_long_card_name_is_not_a_heading_smaller_than_its_way() {
    use app_client::settings::FontScale;

    let mut page =
        super::focus_look::story_at("story/game_table/choice-offspring", FontScale::Percent150);
    page.client_mut()
        .handle(Input::Device(DeviceInput::Surface {
            size: Size {
                width: WIDTH,
                height: HEIGHT,
            },
            scale: 2.0,
            safe_area: Insets::default(),
        }));
    page.still();
    let frame = page.frame();
    let way = find(frame, Role::Text, "with offspring {4}");
    let size = |element: usize| {
        (frame.lines.iter())
            .filter(|line| line.element as usize == element)
            .map(|line| line.size)
            .fold(0.0, f32::max)
    };
    let parent = frame.resolved[way].parent;
    for (element, other) in frame.resolved.iter().enumerate() {
        if element != way && other.role == Role::Text && other.parent == parent {
            assert!(size(element) > size(way), "the heading is the larger line");
        }
    }
}

/// Reachability alone cannot tell if the client sent the other option's index.
#[test]
fn choice_buttons_send_the_recorded_options() {
    use super::flat_layer::pointer;
    use app_client::command::SessionCommand;
    use kit_ui::input::PointerPhase;
    use vellum_protocol::prompt::Click;

    let first = ButtonId::Option { index: 1 };
    let second = ButtonId::Option { index: 2 };
    for (story, label, button) in [
        ("choice-offspring", "Cast Thundertrap Trainer", first),
        (
            "choice-offspring",
            "Cast Thundertrap Trainer with offspring {4}",
            second,
        ),
        ("choice-offspring", "Cancel", ButtonId::Decline),
        ("choice-loyalty", "Teferi, Time Raveler: +1", first),
        ("choice-loyalty", "Teferi, Time Raveler: −3", second),
        ("choice-loyalty", "Cancel", ButtonId::Decline),
        (
            "choice-modes",
            "Flame of Anor deals 5 damage to target creature.",
            ButtonId::Option { index: 0 },
        ),
        ("choice-modes", "Done", ButtonId::Confirm),
        ("choice-modes", "Cancel", ButtonId::Cancel),
    ] {
        let mut page = super::focus_look::story(&format!("story/game_table/{story}"));
        let frame = page.frame();
        let at = centre(frame, find(frame, Role::Button, label));
        let client = page.client_mut();
        client.handle(pointer(PointerPhase::Down, at));
        client.handle(pointer(PointerPhase::Up, at));
        let command = client.next_command();
        match command {
            Some(SessionCommand::Cancel(decision)) if button == ButtonId::Cancel => {
                assert_eq!(decision.seq, 92);
            }
            Some(SessionCommand::Click(request)) if button != ButtonId::Cancel => {
                assert_eq!(request.click, Click::Button { button }, "{story} {label}");
            }
            other => panic!("{story} {label} sent {other:?}"),
        }
    }
}

/// Arena writes a target's instruction across the middle of the table (`IACoyoys7w8` 6:43.5),
/// and the view lists Cancel before Submit, and the desktop dock stacks its buttons bottom first,
/// which once put a disabled "Submit 0" over Cancel. Arena has Cancel on top
/// (`wfp-8kqgsgk` 14:27). The generic checks have no notion of which of two clear,
/// reachable buttons comes first, so this compares their places.
#[test]
fn a_target_prompt_asks_mid_table_and_stacks_cancel_above_a_disabled_submit() {
    let mut submit = prompt_button(ButtonId::Confirm, "Submit 0", false);
    submit.enabled = false;
    let mut target = testing::prompt(
        Purpose::Target,
        "Target a player.",
        vec![prompt_button(ButtonId::Cancel, "Cancel", false), submit],
        ShapeBody::Pick {
            tray: Vec::new(),
            least: 1,
            most: 1,
            picked: Vec::new(),
            warned: Vec::new(),
            blocked: Vec::new(),
            aim: None,
        },
    );
    target.revision = 2;
    let mut client = client();
    client.handle(deciding(target));
    let frame = client.frame(0);
    let (_, top, _, bottom) = edges(frame, find(frame, Role::Region, "prompt heading"));
    let asks = centre(frame, find(frame, Role::Text, "Target a player."));
    assert!(
        top <= asks.y && asks.y <= bottom,
        "the instruction at {asks}"
    );
    let cancel = centre(frame, find(frame, Role::Button, "Cancel"));
    let submit = centre(frame, find(frame, Role::Button, "Submit 0"));
    assert!(
        cancel.y < submit.y,
        "Cancel at {cancel} stands over Submit at {submit}"
    );
}
