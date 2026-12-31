//! Only the app has a catalog. A session asks for one mode when a player starts a game.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};

use app_screens::screens::start::SupplementCatalog;
use vellum_cards::CARDS;
use vellum_module::{DeckRole, Mode, Modes};
use vellum_module_client::ClientRegistration;
use vellum_protocol::match_play::MatchId;
use vellum_protocol::{CONSTRUCTED_MODE, DECKS, StartRequest, SupplementLists};
use vellum_session::{SessionError, SessionId, listed_supplement};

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
            client: clients.iter().find(|entry| entry.serves(id)),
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
        // Explicit IDs can name a deck offered only by an installed mode.
        // One historical request selects the shared library by its deck key alone.
        match request.requested_mode_id() {
            Ok(Some(id)) => self.by_id(id),
            Ok(None) => DECKS
                .iter()
                .find(|deck| deck.shared && deck.key == request.deck)
                .map_or_else(Selection::default, |deck| self.by_id(deck.mode_id)),
            _ => Selection::default(),
        }
    }

    /// Whether the installed mode that `request` asks for offers the deck `key`.
    pub(crate) fn offers(self, request: &StartRequest, key: &str) -> bool {
        (self.select(request).rules).is_some_and(|mode| mode.deck(key).is_some())
    }

    pub(crate) fn room(
        self,
        selected: &vellum_protocol::SelectedMode,
    ) -> Option<vellum_session::RoomMode> {
        vellum_session::RoomMode::resolve(selected, self.by_id(&selected.id).rules)
    }

    pub(crate) fn table(self, id: &str) -> Option<&'static ClientRegistration> {
        self.by_id(id).client
    }

    /// What the start screen can offer beside each deck.
    pub(super) fn supplements(self) -> SupplementCatalog {
        let mut catalog = SupplementCatalog {
            attractions: (CARDS.attractions().iter())
                .filter(|card| CARDS.get(card.name).is_some())
                .copied()
                .collect(),
            ..SupplementCatalog::default()
        };
        for deck in DECKS.iter().filter(|deck| !deck.shared) {
            let named = vellum_cards::decks::named(deck.key);
            let cards = named.into_iter().flat_map(|named| {
                [named.list, named.sideboard]
                    .into_iter()
                    .flatten()
                    .map(|&(_, name)| name)
                    .chain(named.commanders.iter().copied())
            });
            if cards.into_iter().any(uses_supplement) {
                catalog
                    .decks
                    .insert(deck.key.to_owned(), SupplementLists::default());
            }
        }
        let ids: BTreeSet<_> = (DECKS.iter().map(|deck| deck.mode_id))
            .chain(self.module_versions.iter().map(|&(id, _)| id))
            .collect();
        for mode in ids.into_iter().filter_map(|id| self.by_id(id).rules) {
            if mode.format.decks().contains(&DeckRole::SharedLibrary) {
                continue;
            }
            if mode.limited {
                catalog.limited.push(mode.id.as_str().to_owned());
            }
            for deck in mode.decks {
                let listed = listed_supplement(deck.lists);
                let mut cards = deck.lists.iter().flat_map(|list| list.cards);
                if !listed.is_empty() || cards.any(|&(_, name)| uses_supplement(name)) {
                    catalog.decks.insert(deck.key.to_owned(), listed);
                }
            }
        }
        catalog
    }

    fn by_id(self, id: &str) -> Selection {
        if id == CONSTRUCTED_MODE {
            Selection::default()
        } else {
            (self.select)(id)
        }
    }
}

/// Whether the card has any use for an Attraction deck or sticker sheets. This decides only whether
/// the start screen offers them, and the printed text says so for every card there is.
fn uses_supplement(name: &str) -> bool {
    vellum_card_store::STORE.card(name).is_some_and(|record| {
        (record.faces.iter())
            .filter_map(|face| face.oracle_text.as_deref())
            .any(|text| {
                ["Attraction", "sticker", "{TK}"]
                    .iter()
                    .any(|word| text.contains(word))
            })
    })
}

/// The game can send its first view before the start command returns. The synchronous
/// started callback binds the selection to its session before the game thread runs.
#[derive(Clone, Default)]
pub(super) struct Table(Arc<Mutex<Registrations>>);

#[derive(Default)]
struct Registrations {
    next: Option<&'static ClientRegistration>,
    match_id: Option<MatchId>,
    current: Option<(SessionId, &'static ClientRegistration)>,
}

impl Table {
    fn lock(&self) -> std::sync::MutexGuard<'_, Registrations> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn started(
        &self,
        session: SessionId,
        match_id: Option<MatchId>,
        restored: Option<&'static ClientRegistration>,
    ) {
        let mut registrations = self.lock();
        // A later deal in the same match has a new session but no new start request.
        let client = if match_id.is_some() && match_id == registrations.match_id {
            registrations.current.map(|(_, client)| client)
        } else {
            registrations.next.take().or(restored)
        };
        registrations.current = client.map(|client| (session, client));
        registrations.match_id = match_id;
    }

    fn registration(&self, session: SessionId) -> Option<&'static ClientRegistration> {
        self.lock()
            .current
            .filter(|(id, _)| *id == session)
            .map(|(_, client)| client)
    }

    pub(super) fn bind(&self, update: &mut vellum_protocol::GameUpdate) {
        if let Some(client) = self.registration(update.session) {
            vellum_module_client::bind_places(&mut update.view, std::slice::from_ref(client));
        }
    }
}

impl Live {
    pub(super) fn start_game(&mut self, request: &StartRequest) -> Result<(), SessionError> {
        let selection = self.modes.select(request);
        self.start_with_table(selection.client, |sessions| match selection.rules {
            Some(mode) => sessions.start_mode(request, mode),
            None => sessions.start(request),
        })
        .map(|_| ())
    }

    pub(crate) fn start_with_table(
        &mut self,
        client: Option<&'static ClientRegistration>,
        start: impl FnOnce(&vellum_session::Sessions) -> Result<SessionId, SessionError>,
    ) -> Result<SessionId, SessionError> {
        self.table.lock().next = client;
        let result = start(&self.sessions);
        // A failed start leaves the old game running. Clear the pending selection
        // so a subsequent launch cannot inherit it.
        self.table.lock().next = None;
        result
    }

    /// The table contribution belongs only to the game that selected it.
    #[must_use]
    pub fn table_registration(&self, session: SessionId) -> Option<&'static ClientRegistration> {
        self.table.registration(session)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::{Session, Setup};
    use app_client::command::{Reply, SessionCommand};
    use vellum_host::Inbox;
    use vellum_module::{Deck, Format, Msg};
    use vellum_module_client::{PlayerState, PlayerView, SeatBadge, Side};
    use vellum_protocol::{GameUpdate, MatchLength, SelectedMode};

    const CLIENT: ClientRegistration = ClientRegistration {
        seat_badges: Some(|_, _| {
            vec![SeatBadge {
                key: "mark".to_owned(),
                text: Msg::hud_badge_count(1),
                tip: Msg::hud_badge_emblem(),
                card: None,
                warning: false,
                placement: vellum_module_client::BadgePlacement::Both,
            }]
        }),
        ..ClientRegistration::new("chosen")
    };

    #[test]
    fn active_places_bind_only_the_started_session() {
        let table = Table::default();
        let mut update = GameUpdate {
            session: SessionId(1),
            view: PlayerView::neutral(PlayerState::neutral(20), PlayerState::neutral(20)),
        };
        table.lock().next = Some(&CLIENT);
        table.bind(&mut update);
        assert!(update.view.places.is_none());
        table.started(update.session, Some(MatchId(4)), None);
        table.bind(&mut update);
        assert_eq!(update.view.seat_badges(Side::YOU).count(), 1);
        update.view.places = None;
        table.started(SessionId(2), Some(MatchId(4)), None);
        table.bind(&mut update);
        assert!(update.view.places.is_none());
        update.session = SessionId(2);
        table.bind(&mut update);
        assert_eq!(update.view.seat_badges(Side::YOU).count(), 1);
        update.view.places = None;
        update.session = SessionId(3);
        table.started(update.session, None, None);
        table.bind(&mut update);
        assert!(update.view.places.is_none());

        update.session = SessionId(4);
        table.started(update.session, None, Some(&CLIENT));
        table.bind(&mut update);
        assert_eq!(update.view.seat_badges(Side::YOU).count(), 1);
    }

    const UNUSED: Mode = Mode {
        validate: Some(|_, _| panic!("unused validation")),
        assign: Some(|_, _| panic!("unused assignment")),
        prepare: Some(|_, _| panic!("unused preparation")),
        policy: Some(|_| panic!("unused policy")),
        ..Mode::new(
            "unused",
            vellum_module::Msg::screen_multiplayer,
            Format::CONSTRUCTED,
            &[],
        )
    };
    const CHOSEN: Mode = Mode {
        assign: Some(|_, _| Err(Msg::error_cause("chosen assignment".to_owned()))),
        ..Mode::new(
            "chosen",
            vellum_module::Msg::screen_multiplayer,
            Format::CONSTRUCTED,
            &[Deck {
                key: "mine",
                title: "Mine",
                lists: &[],
            }],
        )
    };

    #[test]
    fn installed_mode_factory_selects_only_the_requested_callbacks() {
        const CLIENTS: &[ClientRegistration] = &[
            CLIENT,
            ClientRegistration {
                seat_badges: Some(|_, _| panic!("unused badge")),
                object_label: Some(|_, _| panic!("unused label")),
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
            supplements: Vec::new(),
        };
        let empty = Setup::default().modes.select(&request);
        assert!(empty.rules.is_none() && empty.client.is_none());
        let selected = modes.select(&request);
        assert_eq!(selected.rules.unwrap().id, CHOSEN.id);
        let table = Table::default();
        let mut update = GameUpdate {
            session: SessionId(1),
            view: PlayerView::neutral(PlayerState::neutral(20), PlayerState::neutral(20)),
        };
        table.started(update.session, None, selected.client);
        table.bind(&mut update);
        let badges: Vec<_> = update.view.seat_badges(Side::YOU).collect();
        assert_eq!(badges.len(), 1);
        assert_eq!(badges[0].key, "chosen:mark");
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
