use super::super::scene::Table;
use super::{PileShown, ZONES, bottom_pose};

impl Table {
    /// Space occupied by piles at the upper left, as a fraction of half
    /// the screen. Include the base and top of a tall library when pitched.
    pub(in crate::table) fn upper_left_inset(&self) -> f32 {
        let mut inset = 0_f32;
        let camera = self.camera();
        let size = camera.window.size;
        let upper_edge = size.height * self.layout().pile.upper_edge_fraction;
        for (side, region) in self.layout().regions.iter() {
            if !region.turned() || !self.layout().shows(side) {
                continue;
            }
            for zone in ZONES
                .into_iter()
                .chain([vellum_protocol::protocol::ZoneName::Ante])
            {
                if !self.layout().pile_visible(zone) {
                    continue;
                }
                // A cached pile can still have a count after its last card has moved.
                let Some((_, top)) = self.pile(Some(side), zone) else {
                    continue;
                };
                let pile = self.objects().piles[PileShown::index(Some(side), zone)];
                let base = bottom_pose(
                    camera.data.card,
                    pile.base,
                    pile.scale,
                    pile.tilt,
                    pile.skew,
                );
                if camera.project(base.position).x >= 0. {
                    continue;
                }
                for corners in [camera.card_corners(base.transform()), top] {
                    if corners.iter().all(|p| p.y > upper_edge) {
                        continue;
                    }
                    for point in corners {
                        let x = size.ndc(point.x, point.y).x;
                        inset = inset.max(1. + x);
                    }
                }
            }
        }
        inset
    }
}
