//! The card records the session thread gives the client (`Input::Cards`), from which the client
//! lists the faces it can draw. A card whose name has no listed face is drawn as the card back,
//! and the client reports it (`Client::take_faceless`).
//!
//! Every path that feeds the client views hands each one over through [`CardFeed::give`], which
//! first sends the records of every card the view names that the client's face list lacks, so a
//! view can never reach the client ahead of its records. A game against an agent also gives the
//! records of both decklists and sideboards when it starts or resumes ([`CardFeed::decks`]), so
//! that the host prepares their faces before they are needed. A prepared game, such as a card's
//! playground example, and a game joined as a guest have no decklist the session knows, and get
//! their records only by view. A card no decklist lists, such as a commander, is given by view
//! too.
//!
//! Each `Input::Cards` replaces the client's face list, and the host then prepares every face of
//! the new list again. When a later view in the same game names a card the list lacks, the feed
//! sends only the newly found records as `Input::MoreCards`, which appends them so the host grows
//! its face arrays around the faces already uploaded instead of resetting them to placeholders.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};

use app_client::Input;
use game_art::faces::{FaceList, stack_items};
use vellum_host::Inbox;
use vellum_protocol::GameUpdate;
use vellum_protocol::protocol::{PlayerView, StackItem};
use vellum_session::card_records::{CardRecords, CardRecordsRequest, card_records};

/// The records last given to the client, shared by the session thread and the callback that
/// receives a game's updates, which runs on the game's own threads.
#[derive(Clone)]
pub struct CardFeed {
    inbox: Inbox,
    given: Arc<Mutex<Given>>,
}

/// What the client's face list was last made from.
#[derive(Default)]
struct Given {
    /// The decklists, main decks then sideboards, whose records were last given in full; none
    /// when the list was built only from views.
    decks: Option<Vec<Vec<(u8, String)>>>,
    /// The face list the client made from the records sent so far, which says, as the client
    /// would, which cards of a view it can draw. None before any were sent.
    sent: Option<FaceList>,
    /// The names asked for by view since `sent` was last replaced, each asked for once, so that
    /// a name the card store does not know is not asked for on every view.
    asked: BTreeSet<String>,
}

impl CardFeed {
    #[must_use]
    pub fn new(inbox: Inbox) -> Self {
        Self {
            inbox,
            given: Arc::default(),
        }
    }

    /// Forgets what the client was given, so the next game's records are sent in full. A session
    /// calls this when the client's face list is about to be replaced by another feed's (a game
    /// joined as a guest) or by a game with no decklist (a prepared game).
    pub fn forget(&self) {
        *self.lock() = Given::default();
    }

    /// Gives the client `records` for a game of the decklists `lists`, unless the client was
    /// last given them. `records` is called only when they are sent.
    pub fn decks(&self, lists: Vec<Vec<(u8, String)>>, records: impl FnOnce() -> CardRecords) {
        let mut given = self.lock();
        if given.decks.as_ref() == Some(&lists) {
            return;
        }
        let records = records();
        let faces = FaceList::from_records(&records);
        self.inbox.send(Input::Cards(Box::new(records)));
        *given = Given {
            decks: Some(lists),
            sent: Some(faces),
            asked: BTreeSet::new(),
        };
    }

    /// Hands the client `update`, after the records of every card its view names that the
    /// client's face list lacks. The records and the view are sent under one lock, so records
    /// that another thread gives meanwhile (`decks`) cannot come between them.
    pub fn give(&self, update: GameUpdate) {
        let mut given = self.lock();
        self.cover(&mut given, &update.view);
        self.inbox.send(Input::Update(Box::new(update)));
    }

    /// Sends the records of each card `view` names that the client's face list lacks: as
    /// `Input::Cards` for the first records of a game, and as `Input::MoreCards` once a list is
    /// active so existing faces keep their uploaded layers. A token is asked for by its
    /// printing's key too when it has one (`ObjectView::token_printing`), as the table draws it.
    fn cover(&self, given: &mut Given, view: &PlayerView) {
        // An ability can name a card that no object in the view shows. Use the
        // same printing or name that the table uses for the ability's picture.
        let abilities = stack_items(view).filter_map(|item| {
            let StackItem::Ability { name, .. } = item else {
                return None;
            };
            if let Some(faces) = &given.sent
                && faces
                    .ability_source(name, view.ability_printing(item))
                    .is_some()
            {
                return None;
            }
            Some(name.as_str())
        });
        let missing: BTreeSet<String> = view
            .objects
            .iter()
            .filter(|object| {
                (given.sent.as_ref()).is_none_or(|faces| faces.faceless_object(object))
            })
            .flat_map(|object| {
                (object.name.as_deref().into_iter()).chain(object.token_printing.as_deref())
            })
            .chain(abilities)
            .filter(|name| !name.is_empty() && !given.asked.contains(*name))
            .map(str::to_owned)
            .collect();
        if missing.is_empty() {
            return;
        }
        let found = card_records(
            &CardRecordsRequest {
                names: missing.iter().cloned().collect(),
            },
            &vellum_cards::CARDS,
        );
        given.asked.extend(missing);
        if let Some(faces) = given.sent.as_mut() {
            if !found.cards.is_empty() || !found.tokens.is_empty() || !found.printings.is_empty() {
                faces.extend_records(&found);
                self.inbox.send(Input::MoreCards(Box::new(found)));
            }
        } else {
            let faces = FaceList::from_records(&found);
            self.inbox.send(Input::Cards(Box::new(found)));
            given.sent = Some(faces);
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Given> {
        self.given.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
