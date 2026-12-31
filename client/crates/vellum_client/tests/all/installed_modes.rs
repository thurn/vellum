//! The modes a test app starts with. The library's own constructors install no game rules, so
//! an app built by them can't host a room.

use vellum_client::app::AppModes;
use vellum_client::session::{ModeFactory, Selection};
use vellum_module::Modes;

#[path = "../../src/test_modes/registered.rs"]
mod registered;

pub(crate) fn modes() -> AppModes {
    let games = ModeFactory::new(
        |id| Selection::find(id, &Modes::new(registered::MODES).unwrap(), &[]),
        registered::VERSIONS,
    );
    AppModes {
        games,
        ..AppModes::default()
    }
}
