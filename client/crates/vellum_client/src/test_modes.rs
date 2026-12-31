//! Mode registrations for tests that start solo games and hosted rooms without the app.

use crate::session::{ModeFactory, Selection};
use vellum_module::Modes;

mod registered;

pub(crate) fn installed_modes() -> ModeFactory {
    ModeFactory::new(
        |id| Selection::find(id, &Modes::new(registered::MODES).unwrap(), &[]),
        registered::VERSIONS,
    )
}
