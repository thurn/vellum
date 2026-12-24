//! The tooltip above a raised card in the hand fan that the viewer may cast from exile
//! or, for its mayhem cost, from the graveyard.

use game_table::profiles::Profile;
use game_table::words::Words;
use glam::Vec2;
use kit_base::tokens::{color, size, space, type_style};
use kit_frame::frame::{Anchor, ElementId, Role};
use kit_ui::element::{Direction, Element, floats, text};
use kit_ui::layout::{FloatLook, Layer};
use kit_ui::widgets::tip_label;
use vellum_messages::Msg;
use vellum_protocol::protocol::{CastDuration, ExileCastKind, ObjectView, ZoneName};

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

/// Shows the permission to play a raised card that costs `cost` above it, without opening a
/// second card face.
pub(super) fn show_permission_tip(
    layer: &mut Layer,
    profile: Profile<'_>,
    inspected: &Inspected,
    cost: &str,
    words: &Words,
) {
    let half_width = profile.window().size.width / 2.0;
    let Some(permission) = inspected.permission_tip else {
        return;
    };
    let mut tip = permission.panel(cost, half_width, words).passes(true);
    tip.layer_depth = kit_ui::element::LayerDepth::Foreground;
    layer.float(floats::INSPECTOR, Some(tip));
    let inward = if inspected.x >= half_width { 1.0 } else { 0.0 };
    let anchor = Anchor::new(
        ElementId(u32::from(inspected.slot.0)),
        Vec2::new(0.5, 0.0),
        Vec2::new(inward, 1.0),
        -Vec2::Y * space::S,
    );
    layer.anchor_float(floats::INSPECTOR, anchor, FloatLook::default());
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
