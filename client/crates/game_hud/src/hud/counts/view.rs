use std::fmt::Write as _;

use super::{GAIN_CLEARANCE, LifeLook, Message};
use game_art::badges::{compact_signed, compact_unsigned};
use game_table::words::Words;
use glam::Vec2;
use kit_base::tokens::{color, size, type_style};
use kit_frame::frame::Role;
use kit_ui::element::{Align, Element, Justify, Span, TextAlign, floats, holder, text};
use kit_ui::layout::Layer;
use vellum_messages::Msg;
use vellum_protocol::protocol::{ManaPool, Side};

/// Where the left edge of a life change goes so that it doesn't cross the card inspector, or
/// none when its place is clear of it. `corner` and `change` are the change's box as sampled,
/// `drift` is how far that sample has risen or fallen and `rise` is how far it goes in all. The
/// whole of that travel is compared, so the number keeps one column for as long as it shows.
pub(super) fn beside_inspector(
    layer: &Layer,
    (corner, change): (Vec2, Vec2),
    (drift, rise): (f32, f32),
) -> Option<f32> {
    // The inspector's float is placed by its own corner, with no anchor to follow.
    let inspector = layer.float_rect_now(floats::INSPECTOR, |_| None)?;
    let start = corner.y - drift;
    let crosses = corner.x < inspector.right()
        && inspector.x < corner.x + change.x
        && start - rise < inspector.bottom()
        && inspector.y < start + change.y + rise;
    crosses.then(|| {
        let left = inspector.x - GAIN_CLEARANCE - change.x;
        if left >= 0.0 {
            left
        } else {
            inspector.right() + GAIN_CLEARANCE
        }
    })
}

/// A player's life total, if any: a player element that shows the number, named for whose it
/// is and the number, as "You 20", so that the tree's line for it says both. As a `target`, a
/// press on it clicks the open prompt on the player, as the web interface's `PlayerTarget`
/// (`ui/src/stage/PromptBar.tsx`) does.
///
/// On the desktop it is the web's `.life-orb-total`, large and bold in the cream of
/// `color::LIFE`; the phone's smaller orb keeps the prompt's title size. A float's top element
/// is drawn on a panel unless it says otherwise, and the total stands on its orb with none.
pub(super) fn life_total(
    side: Side,
    life: i64,
    (target, passes, look): (bool, bool, LifeLook),
) -> Element {
    let mut element = Element::new(Role::Player)
        .name(&format!("{} {life}", whose(side)))
        .style(look.style.style())
        .text_align(TextAlign::Center)
        .max_width(look.max_width())
        .color(color::LIFE)
        .background([0; 4])
        .border(([0; 4], 0.0));
    // Large life totals shrink to stay inside the orb's dark core so they do not run over the
    // bezel or adjacent player counter badges.
    element.style.fit = true;
    element.style.fit_least = look.fit_least();
    // A total the prompt can pick is a touch target as large as an icon button, the phone's
    // least, centred on the orb as the total is, so the orb around it still takes no press.
    // Any other total on the game screen lets the pointer through, as the orb does, to a card
    // of the phone's hand that stands behind it.
    if target {
        element = element
            .on_press(Message::Target(side))
            .min_width(size::ICON_BUTTON)
            .min_height(size::ICON_BUTTON);
    } else {
        element = element.passes(passes);
    }
    element.text = Some(compact_signed(life));
    element
}

/// One compact symbol and its count for each color of unspent mana. Both seats show each
/// count, including one (Arena, `2VW6ZzmS8U4 1:39.75`, `tovCPHl-gOM 44:02.8` and
/// `IACoyoys7w8 37:32.6`). Its name in the tree starts with whose it is, as "You {U}2", so that
/// two seats holding the same mana have names of their own.
///
/// How much of the mana snow sources made, which alone pays {S}, follows as a small {S} and its
/// count. That mana is in the counts of its colors too, so its symbol is no larger than a count: it
/// reads as a note on the pool, not as more mana.
pub(super) fn pool_text(side: Side, pool: ManaPool, max_width: f32) -> Element {
    // The name is a tree label for tests and tools, not text a player reads.
    let kept = pool.kept;
    let name = format!(
        "{} {}{}",
        whose(side),
        mana(pool),
        if kept { " kept" } else { "" }
    );
    // Mana that isn't lost as the step ends, such as firebending's, is drawn in the gold of a
    // plaque, so it reads as set apart from mana that empties then.
    let ink = if kept {
        kit_base::tokens::badge::PLAQUE_GOLD
    } else {
        color::LIFE
    };
    // A pool this narrow has one kind on each line. Three lines with the usual gap reach the
    // prompt's heading under the opponent's pool on the smallest phone at 150% text.
    let lines = entries(pool).chain(snow(pool)).count();
    let crowded = max_width < size::FLOATING_MANA_WIDTH && lines > 2;
    holder()
        .name(&name)
        .gap(if crowded {
            size::POOL_LINE_GAP
        } else {
            size::POOL_GAP
        })
        .max_width(max_width)
        .wrap(true)
        .justify_content(Justify::End)
        .align_items(Align::Center)
        .passes(true)
        .children(entries(pool).chain(snow(pool)).map(|(count, symbol)| {
            let words = format!("{{{symbol}}}{}", compact_unsigned(count));
            // The count is the text's own style and the symbol a span over it: a symbol is
            // centered on the capital letters of the text's own style, so this centers it on
            // the count's digits.
            let mut entry = text(&words)
                .style(type_style::POOL_COUNT)
                .color(ink)
                .shrink(0.0);
            entry.spans.push(Span {
                range: 0..3,
                style: if symbol == SNOW {
                    type_style::POOL_COUNT
                } else {
                    type_style::FLOATING_MANA
                },
                color: None,
            });
            entry
        }))
}

/// The letter of the snow symbol {S}.
const SNOW: char = 'S';

/// How much of the mana in `pool` snow sources made, if any.
fn snow(pool: ManaPool) -> Option<(u64, char)> {
    (pool.snow > 0).then_some((u64::from(pool.snow), SNOW))
}

/// Each kind of mana in `pool`, with how much of it there is, in the order W, U, B, R, G and
/// then colorless, leaving out the kinds there is none of.
fn entries(pool: ManaPool) -> impl Iterator<Item = (u64, char)> {
    [
        (pool.white, 'W'),
        (pool.blue, 'U'),
        (pool.black, 'B'),
        (pool.red, 'R'),
        (pool.green, 'G'),
        (pool.colorless, 'C'),
    ]
    .into_iter()
    .filter(|&(count, _)| count > 0)
}

/// By how much `side`'s life total changed, with its sign, as "-1". Its name in the tree also
/// says whose total it is, as "Opponent -1", so that both players' changes, which stand side
/// by side in the tree, are told apart when both lose the same amount at once.
pub(super) fn life_change(side: Side, by: i64, words: &Words) -> Element {
    let mut element = text(&format!("{} {by:+}", whose(side)))
        .style(type_style::TITLE)
        // A float is a top-level element, which gets a panel unless its fill and border are
        // clear, as the life total's are. Without this the pop-up counts as painted over the
        // phase toggles it overlaps when the number is wide.
        .background([0; 4])
        .border(([0; 4], 0.0))
        .passes(true);
    element.text = Some(change_text(by, words));
    element
}

/// `by` with its sign, as the number that floats up from a life total reads. The text is
/// formatted when the view is built, never per frame.
pub(super) fn change_text(by: i64, words: &Words) -> String {
    let magnitude = by.unsigned_abs();
    if magnitude >= 10_000 {
        let compact = compact_unsigned(magnitude);
        return if by < 0 {
            format!("-{compact}")
        } else {
            format!("+{compact}")
        };
    }
    let how_much = i64::try_from(magnitude).unwrap_or(i64::MAX);
    words.format(&if by < 0 {
        Msg::hud_counts_loss(how_much)
    } else {
        Msg::hud_counts_gain(how_much)
    })
}

/// Whose life total the element named `name` by [`life_total`] is: the inverse of its naming,
/// kept beside it so that a press on a total never depends on its words elsewhere.
pub fn life_side(name: &str) -> Option<Side> {
    let (owner, life) = name.rsplit_once(' ')?;
    life.parse::<i64>().ok()?;
    (0..6).map(Side::new).find(|&side| whose(side) == owner)
}

/// Whose total an element shows, in its name: each opponent past the first is numbered by the
/// side they sit at, so that each total has a name of its own.
fn whose(side: Side) -> &'static str {
    match side.index() {
        0 => "You",
        1 => "Opponent",
        2 => "Opponent 2",
        3 => "Opponent 3",
        4 => "Opponent 4",
        _ => "Opponent 5",
    }
}

/// Unspent mana as text, the part of a pool's name in the tree after whose it is, as "{U}2 {G}1",
/// or "{U}2 {S}1" where a snow source made one of the two.
fn mana(pool: ManaPool) -> String {
    let mut out = String::new();
    for (count, symbol) in entries(pool).chain(snow(pool)) {
        if !out.is_empty() {
            out.push(' ');
        }
        let _ = write!(out, "{{{symbol}}}{count}");
    }
    out
}
