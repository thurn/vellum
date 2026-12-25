//! What stands by a raised card in the hand fan without opening its face a second time: the
//! tooltip above a card that the viewer may cast from exile or, for its mayhem cost, from the
//! graveyard, and the back face beside a card in hand that transforms.

use game_table::profiles::Profile;
use game_table::words::Words;
use glam::Vec2;
use kit_base::tokens::{color, size, space, type_style};
use kit_frame::frame::{Anchor, ElementId, Role};
use kit_ui::element::{Direction, Element, floats, text};
use kit_ui::input::FaceId;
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
/// returns that back face, whose picture the client loads.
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
    let (mut tip, anchor) = if let PermissionTip::TransformsInto(face) = permission {
        let name = object.and_then(|object| object.other_face.as_deref());
        let face_width = profile
            .data()
            .table
            .inspector
            .map_or(0.0, |data| data.readable_face);
        let tip = super::other::panel(
            super::other::back(name.unwrap_or_default(), face),
            (face_width + 2.0 * space::S, space::S, face_width),
            profile.card(),
            words,
        );
        // Beside the card, toward the middle of the window, standing on its bottom edge.
        let toward = if left_half { Vec2::X } else { -Vec2::X };
        let anchor = Anchor::new(
            card,
            Vec2::new(1.0 - inward, 1.0),
            Vec2::new(inward, 1.0),
            toward * space::S,
        );
        (tip, anchor)
    } else {
        let cost = object.and_then(|object| object.cost.as_deref());
        let tip = permission.panel(cost.unwrap_or_default(), half_width, words);
        let anchor = Anchor::new(
            card,
            Vec2::new(0.5, 0.0),
            Vec2::new(inward, 1.0),
            -Vec2::Y * space::S,
        );
        (tip.passes(true), anchor)
    };
    tip.layer_depth = kit_ui::element::LayerDepth::Foreground;
    layer.float(floats::INSPECTOR, Some(tip));
    layer.anchor_float(floats::INSPECTOR, anchor, FloatLook::default());
    permission.back_face()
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
