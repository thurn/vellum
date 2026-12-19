//! How the app recognises and re-shows the room it hosts itself.

use super::{Hosting, Input};
use vellum_link::Invite;

impl Hosting {
    /// Whether `invite` reaches this room: its endpoint key is the room's. The relay part
    /// can differ between links to one room, so only the key is compared.
    pub(crate) fn owns(&self, invite: &Invite) -> bool {
        // Until the endpoint opens the invite is unset, and no invite reaches the room yet.
        self.shared
            .invite
            .get()
            .is_some_and(|own| Invite::parse(own).is_ok_and(|own| own.key == invite.key))
    }

    /// Shows the host the room again, as when it opens.
    pub(crate) fn show(&self) {
        let state = self.shared.lock();
        self.shared
            .inbox
            .send(Input::Room(state.view(&self.shared, 0)));
    }
}
