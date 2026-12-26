//! The board with an Equipment that has reconfigure, whose two abilities cost the same.

use vellum_card_names::names::{GRIZZLY_BEARS, LION_SASH, PLAINS, WETLAND_SAMBAR};
use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Permanent, Scenario};

use super::shorthand::{ISLAND_, LANDS, PLAINS_};

/// Lion Sash is a creature beside Grizzly Bears, so it can attach and has nothing to unattach
/// from: its choice shows one of reconfigure's abilities dimmed beside the other.
pub(super) const RECONFIGURE: &[Scenario] = &[Scenario::new("reconfigure")
    .at(3, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[LION_SASH, GRIZZLY_BEARS, PLAINS, PLAINS, PLAINS])
    .library(P0, LANDS)
    .permanents(P1, &[Permanent::new(WETLAND_SAMBAR), ISLAND_, PLAINS_])
    .library(P1, LANDS)];
