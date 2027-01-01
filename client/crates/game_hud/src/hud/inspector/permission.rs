//! What stands by a raised card in the hand fan without opening its face a second time: the
//! tooltip above a card that the viewer may cast from exile or, for its mayhem cost, from the
//! graveyard, and the back face beside a card in hand that transforms.

use game_table::profiles::Profile;
use game_table::words::Words;
use glam::Vec2;
use kit_base::tokens::{color, size, space, type_style};
use kit_frame::frame::{Anchor, ElementId, FrameBuilder, NodeRef, Role};
use kit_ui::element::{Direction, Element, floats, text};
use kit_ui::input::{FaceId, Rect};
use kit_ui::layout::{FloatLook, Layer};
use kit_ui::widgets::tip_label;
use vellum_messages::Msg;
use vellum_protocol::protocol::{CastDuration, ExileCastKind, ObjectView, PlayerView, ZoneName};

use super::view::Inspected;

/// What the tooltip above a raised card in the hand fan says of the effect that lets the
/// viewer cast it from there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionTip {
    /// "May Play Until End of Turn".
    UntilEndOfTurn,
    /// What airbend does.
    Airbend,
    /// "Plotted" over what a plotted card allows, and whether it was exiled this turn.
    Plotted { this_turn: bool },
    /// "Mayhem {cost}" over its reminder.
    Mayhem,
    /// "Transforms Into" over the back face, beside a card in hand.
    TransformsInto(FaceId),
}

impl PermissionTip {
    /// The tooltip `object` has, if it lies in exile under a permission that has one or in a
    /// graveyard from which mayhem alone lets it be cast, the one card there that a view gives
    /// a cost (`ObjectView::cost`).
    pub(super) fn of(object: &ObjectView) -> Option<Self> {
        if object.zone == ZoneName::Graveyard {
            object.cost.as_ref().map(|_| Self::Mayhem)
        } else if object.zone != ZoneName::Exile {
            None
        } else if object.exile_cast_kind == Some(ExileCastKind::Airbend) {
            Some(Self::Airbend)
        } else if object.exile_cast_kind == Some(ExileCastKind::Plot) {
            Some(Self::Plotted {
                this_turn: object.entered_exile_this_turn,
            })
        } else {
            (object.exile_permission == Some(CastDuration::EndOfTurn))
                .then_some(Self::UntilEndOfTurn)
        }
    }

    /// The back face it shows, whose full-size picture the client loads.
    pub(super) fn back_face(self) -> Option<FaceId> {
        match self {
            Self::TransformsInto(face) => Some(face),
            _ => None,
        }
    }

    /// The tooltip of a card that costs `cost` to cast, no wider than `most`.
    fn panel(self, cost: &str, most: f32, words: &Words) -> Element {
        let (title, reminder) = match self {
            Self::UntilEndOfTurn => {
                let label = words.format(&Msg::hud_inspector_may_play());
                return tip_label(label.clone()).name(&label).max_width(most);
            }
            Self::Airbend => (
                Msg::hud_inspector_airbend(),
                Msg::hud_inspector_airbend_reminder(),
            ),
            Self::Plotted { .. } => (
                Msg::hud_inspector_plotted(),
                Msg::hud_inspector_plotted_reminder(),
            ),
            Self::TransformsInto(_) => unreachable!("a face panel, not a tooltip"),
            Self::Mayhem => (
                Msg::hud_inspector_mayhem(cost),
                Msg::hud_inspector_mayhem_reminder(cost),
            ),
        };
        let title = words.format(&title);
        let width = size::PROTECTION_TIP_WIDTH.min(most);
        let mut panel = tip_label(String::new()).width(width).name(&title);
        panel.role = Role::Region;
        panel.text = None;
        panel.style.direction = Direction::Column;
        let dim = |msg: &Msg| {
            text(&words.format(msg))
                .style(type_style::TIP)
                .color(color::TEXT_DIM)
                .width(width - 2.0 * size::TIP_PADDING_X)
        };
        panel = panel
            .child(text(&title).style(type_style::TIP).color(color::TEXT))
            .child(dim(&reminder));
        if self == (Self::Plotted { this_turn: true }) {
            panel = panel.child(dim(&Msg::hud_inspector_entered_exile()));
        }
        panel
    }
}

/// Shows the permission to play the raised card above it, or its back face beside it, and
/// returns that back face, whose picture the client loads. The back face is placed after
/// the table writes the raised card's box.
pub(super) fn show(
    layer: &mut Layer,
    profile: Profile<'_>,
    inspected: &Inspected,
    view: Option<&PlayerView>,
    words: &Words,
) -> Option<FaceId> {
    let object =
        (view.iter().flat_map(|view| &view.objects)).find(|object| object.slot == inspected.slot);
    let half_width = profile.window().size.width / 2.0;
    let permission = inspected.permission_tip?;
    let card = ElementId(u32::from(inspected.slot.0));
    let left_half = inspected.x < half_width;
    let inward = if left_half { 0.0 } else { 1.0 };
    let mut tip = if let PermissionTip::TransformsInto(face) = permission {
        let name = object.and_then(|object| object.other_face.as_deref());
        let face_width = profile
            .data()
            .table
            .inspector
            .map_or(0.0, |data| data.readable_face);
        super::other::panel(
            super::other::back(name.unwrap_or_default(), face),
            (face_width + 2.0 * space::S, space::S, face_width),
            profile.card(),
            words,
        )
    } else {
        let cost = object.and_then(|object| object.cost.as_deref());
        let tip = permission.panel(cost.unwrap_or_default(), half_width, words);
        tip.passes(true)
    };
    tip.layer_depth = kit_ui::element::LayerDepth::Foreground;
    layer.float(floats::INSPECTOR, Some(tip));
    if permission.back_face().is_none() {
        let anchor = Anchor::new(
            card,
            Vec2::new(0.5, 0.0),
            Vec2::new(inward, 1.0),
            -Vec2::Y * space::S,
        );
        layer.anchor_float(floats::INSPECTOR, anchor, FloatLook::default());
    }
    permission.back_face()
}

/// Places the back face beside the card using its box in the frame being drawn. The hand
/// fan can lift, spread or regroup its cards after the inspector reads the previous frame.
pub(super) fn place_back_face(
    layer: &mut Layer,
    frame: &FrameBuilder<'_>,
    profile: Profile<'_>,
    inspected: &Inspected,
    (controls, headings): (&[Rect], &[Option<Rect>]),
) {
    let card = ElementId(u32::from(inspected.slot.0));
    let window = profile.window().size;
    let inward = if inspected.x < window.width / 2.0 {
        1.0
    } else {
        -1.0
    };
    let anchor = |toward: f32| {
        let edge = f32::midpoint(1.0, toward);
        Anchor::new(
            card,
            Vec2::new(edge, 1.0),
            Vec2::new(1.0 - edge, 1.0),
            Vec2::X * toward * space::S,
        )
    };
    let clamped = |toward, bottom| {
        anchor(toward).clamped(Rect {
            x: 0.0,
            y: 0.0,
            width: window.width,
            height: bottom,
        })
    };
    let mut chosen = clamped(inward, window.height);
    if let (Some(card), Some(size)) = (
        frame.anchor_bounds(&NodeRef::Id(card)),
        layer.float_size(floats::INSPECTOR),
    ) {
        let pick = |min_y| {
            let lowest = |toward| {
                let left = clamped(toward, window.height).corner(card, size).x;
                let right = left + size.x;
                // On a narrow screen either side can need clamping. If the resulting preview
                // shares the front face's horizontal space, keep it above the front face.
                let bottom = if left < card.right() && right > card.x {
                    card.y - space::S
                } else {
                    card.bottom().max(size.y)
                };
                let clear = |lowest| bottom_over(controls, (left, right), size.y, (min_y, lowest));
                let bottom = clear(bottom.min(window.height))?;
                // Raised over a heading, the panel must still clear the controls above.
                clear(over_headings(headings, (left, right), size.y, bottom))
            };
            match (lowest(inward), lowest(-inward)) {
                (Some(near), Some(far)) if far > near => Some(clamped(-inward, far)),
                (Some(near), _) => Some(clamped(inward, near)),
                (None, Some(far)) => Some(clamped(-inward, far)),
                (None, None) => None,
            }
        };
        // If a tall heading leaves no space above it, still clear the phase stops and life.
        if let Some(clear) = pick(0.0).or_else(|| pick(window.height / 2.0)) {
            chosen = clear;
        }
    }
    layer.anchor_float(floats::INSPECTOR, chosen, FloatLook::default());
}

/// `bottom`, raised where the top edge of a panel `height` tall spanning `left` to `right`
/// would fall inside one of `headings`, so that the panel covers that heading whole.
fn over_headings(
    headings: &[Option<Rect>],
    (left, right): (f32, f32),
    height: f32,
    bottom: f32,
) -> f32 {
    let top = bottom - height;
    headings
        .iter()
        .flatten()
        .find(|h| h.x < right && h.right() > left && h.y < top && top < h.bottom())
        .map_or(bottom, |h| h.y + height)
}

/// The lowest bottom edge, no lower than `lowest`, at which a panel `height` tall spanning
/// `left` to `right` covers none of the `controls` starting at or below `min_y`. `None` when
/// no such place fits in the window.
fn bottom_over(
    controls: &[Rect],
    (left, right): (f32, f32),
    height: f32,
    (min_y, lowest): (f32, f32),
) -> Option<f32> {
    let mut bottom = lowest;
    while let Some(top) = controls
        .iter()
        .filter(|b| b.y >= min_y && b.x < right && b.right() > left)
        .filter(|b| b.y < bottom && b.bottom() > bottom - height)
        .map(|b| b.y)
        .reduce(f32::min)
    {
        bottom = top - space::S;
    }
    (bottom >= height).then_some(bottom)
}

/// Adds what the inspector says of an exiled card under its face: when it came to exile and how
/// it may be cast from there.
pub(super) fn add_lines(object: &ObjectView, words: &Words, lines: &mut Vec<String>) {
    if object.zone != ZoneName::Exile {
        return;
    }
    lines.extend(
        object
            .entered_exile_this_turn
            .then(|| words.format(&Msg::hud_inspector_entered_exile())),
    );
    let eot = object.exile_permission == Some(CastDuration::EndOfTurn);
    lines.extend(eot.then(|| words.format(&Msg::hud_inspector_may_play())));
    let (title, reminder) = match object.exile_cast_kind {
        Some(ExileCastKind::Airbend) => (
            Msg::hud_inspector_airbend(),
            Msg::hud_inspector_airbend_reminder(),
        ),
        Some(ExileCastKind::Plot) => (
            Msg::hud_inspector_plotted(),
            Msg::hud_inspector_plotted_reminder(),
        ),
        _ => return,
    };
    lines.push(words.format(&title));
    lines.push(words.format(&reminder));
}
