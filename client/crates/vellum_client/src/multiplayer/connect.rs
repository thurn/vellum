//! The one place that connects a `Live` session to multiplayer. Both the standalone `vellum`
//! binary (`app/run.rs`) and the library that `Vellum.app` loads (`app/feeds.rs`) build their
//! `Live` through this, so that neither can host or join without the other: a `Live` without
//! `hosting_with` refuses `OpenRoom`, and one without `joining_as` refuses `Join` and `Rejoin`,
//! each with `SessionError::Disconnected`.

use std::path::{Path, PathBuf};

use vellum_link::{Link, LinkError};
use vellum_link_iroh::{Identity, IrohHost, IrohLink};

use super::{Dial, Endpoint, Guest};
use crate::session::Live;

/// `live`, able to host rooms on the endpoint `open` opens and to join games as the guest
/// `make` builds. `data` is the data folder the guest keeps its `multiplayer/` files in (none
/// when the app has no data folder).
#[must_use]
pub fn connect(
    live: Live,
    data: Option<PathBuf>,
    open: impl FnMut(&Path) -> Result<Endpoint, LinkError> + Send + 'static,
    mut make: impl FnMut(Option<PathBuf>) -> Guest + 'static,
) -> Live {
    live.hosting_with(open)
        .joining_as(move || make(data.clone()))
}

/// `live`, connected to multiplayer over iroh, the network an installed app uses.
#[must_use]
pub fn connect_iroh(live: Live, data: Option<PathBuf>) -> Live {
    connect(live, data, open_endpoint, guest)
}

/// Opens the endpoint a hosted room's guests reach, with the key kept in the file at `key`
/// (`Identity::open` makes the key if the file is new).
pub fn open_endpoint(key: &Path) -> Result<Endpoint, LinkError> {
    let identity = Identity::open(key)?;
    let (host, invite) = IrohHost::open(identity)?;
    let accepting = host.clone();
    Ok(Endpoint {
        invite,
        accept: Box::new(move || {
            accepting
                .accept()
                .map(|link| Box::new(link) as Box<dyn Link>)
        }),
        close: Box::new(move || {
            let _ = host.close();
        }),
    })
}

/// A guest that dials over iroh with the install's one guest key,
/// `<data>/multiplayer/guest.key`. Without a data folder it has no key file and cannot dial.
/// `Joining` sets its name from the command.
pub fn guest(data: Option<PathBuf>) -> Guest {
    let key = data
        .as_ref()
        .map(|data| data.join("multiplayer").join("guest.key"));
    let dial: Dial = Box::new(move |invite| {
        let key = key.as_ref().ok_or(LinkError::Closed)?;
        if let Some(folder) = key.parent() {
            std::fs::create_dir_all(folder).map_err(|e| LinkError::Io(e.to_string()))?;
        }
        let link = IrohLink::connect(Identity::open(key)?, invite)?;
        Ok(Box::new(link) as Box<dyn Link>)
    });
    Guest::new(String::new(), data, dial)
}
