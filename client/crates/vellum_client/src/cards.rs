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
use vellum_protocol::match_play::MatchId;
use vellum_protocol::prompt::ShapeBody;
use vellum_protocol::protocol::{PlayerView, StackItem, Status};
use vellum_protocol::{GameUpdate, SessionId};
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
    /// The latest local game announced by the session. A retired worker can still emit.
    session: Option<SessionId>,
    match_id: Option<MatchId>,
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
        let mut given = self.lock();
        *given = Given {
            session: given.session,
            ..Given::default()
        };
    }

    /// Announces a new local game before any of its views, excluding any later views of
    /// the retired game from the same inbox.
    pub fn started(&self, session: SessionId, game: Option<String>, resumed: bool) {
        let mut given = self.lock();
        given.session = Some(session);
        self.inbox.send(Input::GameStarted {
            session,
            game,
            resumed,
        });
    }

    /// Gives the client `records` for a game of the decklists `lists`, unless the client was
    /// last given them. `records` is called only when they are sent.
    pub fn decks(
        &self,
        match_id: Option<MatchId>,
        lists: Vec<Vec<(u8, String)>>,
        records: impl FnOnce() -> CardRecords,
    ) {
        let mut given = self.lock();
        given.select_match(match_id);
        if given.decks.as_ref() == Some(&lists) {
            return;
        }
        let records = records();
        // The first view can precede this decklist, including a resumed sideboard break.
        // Keep the records already given for that break and those offered in earlier games.
        if match_id.is_some() {
            self.send_records(&mut given, records);
        } else {
            given.sent = Some(FaceList::from_records(&records));
            given.asked.clear();
            self.inbox.send(Input::Cards(Box::new(records)));
        }
        given.decks = Some(lists);
    }

    /// Hands the client `update`, after the records of every card its view names that the
    /// client's face list lacks. The records and the view are sent under one lock, so records
    /// that another thread gives meanwhile (`decks`) cannot come between them.
    pub fn give(&self, update: GameUpdate) {
        let mut given = self.lock();
        if given
            .session
            .is_some_and(|session| update.session != session)
        {
            return;
        }
        given.select_match(update.view.match_view.as_ref().map(|view| view.match_id));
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
        // So can a choice of a token to create, whose options show tokens that nobody has yet.
        let offered = offered_tokens(view)
            .filter(|key| (given.sent.as_ref()).is_none_or(|faces| faces.find(key).is_none()));
        let missing: BTreeSet<String> = view
            .objects
            .iter()
            .filter(|object| {
                (given.sent.as_ref()).is_none_or(|faces| faces.faceless_object(object))
            })
            .flat_map(|object| {
                (object.printed_name().into_iter()).chain(object.token_printing.as_deref())
            })
            .chain(abilities)
            .chain(offered)
            .chain(game_art::faces::sideboard_cards(view).filter(|name| {
                given
                    .sent
                    .as_ref()
                    .is_none_or(|faces| faces.find(name).is_none())
            }))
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
        self.send_records(given, found);
    }

    fn send_records(&self, given: &mut Given, found: CardRecords) {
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

impl Given {
    fn select_match(&mut self, match_id: Option<MatchId>) {
        if self.match_id != match_id {
            *self = Self {
                session: self.session,
                match_id,
                ..Self::default()
            };
        }
    }
}

/// The record keys of the tokens that the open chooser of `view` offers to create.
fn offered_tokens(view: &PlayerView) -> impl Iterator<Item = &str> {
    let options = match &view.status {
        Status::Deciding { decision } => match &decision.prompt.body {
            ShapeBody::Mode {
                selection: Some(selection),
                ..
            } => selection.options.as_slice(),
            _ => &[],
        },
        _ => &[],
    };
    (options.iter()).filter_map(|option| option.token_printing.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use vellum_messages::Msg;
    use vellum_protocol::prompt::{ModeOption, ModeSelection, PartName, PromptView, Purpose};
    use vellum_protocol::protocol::{DecisionId, DecisionView, Kind, PlayerState, SessionId};

    #[test]
    fn best_of_three_local_card_feed_drops_a_retired_game_view() {
        let (send, receive) = std::sync::mpsc::channel();
        let feed = CardFeed::new(Inbox::new(send, || true));
        let first = SessionId(1);
        let second = SessionId(2);
        let view = PlayerView::neutral(PlayerState::neutral(20), PlayerState::neutral(20));
        feed.started(second, None, false);
        feed.give(GameUpdate {
            session: first,
            view: view.clone(),
        });
        feed.give(GameUpdate {
            session: second,
            view,
        });

        let inputs: Vec<_> = receive.try_iter().collect();
        assert!(matches!(
            inputs.as_slice(),
            [Input::GameStarted { session, .. }, Input::Update(update)]
                if *session == second && update.session == second
        ));
    }

    /// In a game whose decklists the session doesn't know, the chooser of a token to create had
    /// no card to draw: its options are tokens that no object of the view is yet.
    #[test]
    fn a_choice_of_a_token_brings_the_tokens_records() {
        let link = vellum_card_store::STORE
            .card("Bake into a Pie")
            .and_then(|record| record.tokens.into_iter().next())
            .expect("the store links the card's Food");
        let key = vellum_session::card_records::token_printing_key(&link.name, &link.scryfall_id);
        let option = ModeOption {
            label: Msg::literal(link.name),
            candidate: Some(0),
            additional_cost: None,
            name: None,
            pawprints: None,
            token_printing: Some(key.clone().into_boxed_str()),
            face_down: false,
            player: None,
            sticker: None,
        };
        let body = ShapeBody::Mode {
            about: Vec::new(),
            piles: Vec::new(),
            selection: Some(ModeSelection {
                remaining: 1,
                repeat: false,
                picked: vec![0],
                options: vec![option],
                spree: None,
                shared: None,
                range: false,
                optional: false,
                budget: None,
            }),
            displays: Vec::new(),
        };
        let title = Msg::literal("Choose One");
        let prompt = PromptView::new(
            Purpose::CreateTokenKind,
            PartName::Pick,
            title,
            Vec::new(),
            body,
        );
        let mut view = PlayerView::neutral(PlayerState::neutral(20), PlayerState::neutral(20));
        view.status = Status::Deciding {
            decision: DecisionView {
                id: DecisionId {
                    session: SessionId(1),
                    seq: 1,
                },
                kind: Kind::Mode,
                candidates: Vec::new(),
                resolving: None,
                resolving_above: 0,
                prompt: Box::new(prompt),
                pass_to: None,
                pass_on: None,
                source: None,
                halt: false,
                cancellable: false,
                undo: 0,
                undo_depth: 0,
                refused: Vec::new(),
                acting_for: None,
                shortcuts: Vec::new(),
            },
        };

        let (sender, inputs) = std::sync::mpsc::channel();
        CardFeed::new(Inbox::new(sender, || true)).give(GameUpdate {
            session: SessionId(1),
            view,
        });
        let Ok(Input::Cards(records)) = inputs.recv() else {
            panic!("the records come before the view");
        };
        assert!(records.tokens.contains_key(&key), "no record for {key}");
    }
}
