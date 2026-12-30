//! Narrowing the phone's stacked prompt buttons where their words would not fit beside what
//! they stand next to.

use glam::Vec2;
use kit_base::geometry::Rect;
use kit_base::tokens::{size, space};
use kit_scene::hit::intersection;
use kit_ui::element::{Anchor, Element, holder};
use vellum_protocol::prompt::{ButtonId, PromptButton};

use super::pill::wrapped_lines;
use super::{Controls, PromptSlots, table_rows};
use crate::hud::placement_scene::PlacementScene;
use crate::hud::placement_scene::{Group, inset, rect};

/// A wide stepper can reach the life total from the row above Cancel on a short phone.
/// Use the dock for the stepper if Cancel fits above it beside the orb, or lower than the dock
/// where the window has room there.
pub(super) fn number_in_dock(
    slots: &PromptSlots,
    cancel: &PromptButton,
    controls: &Controls,
) -> Option<(Rect, Element)> {
    if cancel.id != ButtonId::Cancel {
        return None;
    }
    let scene = slots.scene?;
    let orb = scene.viewer_controls_bounds()?;
    let (width, height) = controls.size;
    let amount = controls
        .element
        .children
        .iter()
        .find(|button| button.primary)?;
    let min_width = width - amount.style.width? + size::ICON_BUTTON;
    let gap = slots.metrics.gap;
    let bottom = slots.dock_bottom();
    let right = slots.dock.right();
    let dock_height = slots.dock.height;
    let over = (bottom - dock_height - gap).min(slots.strip_top());
    intersection(rect(right - width, over - height, width, height), orb)?;

    let piles = scene.group(Group::Piles);
    let cancel_width = slots.label_width(cancel);
    // The stepper and Cancel over it, with the stepper's foot at `foot`, where both clear
    // the cards and the orb.
    let stacked = |foot: f32| {
        let stepper = right_of(
            rect(right - width, foot - height, width, height),
            piles.iter().copied(),
            gap,
        );
        let above = right_of(
            rect(
                right - cancel_width,
                stepper.y - gap - dock_height,
                cancel_width,
                dock_height,
            ),
            piles.iter().copied().chain([orb]),
            gap,
        );
        if stepper.width < min_width || above.width < slots.metrics.button_min_width {
            return None;
        }
        let blocked = [Group::YourRows, Group::TheirRows, Group::Stack]
            .into_iter()
            .flat_map(|group| scene.group(group))
            .chain([orb])
            .any(|obstacle| {
                intersection(stepper, obstacle).is_some() || intersection(above, obstacle).is_some()
            });
        (!blocked).then_some((stepper, above))
    };
    // A row of the viewer's permanents can reach down to the dock. The two then move down
    // past it, as little as clears it.
    let floor = slots.lowest_foot(bottom);
    let (stepper, above) = std::iter::successors(Some(bottom), |foot| {
        (*foot < floor).then(|| (foot + gap).min(floor))
    })
    .find_map(stacked)?;
    let mut cancel = fit_label(slots, slots.button(cancel), above.width);
    cancel.anchor = Some(Anchor::Point(Vec2::new(right, above.y), Vec2::X));
    Some((stepper, cancel))
}

/// A column of controls over the dock can reach up into the stack on a short landscape phone.
/// Where `controls` and Cancel stacked there would cross a card on the stack, Cancel stands in
/// the dock, left of the button the prompt puts forward, and the column is that much shorter.
/// Takes Cancel out of `buttons` and returns it, narrowed to the room right of the viewer's
/// life orb, with the width it takes in the dock.
pub(super) fn cancel_in_dock(
    slots: &PromptSlots,
    forward: &PromptButton,
    buttons: &mut Vec<&PromptButton>,
    controls: Option<&Controls>,
) -> Option<(Element, f32)> {
    let scene = slots.scene?;
    let (width, height) = controls?.size;
    let index = buttons
        .iter()
        .position(|button| button.id == ButtonId::Cancel && button.id != forward.id)?;
    let cancel = buttons[index];
    let (gap, dock_height) = (slots.metrics.gap, slots.dock.height);
    let (bottom, right) = (slots.dock_bottom(), slots.dock.right());
    let width = width.max(slots.label_width(cancel));
    let foot = (bottom - dock_height - gap).min(slots.strip_top());
    let tall = height + gap + dock_height;
    let column = rect(right - width, foot - tall, width, tall);
    let stack = scene.group(Group::Stack);
    stack
        .iter()
        .find(|&&card| intersection(column, card).is_some())?;
    let cancel_right = right - slots.label_width(forward) - gap;
    let start = scene
        .viewer_controls_bounds()
        .map_or(slots.bar.x, |orb| orb.right() + gap);
    let cancel_width = slots.label_width(cancel).min(cancel_right - start);
    let place = rect(
        cancel_right - cancel_width,
        bottom - dock_height,
        cancel_width,
        dock_height,
    );
    let blocked = [Group::YourRows, Group::TheirRows, Group::Stack]
        .into_iter()
        .flat_map(|group| scene.group(group))
        .any(|card| intersection(place, card).is_some());
    (cancel_width >= slots.metrics.button_min_width && !blocked).then(|| {
        buttons.remove(index);
        let button = fit_label(slots, slots.button(cancel), cancel_width);
        (button, cancel_width + gap)
    })
}

/// The most lines a label is wrapped onto: a button's height holds three in the least type.
const MOST_LABEL_LINES: u16 = 3;

/// How much smaller each type size tried for a wrapped label is than the one before, in points.
const TYPE_STEP: f32 = 0.5;

/// Wraps `button`'s label in a button `width` wide with `padding` at each side. The label takes
/// the largest type in which its longest word fits on a line and its lines fit in the button's
/// height, and no smaller type than the profile allows. The sizes tried are the drawn ones, which
/// include the player's font scale.
fn wrap_label(slots: &PromptSlots, mut button: Element, width: f32, padding: f32) -> Element {
    let height = slots.dock.height;
    let line_height = button.style.text.line_height;
    let room = width - 2.0 * padding;
    let label = button.text.as_deref().unwrap_or_default();
    let fits = |size: f32| {
        let lines = wrapped_lines(label, room, size, &slots.metrics);
        lines <= usize::from(MOST_LABEL_LINES)
            && lines as f32 * size * line_height <= height
            && label
                .split_whitespace()
                .all(|word| slots.metrics.text_width(word, size) <= room)
    };
    let most = (button.style.text.size * slots.font_scale).min(height / (2.0 * line_height));
    let size = std::iter::successors(Some(most), |size| Some(size - TYPE_STEP))
        .take_while(|&size| size > slots.text_points)
        .find(|&size| fits(size))
        .unwrap_or(slots.text_points);
    let lines = (1..MOST_LABEL_LINES)
        .take_while(|&lines| f32::from(lines + 1) * size * line_height <= height)
        .count() as u16
        + 1;
    button.style.padding = [0.0, padding, 0.0, padding];
    button.style.fit = false;
    button.style.text.size = size / slots.font_scale;
    button.line_clamp(lines)
}

fn right_of(bounds: Rect, obstacles: impl IntoIterator<Item = Rect>, gap: f32) -> Rect {
    let x = obstacles
        .into_iter()
        .filter(|obstacle| intersection(bounds, *obstacle).is_some())
        .map(|r| r.right() + gap)
        .fold(bounds.x, f32::max);
    rect(x, bounds.y, bounds.right() - x, bounds.height)
}

pub(super) fn fit_label(slots: &PromptSlots, mut button: Element, width: f32) -> Element {
    button.style.width = Some(width);
    button.style.padding = [0.0, space::S, 0.0, space::S];
    button.style.fit_least = slots.text_points;
    // The layout enlarges `fit_least` by the player's font scale with the rest of the label.
    let least = slots.text_points * slots.font_scale;
    if button
        .text
        .as_deref()
        .is_some_and(|label| slots.metrics.text_width(label, least) + 2.0 * space::S > width)
    {
        button = wrap_label(slots, button, width, space::S);
    }
    // A payment's button holds its words and the amount as two lines of their own. Each shrinks
    // to the button's width, since a line that wrapped would run past the button's edges.
    for line in button.children.iter_mut().flat_map(|pay| &mut pay.children) {
        line.style.width = Some(width);
        line.style.fit = true;
        line.style.fit_least = slots.text_points;
    }
    button
}

pub(super) fn place_number(
    slots: &PromptSlots,
    mut element: Element,
    bounds: Rect,
    original_width: f32,
) -> Element {
    narrow_amount(slots, &mut element, original_width - bounds.width);
    if let Some(scene) = slots.scene {
        scene.register_prompt_stack(bounds);
    }
    element.anchor = Some(Anchor::Point(
        Vec2::new(bounds.right(), bounds.bottom()),
        Vec2::ONE,
    ));
    element
}

/// Narrows the amount button of the payment stepper that `more` starts with by `by` pixels, so
/// that the row fits a room narrower than it was made for. Where that leaves less room than the
/// label's longest word needs in the smallest type, as "Multikicker" does at a large font scale,
/// the steps beside it narrow to the least size a finger presses. Nothing where `by` is not
/// positive or `more` holds no stepper with an amount button.
pub(super) fn narrow_amount(slots: &PromptSlots, more: &mut Element, by: f32) {
    let Some(stepper) = more.children.first_mut().filter(|_| by > 0.0) else {
        return;
    };
    let Some((at, width)) = (stepper.children.iter().enumerate())
        .find(|(_, button)| button.primary)
        .and_then(|(at, amount)| Some((at, amount.style.width?)))
    else {
        return;
    };
    let mut narrowed = width - by;
    let longest = |size: f32| {
        (stepper.children[at].text.as_deref().into_iter())
            .flat_map(str::split_whitespace)
            .map(|word| slots.metrics.text_width(word, size))
            .fold(0.0, f32::max)
    };
    if longest(slots.text_points) > narrowed {
        for (index, step) in stepper.children.iter_mut().enumerate() {
            if index != at
                && let Some(step_width) = step.style.width
            {
                let least = slots.target_points.min(step_width);
                step.style.width = Some(least);
                step.style.min_width = Some(least);
                narrowed += step_width - least;
            }
        }
    }
    let amount = &mut stepper.children[at];
    *amount = fit_label(slots, std::mem::replace(amount, holder()), narrowed);
    // A wrapped label breaks between words only, and it takes the whole button: a long word
    // has no room to spare for padding.
    if !amount.style.fit {
        *amount = wrap_label(slots, std::mem::replace(amount, holder()), narrowed, 0.0);
    }
}

/// The least width of the payment stepper that `more` starts with, `width` wide as it was made:
/// its amount button as narrow as a step. `None` where `more` holds no such stepper.
pub(super) fn least_stepper_width(more: &Element, width: f32) -> Option<f32> {
    let amount = more
        .children
        .first()?
        .children
        .iter()
        .find(|button| button.primary)?;
    Some(width - amount.style.width? + size::ICON_BUTTON)
}

/// Use the space below the stack for a payment stepper when it fits above the dock.
pub(super) fn number_below_stack(
    slots: &PromptSlots,
    (width, height): (f32, f32),
    bottom: f32,
) -> Option<Rect> {
    let scene = slots.scene?;
    let stack = scene.group(Group::Stack);
    let front = stack
        .iter()
        .max_by(|a, b| a.right().total_cmp(&b.right()))?;
    let gap = slots.metrics.gap;
    let top = stack.iter().map(|r| r.bottom()).fold(0.0, f32::max) + gap;
    if top + height > bottom || top < slots.middle.bottom() || width > slots.bar.width {
        return None;
    }
    // When the row fits exactly, rounding the bar's right edge before subtracting the
    // row width can put the upper bound to the left of the bar.
    let spare = slots.bar.width - width;
    let preferred = front.x + (front.width - width) / 2.0;
    let left = preferred.clamp(slots.bar.x, slots.bar.x + spare);
    let mut avoids = table_rows();
    avoids.extend([Group::Piles.children(), PlacementScene::phase_query()]);
    scene
        .place(
            "stepper below stack",
            avoids,
            [inset(rect(left, top, width, height), 0.0)],
        )
        .map(|(_, bounds)| bounds)
}

/// The strip over the dock, `strip`, narrowed to the room right of the viewer's permanents that
/// cross it, so that the buttons stay stacked over the dock beside a row that reaches only a
/// little way under them. Unchanged where no permanent crosses it, or where the room is narrower
/// than a button's least width.
pub(super) fn strip_beside_rows(slots: &PromptSlots, strip: Rect) -> Rect {
    let Some(scene) = slots.scene else {
        return strip;
    };
    let rows = scene.group(Group::YourRows);
    if !rows.iter().any(|&card| intersection(strip, card).is_some()) {
        return strip;
    }
    let obstacles = rows.into_iter().chain(scene.viewer_controls_bounds());
    let beside = right_of(strip, obstacles, slots.metrics.gap);
    if beside.width < slots.metrics.button_min_width {
        strip
    } else {
        beside
    }
}

/// Places a secondary button left of a primary button in the dock. On a narrow phone,
/// the buttons can share the room right of the zone piles by wrapping their labels.
pub(super) fn beside_dock(
    slots: &PromptSlots,
    (dock_left, dock_bottom): (f32, f32),
    width: f32,
) -> Option<Rect> {
    let scene = slots.scene?;
    let gap = slots.metrics.gap;
    let right = slots.dock.right();
    let height = slots.dock.height;
    let room = rect(
        slots.bar.x,
        dock_bottom - height,
        right - slots.bar.x,
        height,
    );
    let obstacles = scene
        .group(Group::Piles)
        .into_iter()
        .chain(scene.viewer_controls_bounds());
    let strip = right_of(room, obstacles, gap);
    let combined = strip.width - gap;
    let primary = (right - dock_left).min(combined / 2.0);
    let secondary = width.min(combined - primary);
    (primary.min(secondary) >= slots.target_points).then(|| {
        rect(
            right - primary - gap - secondary,
            strip.y,
            secondary,
            height,
        )
    })
}

/// Sets both button widths to the room reserved for them by `beside_dock`.
pub(super) fn fit_dock_pair(
    slots: &PromptSlots,
    primary: f32,
    secondary: f32,
    dock: &mut Element,
    more: &mut Element,
) {
    let button = &mut dock.children[0];
    button.style.min_width = Some(primary);
    *button = fit_label(slots, std::mem::replace(button, holder()), primary);
    more.children[0].style.min_width = Some(secondary);
}

/// Like `middle_shifted` at the room's right end, but narrower than `width`: as wide as the
/// room right of every card whose box crosses it, if that room is at least a button's least
/// width and less than `width`. Labels too long for the whole band on one line, as "Pay {U}: stop
/// Quenchable Fire on Jace, the Mind Sculptor" is on a phone, wrap in the room there is.
pub(super) fn right_middle(
    slots: &PromptSlots,
    (least, width, height): (f32, f32, f32),
    up: bool,
) -> Option<Rect> {
    let widest = width.min(slots.middle_end() - slots.middle_start());
    let top = slots
        .middle_shifted(slots.middle_end() - widest, widest, height, up)?
        .y;
    let overlap = slots.metrics.overlap;
    let occupied = (slots.scene.into_iter())
        .flat_map(|scene| {
            [Group::YourRows, Group::TheirRows, Group::Stack]
                .into_iter()
                .flat_map(|group| scene.group(group))
        })
        .filter(|card| card.y < top + height - overlap && card.bottom() > top + overlap)
        .map(Rect::right)
        .fold(slots.middle_start(), f32::max);
    let room = slots.middle_end() - occupied - slots.metrics.gap;
    (least..width)
        .contains(&room)
        .then(|| slots.middle_shifted(slots.middle_end() - room, room, height, up))
        .flatten()
}

/// Fits a button stack to the space left of the cards crossing the middle band.
pub(super) fn left_middle(
    slots: &PromptSlots,
    (least, width, height): (f32, f32, f32),
    up: bool,
) -> Option<Rect> {
    let start = slots.middle_start();
    let widest = width.min(slots.middle_end() - start);
    let top = slots.middle_shifted(start, widest, height, up)?.y;
    let overlap = slots.metrics.overlap;
    let occupied = slots
        .scene
        .into_iter()
        .flat_map(|scene| {
            [Group::YourRows, Group::TheirRows, Group::Stack]
                .into_iter()
                .flat_map(|group| scene.group(group))
        })
        .filter(|card| card.y < top + height - overlap && card.bottom() > top + overlap)
        .map(|card| card.x)
        .fold(slots.middle_end(), f32::min);
    let room = occupied - start - slots.metrics.gap;
    (least..width)
        .contains(&room)
        .then(|| slots.middle_shifted(start, room, height, up))
        .flatten()
}

/// The box the stacked controls `more` take in place `slot` of the candidates that
/// `stacked_middles` lists after the strip, `placed`: narrowed where they would cover the life
/// orb (`clear_of_orb`), and with their words wrapped wherever they were narrowed, here or in
/// the last four places, which fit the room beside the cards. In a strip already narrowed
/// (`strip_beside_rows`), each label shrinks to its button, and wraps only if it must.
pub(super) fn fit(
    slots: &PromptSlots,
    slot: usize,
    placed: Rect,
    more: &mut Element,
    (buttons_only, original_width): (bool, f32),
) -> Rect {
    let narrowed = (slot == 0)
        .then(|| clear_of_orb(slots, placed, buttons_only))
        .flatten();
    let stepper_piles = (slot == 0 && !buttons_only)
        .then(|| clear_of_piles(slots, placed))
        .flatten();
    if let Some(trimmed) = stepper_piles {
        narrow_amount(slots, more, original_width - trimmed.width);
    } else if slot >= 7 && !buttons_only {
        // A payment stepper narrows its amount button to the room beside the cards.
        narrow_amount(slots, more, original_width - placed.width);
    } else if slot >= 7 || narrowed.is_some() {
        let placed = narrowed.unwrap_or(placed);
        wrap_buttons(slots, more, placed.width);
    } else if buttons_only && slot == 0 && placed.width < original_width {
        more.style.width = Some(placed.width);
        for button in &mut more.children {
            *button = fit_label(slots, std::mem::replace(button, holder()), placed.width);
        }
    } else if buttons_only {
        more.style.max_width = Some(placed.width);
    }
    stepper_piles.or(narrowed).unwrap_or(placed)
}

/// Joining a band names two creatures. If their names still need more lines
/// at the smallest allowed size, grow that button upward with the stack.
pub(super) fn fit_attack_names(slots: &PromptSlots, more: &mut Element, bounds: &mut Rect) {
    for button in &mut more.children {
        let Some(label) = button.text.as_deref() else {
            continue;
        };
        let [_, right, _, left] = button.style.padding;
        let size = slots.text_points;
        let lines = wrapped_lines(label, bounds.width - left - right, size, &slots.metrics);
        let height = (lines as f32 * size * button.style.text.line_height).ceil();
        if height > slots.dock.height {
            let extra = height - slots.dock.height;
            bounds.y -= extra;
            bounds.height += extra;
            button.style.height = Some(height);
            button.style.text.size = size / slots.font_scale;
            *button = std::mem::replace(button, holder()).line_clamp(lines as u16);
        }
    }
}

/// The box for stacked buttons that no place could keep clear of the table, so that they stand
/// in the strip over the dock (slot 0, `placed`), narrowed to the room right of the viewer's
/// life orb where they would cross it. A long label, as in a locale whose words run longer than
/// English, would otherwise widen the buttons over the orb and cover the viewer's life total.
/// `None` where they clear the orb, where the room is narrower than a button's least width, or
/// where the stack holds controls other than buttons, which keep their size.
fn clear_of_orb(slots: &PromptSlots, placed: Rect, buttons_only: bool) -> Option<Rect> {
    let orb = slots.scene?.viewer_controls_bounds()?;
    let orb_right = orb.right();
    let crosses = placed.y < orb.bottom()
        && orb.y < placed.bottom()
        && placed.x < orb_right
        && orb.x < placed.right();
    let right = placed.right();
    let width = right - orb_right - slots.metrics.gap;
    (buttons_only && crosses && width >= slots.metrics.button_min_width).then_some(Rect {
        x: right - width,
        width,
        ..placed
    })
}

/// Narrows a stepper in slot 0 when its left edge crosses a zone pile (such as the viewer's
/// graveyard on a narrow phone at large text scale).
fn clear_of_piles(slots: &PromptSlots, placed: Rect) -> Option<Rect> {
    let scene = slots.scene?;
    let obstacle_right = scene
        .group(Group::Piles)
        .into_iter()
        .filter(|pile| {
            placed.y < pile.bottom()
                && pile.y < placed.bottom()
                && placed.x < pile.right()
                && pile.x < placed.right()
        })
        .map(Rect::right)
        .reduce(f32::max)?;
    let right = placed.right();
    let left = obstacle_right + slots.metrics.gap;
    let width = right - left;
    (width > 0.0 && left > placed.x).then_some(Rect {
        x: left,
        width,
        ..placed
    })
}

/// Keeps labels readable in a narrowed stack `width` wide: the words shrink and wrap onto up to
/// three lines, which a long card name needs.
fn wrap_buttons(slots: &PromptSlots, more: &mut Element, width: f32) {
    more.style.width = Some(width);
    for button in &mut more.children {
        *button = wrap_label(slots, std::mem::replace(button, holder()), width, space::S);
    }
}

/// Narrows and wraps the dock's primary button when placed in slot 0 and overlapping a pile or
/// the viewer's controls, keeping the button clear of them.
pub(super) fn fit_dock(
    slots: &PromptSlots,
    slot: usize,
    placed: Rect,
    dock: &mut Element,
    pass_on_width: f32,
) -> Rect {
    let min_width = slots.metrics.button_min_width + pass_on_width;
    let Some(width) = dock_width_beside_obstacles(slots, slot, placed, min_width) else {
        return placed;
    };
    if let Some(button) = dock.children.first_mut() {
        button.style.width = Some(width - pass_on_width);
        button.style.fit = false;
        button.style.text.size = slots.metrics.button_text * (2.0 / 3.0); // scene-literals: 3.0 gives the wrapped lines room in the button.
        *button = std::mem::replace(button, holder()).line_clamp(2);
    }
    Rect {
        x: placed.right() - width,
        width,
        ..placed
    }
}

/// The narrower width of a dock in the viewer's strip when a zone pile, a viewer back-row
/// permanent, or the viewer's controls take part of its room.
pub(super) fn dock_width_beside_obstacles(
    slots: &PromptSlots,
    slot: usize,
    placed: Rect,
    min_width: f32,
) -> Option<f32> {
    if slot != 0 {
        return None;
    }
    let scene = slots.scene?;
    let overlap = slots.metrics.overlap;
    let card_overlap = overlap.min(super::slots::PICK_SLACK);
    let right = placed.right();
    let meets = |rect: Rect, slack: f32| {
        placed.y + slack < rect.bottom()
            && rect.y + slack < placed.bottom()
            && placed.x + slack < rect.right()
            && rect.x + slack < right
    };
    let obstacle_right = scene
        .group(Group::Piles)
        .into_iter()
        .chain(scene.viewer_controls_bounds())
        .filter(|&rect| meets(rect, overlap))
        .chain(
            scene
                .group(Group::YourRows)
                .into_iter()
                .filter(|&rect| meets(rect, card_overlap)),
        )
        .map(Rect::right)
        .reduce(f32::max)?;
    let width = right - obstacle_right - slots.metrics.gap;
    (width >= min_width && width < placed.width).then_some(width)
}
