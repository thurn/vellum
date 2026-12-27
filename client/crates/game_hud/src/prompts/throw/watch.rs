//! Another player's throw: their mat over the dimmed table, the flight they saw and the cards it
//! touched. It is drawn from the script's step alone and takes no input.

use game_play::verbs::Throwing;
use game_table::faces::{CARD_BACK, Faces};
use game_table::table::Table;
use glam::{Affine3A, Vec2};
use kit_base::geometry::plane::ScreenPlane;
use kit_base::tokens::color;
use kit_frame::frame::{Band, Draw, FrameBuilder};
use vellum_protocol::protocol::{ObjectView, PlayerView};
use vellum_protocol::throw::Mat;

use super::flight::{Card, Flight, faded, layers};
use super::layout::{Layout, bounds};

const MS: u64 = 1_000_000;

/// Draws `thrown` as its step stands. `view` is the table before the script, which holds every
/// permanent on the mat.
pub fn draw(
    thrown: Throwing<'_>,
    view: Option<&PlayerView>,
    table: &Table,
    faces: &Faces,
    plane: &ScreenPlane,
    builder: &mut FrameBuilder,
) {
    let tuning = table.data().pointer.throw;
    let mat = Mat::new(u16::try_from(thrown.mat.len()).unwrap_or(u16::MAX));
    let layout = Layout::new(table.profile(), mat, tuning, 1.0);
    let fading = u64::from(tuning.fade_ms) * MS;
    let (from, to, now) = (thrown.over.from, thrown.over.to, thrown.now);
    let edge = now.saturating_sub(from).min(to.saturating_sub(now));
    #[expect(clippy::cast_precision_loss, reason = "a fade is short")]
    let alpha = (edge as f32 / fading as f32).min(1.0);

    let face = |object: &ObjectView| {
        view.and_then(|view| faces.list().find_object_in_view(object, view))
            .unwrap_or(CARD_BACK)
    };
    let window = table.profile().window().size;
    let window = Vec2::new(window.width, window.height);
    builder.draw(
        Band::Layer,
        Draw::panel(
            plane.layer_transform(bounds(window / 2.0, window)),
            faded(color::TRAY_SHADE, alpha),
            [0; 4],
            window,
            0.0,
            0.0,
        ),
    );
    for (cell, slot) in (0..mat.cards).zip(thrown.mat) {
        let lying = view
            .and_then(|view| view.objects.iter().find(|object| object.slot == *slot))
            .map_or(CARD_BACK, face);
        let (quality, front, back) = layers(faces, lying);
        let transform = plane.layer_transform(layout.cell(cell))
            * Affine3A::from_scale(builder.card().recip().extend(1.0));
        builder.draw(
            Band::Layer,
            Draw::card(
                transform,
                faded([255; 4], alpha),
                quality,
                front,
                back,
                0.0,
                0.0,
            ),
        );
    }

    let card = Card {
        face: face(thrown.object),
        faces,
        plane,
        alpha,
    };
    // The step ends as the mat has faded out, after the landing has been shown as long as the
    // thrower sees it. Whatever time comes before the flight shows the mat.
    let after = u64::from(tuning.flight_ms) + u64::from(tuning.result_ms);
    let start = to.saturating_sub(after * MS + fading).max(from);
    if now < start {
        card.held(layout, thrown.release, builder);
    } else {
        Flight::new(thrown.release, start).draw(now, layout, &card, builder);
    }
}
