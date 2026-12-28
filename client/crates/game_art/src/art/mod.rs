//! Artwork for the game HUD, in its own drawing coordinates.

pub mod blessing;
pub mod companion;
pub mod crown;
pub mod day_night;
pub mod die;
pub mod initiative;
pub mod no_life;
pub mod orb;
mod orb_coords;
pub mod protection;
pub mod spinner;
pub mod story;
pub mod turn;

use kit_base::atlas::artwork::{CoverageLayer, LayerCell};
use kit_base::data::profiles::Profiles;

/// The game HUD's atlas cells, also supplied by the headless stub.
pub fn atlas_cells(profiles: &Profiles) -> impl Iterator<Item = LayerCell> {
    orb::atlas_cells(profiles)
        .chain(turn::atlas_cells())
        .chain(spinner::atlas_cells())
        .chain(day_night::atlas_cells())
        .chain(die::atlas_cells())
}

/// The game HUD's coverage artwork rasterized by the host.
#[must_use]
pub fn atlas_artwork(profiles: &Profiles) -> Vec<CoverageLayer> {
    let mut artwork = orb::atlas_artwork(profiles);
    artwork.extend(turn::atlas_artwork());
    artwork.extend(spinner::atlas_artwork());
    artwork.extend(day_night::atlas_artwork());
    artwork.extend(die::atlas_artwork());
    artwork
}
