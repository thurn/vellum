//! Only the app has a catalog. A session asks for one mode when a player starts a game.

use vellum_module::{Mode, Modes};
use vellum_module_client::ClientRegistration;
use vellum_protocol::{CONSTRUCTED_MODE, DECKS, StartRequest};
use vellum_session::{SessionError, SessionId};

use super::Live;

/// The callbacks for one game. A mode can supply either contribution on its own.
#[derive(Default)]
pub struct Selection {
    rules: Option<&'static Mode>,
    client: Option<&'static ClientRegistration>,
}

impl Selection {
    /// Match both contributions by stable ID, independent of either list's order.
    #[must_use]
    pub fn find(id: &str, modes: &Modes, clients: &'static [ClientRegistration]) -> Self {
        Self {
            rules: modes.get(id),
            client: clients.iter().find(|entry| entry.id.as_str() == id),
        }
    }
}

/// A function pointer keeps the installed lists in the app, even across session restarts.
#[derive(Clone, Copy)]
pub struct ModeFactory {
    select: fn(&str) -> Selection,
    pub(crate) module_versions: &'static [(&'static str, &'static str)],
}

impl Default for ModeFactory {
    fn default() -> Self {
        Self::new(|_| Selection::default(), &[])
    }
}

impl ModeFactory {
    /// Bind mode lookup to the enabled module versions generated for the app.
    #[must_use]
    pub const fn new(
        select: fn(&str) -> Selection,
        module_versions: &'static [(&'static str, &'static str)],
    ) -> Self {
        Self {
            select,
            module_versions,
        }
    }

    fn select(self, request: &StartRequest) -> Selection {
        // New modules can offer decks outside the built-in catalog. Legacy requests
        // still use the protocol's format aliases and implicit deck selection.
        match &request.mode {
            Some(mode) => self.by_id(&mode.id),
            None => request
                .normalized_mode(&DECKS)
                .map_or_else(|_| Selection::default(), |mode| self.by_id(&mode.id)),
        }
    }

    pub(crate) fn room(
        self,
        selected: &vellum_protocol::SelectedMode,
    ) -> Option<vellum_session::RoomMode> {
        vellum_session::RoomMode::resolve(selected, self.by_id(&selected.id).rules)
    }

    fn by_id(self, id: &str) -> Selection {
        if id == CONSTRUCTED_MODE {
            Selection::default()
        } else {
            (self.select)(id)
        }
    }
}

impl Live {
    pub(super) fn start_game(&mut self, request: &StartRequest) -> Result<(), SessionError> {
        let selection = self.modes.select(request);
        let session = match selection.rules {
            Some(mode) => self.sessions.start_mode(request, mode),
            None => self.sessions.start(request),
        }?;
        self.table = selection.client.map(|client| (session, client));
        Ok(())
    }

    /// The table contribution belongs only to the game that selected it.
    #[must_use]
    pub fn table_registration(&self, session: SessionId) -> Option<&'static ClientRegistration> {
        self.table
            .filter(|(id, _)| *id == session)
            .map(|(_, client)| client)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::{Session, Setup};
    use app_client::command::{Reply, SessionCommand};
    use vellum_host::Inbox;
    use vellum_module::{Deck, Format, Msg};
    use vellum_protocol::{MatchLength, SelectedMode};

    const UNUSED: Mode = Mode {
        assign: Some(|_, _| panic!("unused assignment")),
        prepare: Some(|_, _| panic!("unused preparation")),
        ..Mode::new("unused", Format::CONSTRUCTED, &[])
    };
    const CHOSEN: Mode = Mode {
        assign: Some(|_, _| Err(Msg::error_cause("chosen assignment".to_owned()))),
        ..Mode::new(
            "chosen",
            Format::CONSTRUCTED,
            &[Deck {
                key: "mine",
                lists: &[],
            }],
        )
    };

    #[test]
    fn installed_mode_factory_selects_only_the_requested_callbacks() {
        const CLIENTS: &[ClientRegistration] = &[
            ClientRegistration::new("chosen"),
            ClientRegistration {
                seat_badges: Some(|_, _| panic!("unused badge")),
                ..ClientRegistration::new("unused")
            },
        ];
        let modes = ModeFactory::new(
            |id| Selection::find(id, &Modes::new(&[UNUSED, CHOSEN]).unwrap(), CLIENTS),
            &[],
        );
        let request = StartRequest {
            mode: Some(SelectedMode {
                id: "chosen".to_owned(),
                options: std::collections::BTreeMap::new(),
                module: None,
            }),
            match_length: MatchLength::One,
            format: None,
            opponents: None,
            agent: "random".to_owned(),
            seed: Some(1),
            fair: false,
            deck: "mine".to_owned(),
            opponent_deck: None,
            work: None,
            ante: false,
        };
        let empty = Setup::default().modes.select(&request);
        assert!(empty.rules.is_none() && empty.client.is_none());
        assert_eq!(modes.select(&request).client.unwrap().id, CHOSEN.id);
        let (sender, _receiver) = std::sync::mpsc::channel();
        let setup = Setup {
            modes,
            ..Setup::default()
        };
        let mut live = setup.build_connected(Inbox::new(sender, || true), |live, _| live);
        let Reply::Started(Err(SessionError::Deck { reason })) =
            live.run(SessionCommand::Start(request))
        else {
            panic!("the selected assignment should reject the deck");
        };
        assert_eq!(reason, Msg::error_cause("chosen assignment".to_owned()));
    }
}
