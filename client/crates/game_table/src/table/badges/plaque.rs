//! The plaque at a permanent's foot: its power and toughness, its loyalty or its defense.

use glam::{Affine3A, Vec2};
use kit_base::tokens::{badge, color};
use kit_frame::frame::FrameBuilder;
use vellum_protocol::protocol::{ObjectView, StationView};

use super::{Badges, On, Plate};
use crate::faces::ListedFace;
use game_art::badges::{Label, plaque};
use game_art::faces::is_face_down_spell;

impl Badges {
    /// The number at the left foot changes with devotion, independently of the plaque at
    /// the right (`3yHFc9e6JEM` 25:59.8 to 26:00.0). Return the space it takes beside a tag.
    pub(super) fn write_devotion(
        &self,
        count: u64,
        corner: (Vec2, f32),
        card: (Affine3A, &On),
        left: &mut usize,
        builder: &mut FrameBuilder,
    ) -> f32 {
        let colors = (color::GOLD, badge::PLAQUE_BORDER);
        self.write_foot_plate(&Label::devotion(count), colors, corner, card, left, builder)
    }

    /// The charge counters of a permanent with a station symbol, first at the left foot and "0"
    /// included, on a plate that turns brown once a symbol is reached (`lD1ugQMKlDo` 1:04:15.2,
    /// `T3rHEyTB-xw` 5:33.0). Return the space it takes beside what follows.
    pub(super) fn write_station(
        &self,
        station: &StationView,
        corner: (Vec2, f32),
        card: (Affine3A, &On),
        left: &mut usize,
        builder: &mut FrameBuilder,
    ) -> f32 {
        let colors = if station.reached() {
            (
                badge::STATION_PLATE_REACHED,
                badge::STATION_PLATE_REACHED_EDGE,
            )
        } else {
            (badge::STATION_PLATE, badge::STATION_PLATE_EDGE)
        };
        let label = Label::station(station.counters);
        self.write_foot_plate(&label, colors, corner, card, left, builder)
    }

    /// Draws `label` on a square plate of these `(fill, edge)` colors at the left foot, past
    /// the `taken` millimetres that plates before it use. Return the space it takes.
    fn write_foot_plate(
        &self,
        label: &Label,
        (fill, edge): ([u8; 4], [u8; 4]),
        (corner, taken): (Vec2, f32),
        (card, on): (Affine3A, &On),
        left: &mut usize,
        builder: &mut FrameBuilder,
    ) -> f32 {
        let em = self.em();
        let tuning = self.tuning().counter;
        let height = tuning.height * em;
        let (numerals, width) = self.fit_label(
            label,
            self.tuning().plaque.numerals * em,
            tuning.padding * em,
            height,
            corner.x - tuning.left * em - taken,
        );
        let plate = Plate {
            at: -corner
                + Vec2::new(
                    tuning.left * em + taken + width / 2.0,
                    tuning.bottom * em + height / 2.0,
                ),
            size: Vec2::new(width, height),
            radius: tuning.gap * em,
            border: tuning.border * em,
            fill,
            edge,
            numerals,
        };
        let _ = self.badge(&plate, (None, label), (card, on), left, builder);
        width + tuning.gap * em
    }

    /// Draws the plaque of `object`, its power and toughness, its loyalty or its defense, at
    /// the foot of a card's right edge, if it has one. Returns where the room for labels at the
    /// foot ends: the plaque's left edge, or the face's right one with no plaque there.
    pub(super) fn write_plaque(
        &self,
        (object, face): (&ObjectView, Option<&ListedFace>),
        corner: Vec2,
        (card, on): (Affine3A, &On),
        left: &mut usize,
        builder: &mut FrameBuilder,
    ) -> f32 {
        // The face of a spell cast face down prints its power and toughness, as Arena's does.
        if is_face_down_spell(object) {
            return corner.x;
        }
        let Some((label, fill)) = plaque(object, face) else {
            return corner.x;
        };
        let em = self.em();
        let plaque = self.tuning().plaque;
        let height = plaque.height * em;
        let max_width = 2.0 * (corner.x - plaque.right * em);
        let (numerals, width) = self.fit_label(
            &label,
            plaque.numerals * em,
            plaque.padding * em,
            plaque.min_width * em,
            max_width,
        );
        // A battle lying landscape (`rows::sideways`) wears its defense upright, in the middle
        // of its long foot, where MTG Arena draws it (`2VW6ZzmS8U4` 24:21.0, 33:47.0): the
        // plate is laid on the card turned back a quarter turn, whose foot is the card's
        // right edge.
        let landscape = object.is_battle() && !object.tapped && object.pt.is_none();
        let (card, at) = if landscape {
            let bottom = -corner.x + plaque.bottom * em;
            let upright = card * Affine3A::from_rotation_z(std::f32::consts::FRAC_PI_2);
            (upright, Vec2::new(0.0, bottom + height / 2.0))
        } else {
            let right = corner.x - plaque.right * em;
            let bottom = -corner.y + plaque.bottom * em;
            (card, Vec2::new(right - width / 2.0, bottom + height / 2.0))
        };
        let plate = Plate {
            at,
            size: Vec2::new(width, height),
            radius: plaque.radius * em,
            border: plaque.border * em,
            fill,
            edge: badge::PLAQUE_BORDER,
            numerals,
        };
        let _ = self.badge(&plate, (None, &label), (card, on), left, builder);
        if landscape {
            corner.x
        } else {
            at.x - width / 2.0
        }
    }
}
