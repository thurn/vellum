use super::Inputs;
use game_table::words::Words;
use kit_base::tokens::{color, gradient, shadow, size, space, type_style};
use kit_ui::element::{
    Align, Element, Justify, Position, Shadow, Shown, column, holder, row, text,
};
use vellum_messages::Msg;
use vellum_protocol::protocol::Side;
use vellum_protocol::script::Notice;

use crate::art::{self, turn};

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
        Notice::JoinedTotal { total, .. } => {
            let total = i64::try_from(*total).unwrap_or(i64::MAX);
            chosen_pill(&words.format(&Msg::prompt_pay_up_to_total(total)))
        }
        Notice::Coin { player, won, .. } => {
            let who = who(*player);
            let result = if *won {
                Msg::hud_notices_coin_won(who)
            } else {
                Msg::hud_notices_coin_lost(who)
            };
            coin_banner(input, &result, max_width)
        }
        Notice::CoinFace {
            player,
            heads,
            about,
            ..
        } => {
            let who = who(*player);
            let result = match (heads, about) {
                (true, None) => Msg::hud_notices_coin_heads(who),
                (false, None) => Msg::hud_notices_coin_tails(who),
                (true, Some(card)) => Msg::hud_notices_coin_heads_for(who, card.as_str()),
                (false, Some(card)) => Msg::hud_notices_coin_tails_for(who, card.as_str()),
            };
            coin_banner(input, &result, max_width)
        }
        Notice::DieRoll { sides: 20, .. } => die(),
        // "Rolled 4 (d6)": a d20 is the only die Vellum draws.
        Notice::DieRoll { sides, result, .. } => banner(Msg::hud_notices_rolled(
            result.to_string().as_str(),
            i64::from(*sides),
        )),
        Notice::RingTempts { .. } => banner(Msg::hud_notices_ring_tempts()),
        Notice::Prize { .. } => banner(Msg::hud_notices_prize()),
        Notice::Game { number } => banner(Msg::hud_notices_game(i64::from(*number))),
    }
}

/// The banner of a coin that has landed: the card that flipped it, over how it came up.
fn coin_banner(input: &Inputs<'_>, result: &Msg, max_width: f32) -> Element {
    let title = input.coin_source().map_or_else(
        || input.words.format(&Msg::hud_notices_coin_flip()),
        str::to_owned,
    );
    notice_banner(&title, Some(&input.words.format(result)), max_width)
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

/// A coin lying flat, whose disc turns as it is tossed.
pub(super) fn coin() -> Element {
    let disc = row()
        .width(size::TOSSED_COIN)
        .height(size::TOSSED_COIN)
        .radius(size::TOSSED_COIN / 2.0)
        .background_image(vec![gradient::TOSSED_COIN])
        .box_shadow(shadow::TOSSED_COIN.to_vec());
    holder().child(disc)
}

/// A d20, which the float that shows it turns as it is thrown.
fn die() -> Element {
    let mut die = holder().width(art::die::SIZE).height(art::die::SIZE);
    die.shows = Some(Shown::Layers(art::die::artwork()));
    die
}

/// The face of a settled d20, with its modified result and applicable row if present.
pub(super) fn die_result(
    result: i64,
    natural: Option<u8>,
    result_row: Option<[u8; 2]>,
    words: &Words,
) -> Element {
    let modified = natural.map(|_| words.format(&Msg::hud_notices_die_modified(result)));
    let row = result_row.map(|[low, high]| {
        let range = match high {
            u8::MAX => format!("{low}+"),
            high if low == high => low.to_string(),
            _ => format!("{low}–{high}"),
        };
        words.format(&Msg::hud_notices_die_row(range))
    });
    column()
        .background([0; 4])
        .border(([0; 4], 0.0))
        .align_items(Align::Center)
        .child(
            text(&natural.map_or(result, i64::from).to_string())
                .style(type_style::DIE_RESULT)
                .color(color::TURN_BANNER_TITLE)
                .drop_shadow(vec![Shadow::new(0.0, 2.0, 2.0, [0, 0, 0, 230])]),
        )
        .children(modified.as_deref().map(die_detail))
        .children(row.as_deref().map(die_detail))
}

fn die_detail(words: &str) -> Element {
    text(words)
        .color(color::GOLD)
        .drop_shadow(vec![Shadow::new(0.0, 2.0, 2.0, [0, 0, 0, 255])])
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
