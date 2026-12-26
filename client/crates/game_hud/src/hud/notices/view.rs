use super::Inputs;
use game_table::words::Words;
use kit_base::tokens::{color, gradient, size, space, type_style};
use kit_frame::frame::Role;
use kit_ui::element::{Align, Element, Justify, Position, Shadow, Shown, column, holder, text};
use kit_ui::widgets::icons;
use vellum_messages::Msg;
use vellum_protocol::protocol::Side;
use vellum_protocol::script::Notice;

use crate::art::{day_night, turn};

/// What the notice shows, with names from the table it is shown over.
pub(super) fn element(input: &Inputs<'_>) -> Element {
    let words = input.words;
    let max_width = banner_max_width(input.window_width);
    let banner = |title: Msg| notice_banner(&words.format(&title), None, max_width);
    match input.notice {
        Notice::Turn { active } => turn_banner(*active, input.turn_width, words),
        Notice::Scry { top, bottom, .. } => {
            pill(&words.format(&Msg::hud_notices_scry(i64::from(*top), i64::from(*bottom))))
        }
        Notice::Surveil { top, graveyard, .. } => pill(&words.format(&Msg::hud_notices_surveil(
            i64::from(*top),
            i64::from(*graveyard),
        ))),
        Notice::TopOrBottom { from_top, .. } => pill(&words.format(&match from_top {
            Some(n) => Msg::hud_notices_top(i64::from(*n)),
            None => Msg::hud_notices_bottom(),
        })),
        Notice::Chosen { value, .. } => chosen_pill(value),
        Notice::Coin { player, won, .. } => {
            let title = input.coin_source().map_or_else(
                || words.format(&Msg::hud_notices_coin_flip()),
                str::to_owned,
            );
            let who = who(*player);
            let result = if *won {
                Msg::hud_notices_coin_won(who)
            } else {
                Msg::hud_notices_coin_lost(who)
            };
            notice_banner(&title, Some(&words.format(&result)), max_width)
        }
        // "Rolled 14 (d20)". A d20 shows its die above the
        // words, which is the one die Vellum draws (Arena shows no die for its rolls).
        Notice::DieRoll { sides, result, .. } => {
            let words = words.format(&Msg::hud_notices_rolled(
                result.to_string().as_str(),
                i64::from(*sides),
            ));
            if *sides == 20 {
                die_banner(&words)
            } else {
                notice_banner(&words, None, max_width)
            }
        }
        Notice::RingTempts { .. } => banner(Msg::hud_notices_ring_tempts()),
        Notice::DayNight { now } => day_night::emblem(*now),
        Notice::Game { number } => banner(Msg::hud_notices_game(i64::from(*number))),
    }
}

/// The turn banner's dark band, with circles and glow tinted for the active player.
pub(super) fn turn_banner(side: Side, width: f32, words: &Words) -> Element {
    let mut edge = turn::tint(side);
    edge[3] = 89;
    let mut glow = edge;
    glow[3] = 140;
    let title = words.format(&match side {
        Side::YOU => Msg::hud_notices_your_turn(),
        _ => Msg::hud_notices_opponent_turn(Msg::hud_notices_opponent()),
    });
    let band = holder()
        .name("turn banner band")
        .position(Position::Absolute)
        .inset([
            Some((turn::SIZE - size::TURN_BANNER_BAND_HEIGHT) / 2.0),
            None,
            None,
            Some(0.0),
        ])
        .width(width)
        .height(size::TURN_BANNER_BAND_HEIGHT)
        .background_image(vec![gradient::TURN_BANNER_BAND])
        .box_shadow(vec![
            Shadow::new(0.0, -1.0, 0.0, edge),
            Shadow::new(0.0, 1.0, 0.0, edge),
        ]);
    let mut circles = holder()
        .name("turn banner circles")
        .position(Position::Absolute)
        .inset([Some(0.0), None, None, Some((width - turn::SIZE) / 2.0)])
        .width(turn::SIZE)
        .height(turn::SIZE);
    circles.shows = Some(Shown::Layers(turn::artwork(side)));
    column()
        .background([0; 4])
        .border(([0; 4], 0.0))
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .width(width)
        .height(turn::SIZE)
        .child(band)
        .child(circles)
        .child(
            text(&title)
                .style(type_style::TURN_BANNER_TITLE)
                .color(color::TURN_BANNER_TITLE)
                .drop_shadow(vec![
                    // Text shadows use blur radii. The flat layer takes drop-shadow deviations.
                    Shadow::new(0.0, 0.0, size::TURN_BANNER_TITLE_GLOW_BLUR, glow),
                    Shadow::new(0.0, 2.0, 2.0, [0, 0, 0, 230]),
                ]),
        )
}

/// "You" or "Opponent", as a banner names a player.
fn who(side: Side) -> Msg {
    match side {
        Side::YOU => Msg::hud_notices_you(),
        _ => Msg::hud_notices_opponent(),
    }
}

/// Maximum width of a notice banner inside a window of `window_width` points, leaving a
/// margin on each side.
fn banner_max_width(window_width: f32) -> f32 {
    (window_width - 2.0 * space::M).max(0.0)
}

/// A notice banner constrained to `max_width`, clamping long titles and details to two lines
/// with an ellipsis so they stay inside the window.
fn notice_banner(title: &str, detail: Option<&str>, max_width: f32) -> Element {
    let inner = (max_width - 2.0 * space::L).max(0.0);
    let title = text(title)
        .style(type_style::TITLE)
        .max_width(inner)
        .line_clamp(2);
    let detail = detail.map(|words| text(words).max_width(inner).line_clamp(2));
    banner(title, detail, Some(max_width))
}

/// A banner of a d20's result: the die's face, then the words.
fn die_banner(words: &str) -> Element {
    let side = f32::from(icons::D20_SIDE);
    let mut die = Element::new(Role::Icon)
        .name("d20")
        .width(side)
        .height(side)
        .color(color::TURN_BANNER_TITLE);
    die.shows = Some(Shown::Icon(icons::D20, icons::D20_SIDE));
    let title = column()
        .align_items(Align::Center)
        .gap(space::S)
        .child(die)
        .child(text(words).style(type_style::TITLE));
    banner(title, None, None)
}

/// A banner with `title` in the title style, and `detail` below it if any.
pub fn step_banner(title: &str, detail: Option<&str>) -> Element {
    banner(text(title).style(type_style::TITLE), detail.map(text), None)
}

/// A banner: `title` above `detail`, centred, on a panel.
fn banner(title: Element, detail: Option<Element>, max_width: Option<f32>) -> Element {
    let mut panel = column()
        .align_items(Align::Center)
        .padding(space::L)
        .gap(space::S)
        .radius(space::M)
        .child(title)
        .children(detail);
    if let Some(width) = max_width {
        panel = panel.max_width(width);
    }
    panel
}

/// What a player chose while a spell or ability resolved, such as a land type: a pill like the
/// others but in the title style, since the word is what the player needs to read.
fn chosen_pill(words: &str) -> Element {
    column()
        .align_items(Align::Center)
        .padding(space::M)
        .radius(space::M)
        .child(text(words).style(type_style::TITLE))
}

/// A pill: `words` on a small rounded panel.
fn pill(words: &str) -> Element {
    column()
        .align_items(Align::Center)
        .padding(space::M)
        .radius(space::M)
        .child(text(words))
}
