//! The prompt shape `Split`: cards dealt out between two piles, such as a scry's top and bottom
//! of the library. The two piles are held up in the tray (`table::tray_layout`) as two boxes
//! side by side, each under the session's name for it, as the web interface's `TrayUnder`
//! (`ui/src/stage/Tray.tsx`) draws them. A click on a card sends it to the other pile, and a
//! card carried into a box is dropped there before the card it was let go in front of
//! (`Client::drop_held`). Which cards may move, and where each lies after a click, is the
//! session's: its reply is drawn.
//!
//! Cards picked out of the library from among the rest lie in one fan with no boxes, the picked
//! ones marked by the prompt. Cards put back from the hand onto the library lie as the library
//! and the hand, and their piles' boxes are drawn with their names and no edges, as the web's
//! `TrayPiles` draws them; the table draws the library's card backs under the cards on it.
//!
//! Cards ordered on the library in one pile, Arena's "Order Cards" ("Drag cards to order them on
//! top of your library.", `Qrd11-wXZrk 8:04.0`), lie in one box with no name over it, the
//! bottom card at the left and the top card at the right, as the session lists them. The
//! session's words for the row's ends, "Bottom" and "Top" (`words.piles`), are written under
//! the box's left and right ends, as Arena writes them.
//!
//! A scry's cards, Arena's scry screen (`SN9QFe2kM4Y 29:18.5`), lie in one row in one box with
//! the library's card back among them (`TrayKind::Scry`): the cards left of it go to the
//! bottom and those right of it stay on top, the rightmost on top of all. The box has no name
//! over it, and the piles' names, "BOTTOM" and "TOP", are written under its left and right
//! ends.
//!
//! Cards separated into a face-down pile and a face-up pile, Arena's "Divide Cards Into Piles"
//! (`QPaMM489gGE 1:02:44`), lie in one box over the other (`TrayKind::Stacked`), with no names on
//! them.
//!
//! The flat layer is drawn over the table, so a box is its rim and its name alone, and lets the
//! pointer through to the cards in it: the web's translucent fill would cover them.

use crate::prompts::{Piles, feature::Details, tray};
use glam::Vec2;
use vellum_protocol::prompt::{PromptView, ShapeBody};
use vellum_protocol::protocol::ObjectId;

use crate::hud::HudIn;
use game_table::{profiles::Profile, table::tray_boxes};
use kit_base::geometry::Rect;
use kit_base::tokens::{color, size, type_style};
use kit_text::text::TypeStyle;
use kit_ui::element::{Anchor, Element, TextAlign, row, text};

/// The type of the pile names and of the words for a row's ends.
pub(in crate::prompts) fn label(input: &HudIn) -> TypeStyle {
    let space = input.profile.tray();
    let per_point = space.stage_height / input.window.size.height;
    TypeStyle {
        weight: 600,
        // `.stage-tray-label`'s `max(12px, calc(var(--heading) * 0.5))`.
        size: ((space.heading * 0.5).max(size::SPLIT_LABEL_LEAST) / per_point)
            .max(input.profile.data().checks.text_points.unwrap_or(0.0)),
        line_height: 1.0,
        ..type_style::BODY
    }
}

/// The type of the words for a row's ends: Arena writes "BOTTOM" and "TOP" under its scry's
/// box about as tall as the tray's heading (`SN9QFe2kM4Y 29:18.5`), twice its piles' names.
fn ends_label(input: &HudIn) -> TypeStyle {
    let space = input.profile.tray();
    let per_point = space.stage_height / input.window.size.height;
    let label = label(input);
    TypeStyle {
        weight: 700,
        size: (space.heading / per_point).max(label.size),
        ..label
    }
}

/// Where the words for the ends of a row on the library stand, under its box, or none where
/// `prompt` neither orders a pile nor scries. The prompt's words stand clear of it.
pub(crate) fn ends_area(prompt: &PromptView, input: &HudIn) -> Option<Rect> {
    let held = Piles::of(prompt)?;
    if tray::ordered_cards(prompt).is_none() && !held.scry() {
        return None;
    }
    let space = input.profile.tray();
    let size = input.window.size;
    let per_point = space.stage_height / size.height;
    let area = *tray_boxes(&held.held(None), space, size).first()?;
    // Arena's words stand in from the box's ends by about two thirds of the heading's height.
    let inset = space.heading * 0.7 / per_point; // scene-literals: 0.7 heading at SN9QFe2kM4Y 29:18.5.
    let style = ends_label(input);
    // Long labels can use space beside the box. Keep the strip centered over the box
    // as far as the window's safe area permits.
    let words = input.profile.data().hud.floating_prompt.map_or(0.0, |hud| {
        let words = (prompt.words.piles.iter())
            .map(|pile| hud.text_width(&input.words.format(pile), style.size * input.font_scale));
        words.sum::<f32>() + tray::ENDS_GAP
    });
    let gap = space.gap / per_point;
    let safe = input.window.safe_rect();
    let width = (area.width - 2.0 * inset).max(words).min(safe.width);
    let x = (area.x + (area.width - width) / 2.0).clamp(safe.x, safe.x + (safe.width - width));
    Some(Rect {
        x,
        y: area.bottom() + gap,
        width,
        height: style.size * input.font_scale,
    })
}

/// The strips that name the piles `prompt` holds up, at most two, each over its pile's cards.
/// A pile ordered on the library has none.
pub(crate) fn headings(prompt: &PromptView, profile: Profile<'_>) -> [Option<Rect>; 2] {
    let mut strips = [None; 2];
    let Some(held) = Piles::of(prompt) else {
        return strips;
    };
    if tray::ordered_cards(prompt).is_some() && !held.scry() {
        return strips;
    }
    let space = profile.tray();
    let size = profile.window().size;
    let height = space.heading * size.height / space.stage_height;
    let boxes = tray_boxes(&held.held(None), space, size);
    for (strip, area) in strips.iter_mut().zip(boxes) {
        *strip = Some(Rect { height, ..area });
    }
    strips
}

/// What the flat layer shows for `prompt`: the prompt bar, and a box round each pile's place in
/// the tray, its name in the strip over its cards; none for a fan, and none of their edges for
/// a put-back. A pile ordered on the library has no name over it, and the words for its row's
/// ends under it.
pub(super) fn view(prompt: &PromptView, input: &HudIn, bar: Element) -> Element {
    if crate::prompts::separates_permanents(prompt)
        && let ShapeBody::Split { piles } = &prompt.body
    {
        return bar
            .children(plates(input, piles))
            .children(public_plates(input));
    }
    let (ShapeBody::Split { piles }, Some(held)) = (&prompt.body, Piles::of(prompt)) else {
        return bar;
    };
    let space = input.profile.tray();
    let size = input.window.size;
    let per_point = space.stage_height / size.height;
    let heading = space.heading / per_point;
    let label = label(input);
    let ends_style = ends_label(input);
    let edged = !held.put_back();
    // The one pile left to order on the library (`Pile::cards`), or a scry's one row.
    let ordered = tray::ordered_cards(prompt).is_some() || held.scry();
    let boxes = tray_boxes(&held.held(None), space, size);
    let ends = ends_area(prompt, input).map(|area| {
        tray::ends(
            &prompt.words.piles,
            input.words,
            Vec2::new(area.x, area.y),
            area.width,
            ends_style,
        )
    });
    bar.children(
        held.pile_indices()
            .iter()
            .filter_map(|&index| Some((index, piles.get(index)?)))
            .zip(boxes)
            .map(|((index, pile), area)| {
                // A scry's one box holds both piles, and is named for the prompt.
                let pile_label = if held.scry() {
                    input.words.format(&prompt.title)
                } else {
                    input.words.format(&pile.label)
                };
                let unnamed = pile_label.is_empty();
                let mut pile_box = row()
                    .name(&if unnamed {
                        format!("pile {}", index + 1)
                    } else {
                        pile_label.clone()
                    })
                    .width(area.width)
                    .height(area.height)
                    .passes(true);
                if edged {
                    pile_box = (pile_box.border((color::TRAY_PILE_RIM, size::TRAY_PILE_BORDER)))
                        .radius(size::TRAY_PILE_RADIUS);
                }
                if !ordered && !unnamed {
                    pile_box = pile_box.child(
                        text(&pile_label)
                            .style(label)
                            .color(color::HEADING)
                            .text_align(TextAlign::Center)
                            .grow(1.0)
                            .height(heading),
                    );
                }
                pile_box.anchor = Some(Anchor::Point(Vec2::new(area.x, area.y), Vec2::ZERO));
                pile_box
            }),
    )
    .children(ends)
}

/// In the row viewer each permanent has its own plate again.
fn collapsed(input: &HudIn) -> Vec<(ObjectId, Vec<ObjectId>)> {
    use crate::inspect::Viewed;
    use game_table::table::{ROWS, row_slots};

    let mut groups = Vec::new();
    if let Some(view) = input.view {
        for side in input.sides() {
            for row in ROWS {
                if let Some(top) = input.rows.collapsed(side, row)
                    && input.viewing != Some(Viewed::Row { side, row })
                {
                    groups.push((top, row_slots(view, side, row)));
                }
            }
        }
    }
    groups
}

pub(super) fn details(input: &HudIn) -> Details {
    if input
        .prompt
        .is_some_and(crate::prompts::separates_permanents)
    {
        Details::Split(collapsed(input))
    } else {
        Details::None
    }
}

/// The same numbered plates as while separating, without the arrows that invite
/// moving a permanent. A collapsed row wears each number represented in it.
pub(in crate::prompts) fn public_piles(input: &HudIn) -> Vec<(ObjectId, [bool; 2])> {
    use vellum_protocol::protocol::DesignationView;
    let Some(view) = input.view else {
        return Vec::new();
    };
    // A player separating their permanents sees the piles made before theirs.
    let separating = input
        .prompt
        .is_some_and(crate::prompts::separates_permanents);
    if view.waiting_for.is_none() && !input.browser_hidden && !separating {
        return Vec::new();
    }
    let mut groups = None;
    let mut labels: Vec<(ObjectId, [bool; 2])> = Vec::new();
    for object in &view.objects {
        for designation in &object.designations {
            let DesignationView::PileChoice { first } = *designation else {
                continue;
            };
            let top = groups
                .get_or_insert_with(|| collapsed(input))
                .iter()
                .find(|(_, members)| members.contains(&object.slot))
                .map_or(object.slot, |(top, _)| *top);
            let i = usize::from(!first);
            if let Some((_, numbers)) = labels.iter_mut().find(|(slot, _)| *slot == top) {
                numbers[i] = true;
            } else {
                labels.push((top, [first, !first]));
            }
        }
    }
    labels
}

pub(in crate::prompts) fn public_plates(input: &HudIn) -> Vec<Element> {
    public_piles(input)
        .into_iter()
        .map(|(slot, numbers)| {
            plate(
                slot,
                numbers
                    .into_iter()
                    .enumerate()
                    .filter(|(_, shown)| *shown)
                    .map(|(i, _)| tag(&(i + 1).to_string())),
            )
        })
        .collect()
}

fn plates(input: &HudIn, piles: &[vellum_protocol::prompt::Pile]) -> Vec<Element> {
    let groups = collapsed(input);
    let mut plates = Vec::new();
    for (index, pile) in piles.iter().enumerate() {
        for &slot in &pile.cards {
            if !groups.iter().any(|(_, members)| members.contains(&slot)) {
                plates.push(plate(slot, [mark(input, piles, index)]));
            }
        }
    }
    for (top, members) in groups {
        let mut indices = piles
            .iter()
            .enumerate()
            .filter_map(|(index, pile)| {
                pile.cards
                    .iter()
                    .any(|slot| members.contains(slot))
                    .then_some(index)
            })
            .peekable();
        if indices.peek().is_some() {
            plates.push(plate(top, indices.map(|index| mark(input, piles, index))));
        }
    }
    plates
}

/// The plate follows its permanent, including when a row viewer brings it forward.
fn plate(slot: ObjectId, marks: impl IntoIterator<Item = Element>) -> Element {
    use crate::hud::anchors::anchor_target;
    use vellum_protocol::script::Subject;

    let mut plate = row().passes(true).children(marks);
    plate.anchor = Some(Anchor::Object(
        anchor_target(Subject::Object { slot }),
        Vec2::splat(0.5),
    ));
    plate
}

/// What a permanent's plate says of the pile it is in: the pile's label ("Left"), or its number
/// where it has none.
fn mark(input: &HudIn, piles: &[vellum_protocol::prompt::Pile], index: usize) -> Element {
    let label = input.words.format(&piles[index].label);
    if label.is_empty() {
        number(index)
    } else {
        tag(&label)
    }
}

fn tag(said: &str) -> Element {
    use kit_base::tokens::space;

    text(said)
        .style(type_style::BODY)
        .text_align(TextAlign::Center)
        .background(color::PANEL)
        .radius(space::S)
        .padding(space::S)
        .passes(true)
}

fn number(index: usize) -> Element {
    use kit_frame::frame::Role;
    use kit_ui::element::{Align, Shown, column};
    use kit_ui::widgets::icons::{SMALL_CHEVRON_SIDE, SPEED_DOWN_SMALL, SPEED_UP_SMALL};

    let mut arrow = Element::new(Role::Region)
        .width(f32::from(SMALL_CHEVRON_SIDE))
        .height(size::SMALL_SPEED_CHEVRON_STEP)
        .color(color::CYAN)
        .passes(true);
    let up = index == 0;
    let icon = if up { SPEED_UP_SMALL } else { SPEED_DOWN_SMALL };
    arrow.shows = Some(Shown::Icon(icon, SMALL_CHEVRON_SIDE));
    let number = tag(&(index + 1).to_string());
    let plate = column().align_items(Align::Center).passes(true);
    if up {
        plate.child(arrow).child(number)
    } else {
        plate.child(number).child(arrow)
    }
}
