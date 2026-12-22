//! Put adjacent menu controls in one instance range. Their labels follow
//! the range, but a popup, an intervening flat panel and the incoming page
//! must still keep their paint order relative to the controls they cover.
//! Move sort keys before the frame copies any draw records.

use glam::{Mat4, Vec2};

use super::footprint::{Rect, screen_rect};
use super::{band_of, record_index};
use crate::frame::{Draw, MenuFace};
use kit_base::paint::MenuSurface;

pub(super) fn group(
    keys: &mut [u64],
    draws: &[Draw],
    (view_projection, card): (&Mat4, Vec2),
    faces: &mut Vec<MenuFace>,
    batch: bool,
) {
    // Flat bands keep push order. Locate both ends before moving any keys.
    faces.retain_mut(|face| {
        let position = |pushed: u32| {
            keys.partition_point(|&key| {
                let band = band_of(key);
                (band as usize) < face.band as usize
                    || (band == face.band && record_index(key) < pushed as usize)
            }) as u32
        };
        face.paint = position(face.paint.start)..position(face.paint.end);
        !face.paint.is_empty()
    });
    faces.sort_unstable_by_key(|face| face.paint.start);
    if !batch {
        return;
    }
    let mut first = 0;
    for at in 1..faces.len() {
        let face = &faces[at];
        let previous = &faces[at - 1];
        // The records between two sheets include the overlay's own flat paint, which the
        // later sheet's faces must stay above. Within a sheet, an intervening flat panel
        // (such as a form group behind a later row of buttons) must also stay below any
        // face it overlaps.
        if face.band != previous.band
            || face.sheet != previous.sheet
            || face.opacity.to_bits() != previous.opacity.to_bits()
            || matches!(face.material, MenuSurface::Popup | MenuSurface::Panel)
            || faces[first..at]
                .iter()
                .any(|earlier| overlaps(earlier, face))
            || covers_face(
                &keys[previous.paint.end as usize..face.paint.start as usize],
                &keys[face.paint.start as usize..face.paint.end as usize],
                draws,
                view_projection,
                card,
            )
        {
            first = at;
            continue;
        }
        let start = previous.paint.end;
        let len = face.paint.end - face.paint.start;
        keys[start as usize..face.paint.end as usize].rotate_right(len as usize);
        faces[at].paint = start..start + len;
    }
}

/// Whether any flat record in `intervening` overlaps the screen footprint of `face`'s own
/// records. Rotating `face` ahead of such a record would paint that record over the face.
fn covers_face(
    intervening: &[u64],
    face: &[u64],
    draws: &[Draw],
    view_projection: &Mat4,
    card: Vec2,
) -> bool {
    if intervening.is_empty() {
        return false;
    }
    let mut bounds: Option<Rect> = None;
    for &key in face {
        let rect = screen_rect(&draws[record_index(key)], view_projection, card);
        if rect[0] >= rect[2] || rect[1] >= rect[3] {
            continue;
        }
        bounds = Some(match bounds {
            Some(union) => [
                union[0].min(rect[0]),
                union[1].min(rect[1]),
                union[2].max(rect[2]),
                union[3].max(rect[3]),
            ],
            None => rect,
        });
    }
    let Some(bounds) = bounds else {
        return false;
    };
    intervening.iter().any(|&key| {
        let rect = screen_rect(&draws[record_index(key)], view_projection, card);
        rect[0] < bounds[2] && bounds[0] < rect[2] && rect[1] < bounds[3] && bounds[1] < rect[3]
    })
}

fn overlaps(a: &MenuFace, b: &MenuFace) -> bool {
    let (a, b) = (a.rect, b.rect);
    a.x < b.right() && b.x < a.right() && a.y < b.bottom() && b.y < a.bottom()
}

/// Inspection can keep a subset of the painted records. Remap the sorted
/// intervals in a single walk because their push indices no longer ascend.
pub(super) fn filter(faces: &mut Vec<MenuFace>, kept: &[bool]) {
    let mut at = 0;
    let mut count = 0;
    let mut position = |end: u32| {
        while at < end as usize {
            count += u32::from(kept[at]);
            at += 1;
        }
        count
    };
    faces.retain_mut(|face| {
        face.paint = position(face.paint.start)..position(face.paint.end);
        !face.paint.is_empty()
    });
}
