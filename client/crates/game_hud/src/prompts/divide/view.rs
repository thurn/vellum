//! The prompt shape `Divide`: an amount divided among recipients, such as damage among a
//! spell's targets.
//!
//! The session opens the prompt with the least share on each recipient. Over each recipient
//! the flat layer shows its share, between a button that gives it one more and one that takes
//! one away, as the web interface's `Shares` (`ui/src/stage/Choose.tsx`) draws them (on the
//! phone the buttons stand beside the card instead, `edge_share`); each
//! sends the session `Click::Number` with the share it asks for, and the session's reply
//! brings the division as it now stands. The prompt bar says how much is not yet given out.
//! Each recipient wears the target mark the session sends, with an arrow to it from the spell
//! or ability that asks, which the client begins and ends itself (`own`).

use super::Divide;
use crate::hud::anchors::anchor_target;
use kit_base::data::profiles::SlotName;

use game_table::words::Words;
use glam::Vec2;
use vellum_messages::Msg;
use vellum_protocol::prompt::{Click, PromptView, ShapeBody, Share};
use vellum_protocol::protocol::{ObjectId, Side};
use vellum_protocol::script::Subject;

use crate::hud::HudIn;
use crate::hud::placement_scene::{Group, PlacementScene, inset, rect};
use crate::prompts::feature::Details;
use kit_base::tokens::{color, ratio, size, space, type_style};
use kit_base::typography::TypeStyle;
use kit_frame::frame::ElementId;
use kit_scene::hit::PRESS_MARGIN;
use kit_scene::{Slot, hit::intersection};

use kit_ui::element::{Align, Anchor, AnchorTarget, Element, TextAlign, column, row, text};
use kit_ui::input::Rect;
use kit_ui::widgets::{icon_button, icons};

/// How far a stepper above or below a card stands from it. Neighbouring cards of a row are drawn
/// a point or two higher or lower than the card, by perspective, so a gap of one press margin
/// would still leave a neighbour's margin under the stepper.
const STEP_GAP: f32 = 2.0 * PRESS_MARGIN;

/// What the flat layer shows for `prompt`: the prompt bar, with how much is not yet given out
/// after what it asks, as the web's `Asks` (`ui/src/stage/PromptBar.tsx`) writes it, and the
/// share of each recipient that is an object. A share is laid out at its recipient, out of the
/// bar's flow (`layout::anchor`).
pub(super) fn view(prompt: &PromptView, input: &HudIn, bar: Element) -> Element {
    let ShapeBody::Divide { left, shares, .. } = &prompt.body else {
        return bar;
    };
    let left = *left;
    let [edge, side] = input
        .profile
        .slots([SlotName::DivideEdge, SlotName::DivideSide]);
    let mut steppers = Vec::new();
    let controls = shares.iter().filter_map(|&share| {
        if let Subject::Player { player } = share.on {
            return Some(vec![player_share(
                share,
                player,
                left,
                input,
                &mut steppers,
            )]);
        }
        if let Some(edge) = edge {
            edge_share(share, left, input, (edge, side), &mut steppers)
        } else {
            share_control(share, left, input)
        }
    });
    bar.children(controls.flatten())
}

/// A player receives a share beside their life total, using the same controls as a card.
fn player_share(
    share: Share,
    player: Side,
    left: u64,
    input: &HudIn,
    steppers: &mut Vec<Rect>,
) -> Element {
    let body = type_style::BODY;
    let target = input
        .profile
        .data()
        .checks
        .target_points
        .max(size::SHARE_STEP)
        .max((body.size * body.line_height * input.font_scale).ceil());
    let (more, less) = steps(share, left, target, input.words);
    let digits = share.amount.checked_ilog10().unwrap_or(0) + 1;
    let label_width = target.max(digits as f32 * body.size * input.font_scale);
    let label = amount(share.amount)
        .style(body)
        .padding(0.0)
        .height(target)
        .min_width(target)
        .width(label_width);
    let mut control = row()
        .name("player share")
        .gap(space::S)
        .align_items(Align::Center)
        .child(more)
        .child(label)
        .child(less);
    let width = label_width + 2.0 * (target + space::S);
    let bounds = player_share_bounds(player, width, target, input, steppers);
    steppers.push(bounds);
    control.anchor = Some(Anchor::Point(Vec2::new(bounds.x, bounds.y), Vec2::ZERO));
    control
}

/// Keep a player's share by their orb. On the phone the prompt, cards and other shares
/// may take that space, so also try their edges toward the centre of the table.
fn player_share_bounds(
    player: Side,
    width: f32,
    height: f32,
    input: &HudIn,
    steppers: &[Rect],
) -> Rect {
    let art = game_art::art::orb::ART;
    let scale = input.profile.data().play.life.orb_scale;
    let orb_size = Vec2::new(art[2], art[3]) * scale;
    let centre = input.profile.player_centre(player);
    let orb = input
        .pager
        .and_then(|pager| {
            pager
                .badges
                .iter()
                .find(|(side, _)| *side == player)
                .map(|(_, bounds)| *bounds)
        })
        .or_else(|| {
            input
                .placement_scene
                .and_then(|layout| layout.bounds(game_table::table::HudAnchor::Life(player).id()))
        })
        .unwrap_or_else(|| {
            rect(
                centre.x - orb_size.x / 2.0,
                centre.y - orb_size.y / 2.0,
                orb_size.x,
                orb_size.y,
            )
        });
    let x = orb.x + (orb.width - width) / 2.0;
    let y = orb.y + (orb.height - height) / 2.0;
    let above = rect(x, orb.y - height - space::S, width, height);
    let below = rect(x, orb.bottom() + space::S, width, height);
    let inward = if player == Side::YOU { above } else { below };
    let outward = if player == Side::YOU { below } else { above };
    let candidates = [
        inward,
        outward,
        rect(orb.x - width - space::S, y, width, height),
        rect(orb.right() + space::S, y, width, height),
    ];
    let stage = crate::prompts::stage_rect(input);
    let Some(layout) = input.placement_scene else {
        return inward;
    };
    let rows = [Group::YourRows, Group::TheirRows]
        .into_iter()
        .flat_map(|group| layout.group(group));
    // The space directly below an opponent's orb can be taken by card
    // steppers. Try alongside them before moving the player's share farther
    // toward the prompt.
    let alongside_steppers = steppers.iter().flat_map(|stepper| {
        let y = if player == Side::YOU {
            stepper.y
        } else {
            stepper.bottom() - height
        };
        [
            rect(stepper.x - width - space::S, y, width, height),
            rect(stepper.right() + space::S, y, width, height),
        ]
    });
    let past_controls = layout
        .prompt_pill()
        .into_iter()
        .chain(steppers.iter().copied())
        .chain(rows)
        .flat_map(|control| {
            let y = if player == Side::YOU {
                control.y - height - space::S
            } else {
                control.bottom() + space::S
            };
            let row = rect(stage.x, y, stage.width, height);
            let before_stack = layout.stack_left_in(row).map_or(x, |left| left - width);
            [
                x,
                before_stack,
                stage.x + space::S,
                stage.right() - width - space::S,
            ]
            .map(|x| rect(x, y, width, height))
        });
    // Finding the stack edge reads the scene. Finish those reads before place mutates it.
    let boxes: Vec<_> = candidates
        .into_iter()
        .chain(alongside_steppers)
        .chain(past_controls)
        .filter(|&bounds| {
            stage.encloses(bounds, Rect::ROUNDING)
                && steppers
                    .iter()
                    .all(|&stepper| intersection(stepper, bounds).is_none())
        })
        .map(Into::into)
        .collect();
    layout
        .place("player share", occupied(true), boxes)
        .map_or(inward, |(_, bounds)| bounds)
}

/// The control over a recipient that is an object: a column of the button that gives it one
/// more, its share, and the button that takes one away. The column sits just right of the
/// card's centre so that even on a narrow table there is room to press the card on its left.
/// On windows shorter than `size::SHORT_WINDOW_HEIGHT`, cards narrow enough that the default
/// offset leaves too little room on the left for a press target, so shift the column closer
/// to the card's right edge without moving taller windows.
fn share_control(share: Share, left: u64, input: &HudIn) -> Option<Vec<Element>> {
    let Subject::Object { slot } = share.on else {
        return None;
    };
    let (more, less) = steps(share, left, size::SHARE_STEP, input.words);
    let mut control = column()
        .name(&format!("share {}", slot.0))
        .align_items(Align::Center)
        .gap(space::S)
        .child(more)
        .child(amount(share.amount))
        .child(less);
    let anchor_x = if input.window.size.height < size::SHORT_WINDOW_HEIGHT {
        ratio::DIVIDE_SHARE_SHORT_ANCHOR_X
    } else {
        ratio::DIVIDE_SHARE_ANCHOR_X
    };
    control.anchor = Some(Anchor::Object(
        anchor_target(share.on),
        Vec2::new(anchor_x, 0.5),
    ));
    Some(vec![control])
}

/// Body type, scaled down as far as the profile's prompt title is from the desktop's, so that a
/// share stays smaller than the title over it on a phone.
fn share_style(input: &HudIn) -> TypeStyle {
    let mut style = type_style::BODY;
    if let Some(metrics) = input.profile.data().hud.floating_prompt {
        let least = input.profile.data().checks.text_points.unwrap_or(0.0);
        style.size = (style.size * metrics.pill_text / type_style::TITLE.size)
            .max(least)
            .min(style.size);
    }
    style
}

/// The phone's control for a recipient that is an object. A card on the phone's table can be
/// as small as 56 by 76 points, too small to hold buttons of the phone's touch size
/// (`checks.target_points` in the phone profile) and still leave a part of itself that size free to press. So
/// the column of the button that gives one more over the one that takes one away, at an icon
/// button's full size, stands against the card's edge outside it, and the share stands on the
/// card just inside that edge, on a strip low enough to leave the rest of the card free. Both
/// go above a card the opponent controls, at the top of the phone's table, and below one the
/// viewer controls, towards the window's foot, so that neither stands over the middle of the
/// table, where the prompt bar is. The share of a card narrower than a touch target, or
/// too short for one beside the strip, stands beside the buttons instead (`share_off_card`).
fn edge_share(
    share: Share,
    left: u64,
    input: &HudIn,
    (safe, side): (Slot, Option<Slot>),
    steppers: &mut Vec<Rect>,
) -> Option<Vec<Element>> {
    let Subject::Object { slot } = share.on else {
        return None;
    };
    let theirs = opponent_controls(input, slot);
    let target = input.profile.data().checks.target_points;
    let (more, less) = steps(share, left, target, input.words);
    let name = format!("share {}", slot.0);
    // The share's strip, as high as a desktop step is wide, but short enough that the rest of the
    // card, which the strip stands on, is still a touch target high (the "reachable" check).
    // A card 66 points high would otherwise keep 38.
    let high = input
        .placement_scene
        .and_then(|layout| layout.bounds(ElementId(u32::from(slot.0))))
        .map_or(size::SHARE_STEP, |card| {
            size::SHARE_STEP.min((card.height - target - 1.0).max(space::M))
        });
    let mut shown = text(&share.amount.to_string())
        .name(&format!("{} {}", super::SHARE_AMOUNT, slot.0))
        .style(share_style(input))
        .text_align(TextAlign::Center)
        .background(color::PANEL)
        .radius(space::S)
        .height(high)
        .min_width(high);
    // Beside the card, the share stands between its steppers, outside the card, so it takes a
    // stepper's size whatever the card's height leaves for a strip on it.
    if let Some(bounds) =
        side.and_then(|side| beside(input, slot, side, (target, target), steppers))
    {
        steppers.push(bounds);
        let mut control = row()
            .name(&name)
            .gap(space::S)
            .align_items(Align::Center)
            .child(more)
            .child(shown.height(target).min_width(target).width(target))
            .child(less);
        control.anchor = Some(Anchor::Point(Vec2::new(bounds.x, bounds.y), Vec2::ZERO));
        return Some(vec![control]);
    }
    let subject = anchor_target(share.on);
    let line = (type_style::BODY.size * type_style::BODY.line_height * input.font_scale).ceil();
    let row_size = Vec2::new(target + 2.0 * (target + space::S), target);
    // Enlarged text may need more height than the card can spare. Try a row with
    // the share between the buttons when there is room for it beside the card. The share is
    // text, so unlike the buttons alone the row never stands over the prompt's words.
    if high < line
        && let Some(placement) = edge_stepper(
            input,
            slot,
            safe.rect,
            (row_size, STEP_GAP),
            (theirs, false),
            steppers,
        )
    {
        let mut control = row()
            .name(&name)
            .gap(space::S)
            .align_items(Align::Center)
            .child(more)
            .child(shown.height(target).min_width(target).width(target))
            .child(less);
        control.anchor = Some(edge_anchor(subject, placement, STEP_GAP));
        return Some(vec![control]);
    }

    // A wide row can cover the next card. Use the narrow column and extend the
    // share strip outward when it needs more height for the text.
    let label_height = high.max(line);
    let gap = STEP_GAP.max(label_height - high);
    let column_size = Vec2::new(target, 2.0 * target + space::S);
    let placement = edge_stepper(
        input,
        slot,
        safe.rect,
        (column_size, gap),
        (theirs, true),
        steppers,
    );
    let placed = placement.is_some();
    let placement = placement.unwrap_or((None, theirs));
    let mut control = column().name(&name).gap(space::S).child(more).child(less);
    control.anchor = Some(edge_anchor(subject, placement, gap));
    shown = shown.height(label_height);
    let digits = share.amount.checked_ilog10().unwrap_or(0) + 1;
    let width = label_height.max(digits as f32 * type_style::BODY.size * input.font_scale);
    if placed
        && let Some(bounds) = share_off_card(input, slot, (width, label_height), target, steppers)
    {
        shown = shown.width(width);
        shown.anchor = Some(Anchor::Point(Vec2::new(bounds.x, bounds.y), Vec2::ZERO));
        return Some(vec![control, shown]);
    }
    shown.anchor = Some(if placement.1 {
        Anchor::Above(subject, -high)
    } else {
        Anchor::Below(subject, -high)
    });
    Some(vec![control, shown])
}

/// Where the share of a card narrower than a touch target, or too short to hold one beside the
/// share's strip, stands: beside the steppers placed last. Such a card is pressed over its box and the whole margin around it (`PRESS_MARGIN`),
/// so a share on the card, or reaching past its edge, would leave it and a close neighbour
/// without a target to press. `None` for a larger card, or where no place is clear.
fn share_off_card(
    input: &HudIn,
    slot: ObjectId,
    (width, height): (f32, f32),
    target: f32,
    steppers: &mut Vec<Rect>,
) -> Option<Rect> {
    let layout = input.placement_scene?;
    let card = layout.bounds(ElementId(u32::from(slot.0)))?;
    // The strip of a share is never thinner than `space::M`.
    if card.width >= target && card.height - space::M > target {
        return None;
    }
    let control = *steppers.last()?;
    let middle = control.y + (control.height - height) / 2.0;
    let tops = [middle, control.y, control.bottom() - height];
    let stage = crate::prompts::stage_rect(input);
    let candidates: Vec<_> = [control.right() + space::S, control.x - width - space::S]
        .into_iter()
        .flat_map(|x| tops.map(|top| rect(x, top, width, height)))
        .filter(|&bounds| {
            stage.encloses(bounds, Rect::ROUNDING)
                && steppers
                    .iter()
                    .all(|&placed| intersection(placed, bounds).is_none())
        })
        .map(|bounds| inset(bounds, -PRESS_MARGIN))
        .collect();
    let (_, bounds) = layout.place("divide share", occupied(true), candidates)?;
    steppers.push(bounds);
    Some(bounds)
}

fn edge_anchor(subject: AnchorTarget, (beside, above): (Option<Rect>, bool), gap: f32) -> Anchor {
    if let Some(bounds) = beside {
        Anchor::Point(Vec2::new(bounds.x, bounds.y), Vec2::ZERO)
    } else if above {
        Anchor::Above(subject, gap)
    } else {
        Anchor::Below(subject, gap)
    }
}

/// Tries the card's ends first, then a position beside it when the rows or the life orb
/// block those ends. A side placement supplies a screen box. The share stays on the card. With
/// `over_pill`, a control that has no other place may stand over what the prompt asks.
fn edge_stepper(
    input: &HudIn,
    slot: ObjectId,
    safe: Rect,
    (control_size, gap): (Vec2, f32),
    (theirs, over_pill): (bool, bool),
    steppers: &mut Vec<Rect>,
) -> Option<(Option<Rect>, bool)> {
    let layout = input.placement_scene?;
    let card = layout.bounds(ElementId(u32::from(slot.0)))?;
    let (width, height) = (control_size.x, control_size.y);
    let x = card.x + (card.width - width) / 2.0;
    let above = rect(x, card.y - height - gap, width, height);
    let below = rect(x, card.bottom() + gap, width, height);
    let vertical = if theirs {
        [above, below]
    } else {
        [below, above]
    };
    let side_top = if theirs {
        card.y
    } else {
        card.bottom() - height
    };
    let beside = [card.right() + space::S, card.x - width - space::S]
        .map(|x| rect(x, side_top, width, height));

    let candidates: Vec<_> = vertical
        .into_iter()
        .chain(beside)
        .enumerate()
        .filter(|&(_, bounds)| {
            safe.encloses(bounds, Rect::ROUNDING)
                && steppers
                    .iter()
                    .all(|&placed| intersection(placed, bounds).is_none())
        })
        .collect();
    // A card's press reaches `PRESS_MARGIN` points beyond its edge (the "reachable" check), and a
    // card too small to be a touch target relies on that margin. A stepper therefore stands
    // that far clear of the cards, not touching them.
    let boxes = || {
        candidates
            .iter()
            .map(|&(_, bounds)| inset(bounds, -PRESS_MARGIN))
    };
    let (selected, placed) = layout
        .place("divide stepper", occupied(true), boxes())
        .or_else(|| {
            over_pill
                .then(|| layout.place("divide stepper", occupied(false), boxes()))
                .flatten()
        })?;
    steppers.push(placed);
    if candidates[selected].0 < vertical.len() {
        Some((None, placed.y < card.y))
    } else {
        Some((Some(placed), theirs))
    }
}

/// The slot reserves room for a full-size stepper alongside a recipient.
fn beside(
    input: &HudIn,
    object: ObjectId,
    safe: Slot,
    (target, label): (f32, f32),
    steppers: &[Rect],
) -> Option<Rect> {
    let layout = input.placement_scene?;
    let card = layout.bounds(ElementId(u32::from(object.0)))?;
    let width = 2.0 * (target + space::S) + label;
    let centre = card.y + (card.height - target) / 2.0;
    let tops = [centre, card.y, card.bottom() - target];
    let candidates = [card.right() + space::S, card.x - width - space::S]
        .into_iter()
        .flat_map(|x| tops.map(|top| rect(x, top, width, target)))
        .filter(|&bounds| {
            safe.rect.encloses(bounds, Rect::ROUNDING)
                && steppers
                    .iter()
                    .all(|&placed| intersection(placed, bounds).is_none())
        })
        .map(Into::into)
        .collect::<Vec<kit_scene::Candidate>>();
    let (_, bounds) = layout
        .place("divide stepper", occupied(true), candidates.clone())
        .or_else(|| layout.place("divide stepper", occupied(false), candidates))?;
    Some(bounds)
}

/// What a division's steppers keep clear of: the cards, the zone piles, the phase icon, the viewer's life orb,
/// the prompt's stacked buttons and, with `pill`, the prompt's pill. A stepper is tried clear of the pill first, and only
/// where no place is, over it: a button drawn over the pill's words leaves them readable
/// around it, where one over the viewer's life total would hide it.
fn occupied(pill: bool) -> Vec<kit_scene::NodeQuery> {
    let mut queries = vec![
        Group::YourRows.children(),
        Group::TheirRows.children(),
        Group::Stack.children(),
        Group::Piles.children(),
        PlacementScene::phase_query(),
        PlacementScene::viewer_controls_query(),
        PlacementScene::viewer_pool_query(),
        PlacementScene::prompt_stack_query(),
    ];
    if pill {
        queries.push(PlacementScene::prompt_pill_query());
    }
    queries
}

/// The buttons `side` points across that give the share one more and take one away, each
/// sending the session `Click::Number` with the share it asks for. One more cannot be given
/// when nothing is left. A target must keep at least one (CR 601.2d).
fn steps(Share { on, amount }: Share, left: u64, side: f32, words: &Words) -> (Element, Element) {
    let step = |icon, name: &str, to: Option<u64>| {
        let button = icon_button(icon, name)
            .width(side)
            .height(side)
            .radius(side / 2.0)
            .enabled(to.is_some());
        match to {
            Some(n) => button.on_press(Divide::message(Click::Number { n, on: Some(on) })),
            None => button,
        }
    };
    (
        step(
            icons::PLUS,
            &words.format(&Msg::hud_control_more()),
            (left > 0).then(|| amount.saturating_add(1)),
        ),
        step(
            icons::MINUS,
            &words.format(&Msg::hud_control_less()),
            amount.checked_sub(1).filter(|&remaining| remaining > 0),
        ),
    )
}

/// A recipient's share, on a panel.
fn amount(amount: u64) -> Element {
    text(&amount.to_string())
        .style(type_style::TITLE)
        .text_align(TextAlign::Center)
        .background(color::PANEL)
        .radius(space::S)
        .padding(space::S)
        .min_width(size::SHARE_STEP)
}

fn opponent_controls(input: &HudIn<'_>, slot: vellum_protocol::protocol::ObjectId) -> bool {
    (input.view)
        .and_then(|view| view.objects.iter().find(|object| object.slot == slot))
        .is_some_and(|object| object.controller == Side::OPPONENT)
}

pub(super) fn details(input: &HudIn<'_>) -> Details {
    let shares = match input.prompt.map(|prompt| &prompt.body) {
        Some(ShapeBody::Divide { shares, .. }) => shares.as_slice(),
        _ => &[],
    };
    Details::Divide(
        shares
            .iter()
            .map(|share| match share.on {
                Subject::Object { slot } => opponent_controls(input, slot),
                _ => false,
            })
            .collect(),
    )
}
