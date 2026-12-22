//! Where a prompt's question is written on the desktop table: across the middle over the
//! prompt heading's dark band, or in the lower-right dock.

use vellum_protocol::prompt::{ButtonId, Purpose, ShapeBody};
use vellum_protocol::testing;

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
