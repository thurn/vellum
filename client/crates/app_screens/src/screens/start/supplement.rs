//! The Attraction deck and the sticker sheets a player brings beside their deck, and the draft of
//! them that their page edits. A single-player game and a room share the page.

use std::collections::BTreeMap;
use std::sync::Arc;

use kit_scene::Context;
use vellum_card::{AttractionCard, SheetId};
use vellum_messages::Msg;
use vellum_module::{BuiltList, BuiltSupplement, DeckRole};
use vellum_protocol::SupplementLists;
use vellum_protocol::match_play::CardCounts;
use vellum_protocol::multiplayer::RoomState;

use super::menu::{MenuAction, Page};
use super::{Command, Request, RoomCommand, State};

/// What the session can take beside a deck, which it sends when it starts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SupplementCatalog {
    /// Every printing of an Attraction that a game can be played with, the printings of one
    /// Attraction together.
    pub attractions: Vec<AttractionCard>,
    /// By its key, what each deck that has a use for either list brings unless its player says
    /// otherwise. The start screen offers the lists for no other deck.
    pub decks: BTreeMap<String, SupplementLists>,
    /// The IDs of the modes whose decks are built from opened cards.
    pub limited: Vec<String>,
}

/// The two lists, each a tab of the page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SupplementKind {
    #[default]
    Attractions,
    StickerSheets,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SupplementMessage {
    /// What the session can take (`Input::Supplements`).
    Catalog(Arc<SupplementCatalog>),
    /// Open the page on what the player brings now, to the room if `room`, else to a
    /// single-player game.
    Edit {
        room: bool,
    },
    Tab(SupplementKind),
    /// Show the printings of the Attraction, or the stickers of the sheet, with this name, or
    /// hide them if they show.
    Inspect(String),
    /// Add or remove one copy of a printing: `unf:218a` or `sunf:12`.
    Copy {
        printing: String,
        add: bool,
    },
    /// Bring the lists as edited, and leave the page.
    Done,
}

/// What a player brings now, and how many cards the rules let them bring.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Brought {
    pub(super) lists: SupplementLists,
    /// Whether the player chose `lists`, or their deck lists them.
    submitted: bool,
    /// What the deck brings when the player submits nothing. `None` in a limited mode, which picks
    /// from the opened cards itself then.
    listed: Option<SupplementLists>,
    limited: bool,
}

impl Brought {
    /// What to submit, or `None` for what comes with the deck.
    fn submission(self) -> Option<SupplementLists> {
        (self.submitted && self.listed.as_ref() != Some(&self.lists)).then_some(self.lists)
    }
}

/// The lists as the page has edited them. Nothing outside the page changes until Done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Draft {
    room: bool,
    brought: Brought,
    pub(super) tab: SupplementKind,
    pub(super) inspected: Option<String>,
}

#[derive(Debug, Default)]
pub(super) struct Supplements {
    pub(super) catalog: Arc<SupplementCatalog>,
    /// What the player brings to a single-player game, by mode ID and deck key.
    solo: BTreeMap<(String, String), SupplementLists>,
    pub(super) draft: Option<Draft>,
    /// Why the session refused the last game over the lists.
    pub(super) refusal: Option<Msg>,
}

/// How many cards `list` has.
pub(super) fn total(list: &CardCounts) -> u32 {
    list.iter().map(|&(copies, _)| u32::from(copies)).sum()
}

pub(super) fn copies(list: &CardCounts, printing: &str) -> u8 {
    (list.iter())
        .find(|(_, listed)| listed == printing)
        .map_or(0, |&(copies, _)| copies)
}

/// How a list names `card`.
pub(super) fn printing(card: &AttractionCard) -> String {
    format!("{}:{}", card.set, card.number)
}

/// How a list names `sheet`.
pub(super) fn sheet_printing(sheet: SheetId) -> String {
    format!("sunf:{}", sheet.number())
}

impl Draft {
    pub(super) fn lists(&self) -> &SupplementLists {
        &self.brought.lists
    }

    pub(super) fn limited(&self) -> bool {
        self.brought.limited
    }

    /// The first rule the lists break, by the check the session applies to them
    /// ([`BuiltSupplement::check`]). The cards of a limited pool are known only once the game
    /// deals them, so until then the picks stand for the pool.
    pub(super) fn error(&self, catalog: &SupplementCatalog) -> Option<Msg> {
        let list = |role, cards: &CardCounts| BuiltList {
            role,
            cards: cards.clone(),
        };
        let lists = [
            list(DeckRole::Attractions, &self.lists().attractions),
            list(DeckRole::StickerSheets, &self.lists().sticker_sheets),
        ];
        BuiltSupplement::read(&lists, &catalog.attractions)
            .and_then(|built| built.check(&catalog.attractions, self.limited().then_some(&built)))
            .err()
    }

    /// Whether another copy of `printing` can be added. A constructed player can always choose
    /// another printing of an Attraction, which takes the place of the one they had.
    pub(super) fn takes(&self, printing: &str) -> bool {
        let lists = self.lists();
        let sheet = printing.starts_with("sunf:");
        let list = if sheet {
            &lists.sticker_sheets
        } else {
            &lists.attractions
        };
        if !self.limited() {
            copies(list, printing) == 0
        } else if sheet {
            total(list) < 3
        } else {
            total(list) < u32::from(u8::MAX)
        }
    }

    fn copy(&mut self, catalog: &SupplementCatalog, named: &str, add: bool) -> bool {
        if add && !self.takes(named) {
            return false;
        }
        let limited = self.limited();
        let lists = &mut self.brought.lists;
        let list = if named.starts_with("sunf:") {
            &mut lists.sticker_sheets
        } else {
            let of = |named: &str| {
                (catalog.attractions.iter())
                    .find(|card| printing(card) == named)
                    .map(|card| card.name)
            };
            if add && !limited {
                let name = of(named);
                (lists.attractions).retain(|(_, other)| of(other) != name);
            }
            &mut lists.attractions
        };
        match list.iter().position(|(_, listed)| listed == named) {
            Some(at) if add => list[at].0 += 1,
            Some(at) if list[at].0 > 1 => list[at].0 -= 1,
            Some(at) => {
                list.remove(at);
            }
            None if add => list.push((1, named.to_owned())),
            None => return false,
        }
        true
    }
}

impl State {
    /// What the player brings beside their deck to the room, if `room`, or else to a
    /// single-player game. `None` when the deck has no use for either list, and the start screen
    /// then says nothing of them.
    pub(super) fn brought(&self, room: bool) -> Option<Brought> {
        let supplements = &self.supplements;
        let (mode, deck, submitted) = if room {
            let room = (self.room()).filter(|room| room.state == RoomState::Gathering)?;
            let seat = room.seats.get(usize::from(room.you))?;
            let mode = room.requested_mode_id().ok()?;
            (mode, seat.deck.as_deref(), room.supplement.clone())
        } else {
            let deck = self.chosen(self.format)?.key();
            let mode = self.format.id();
            let kept = supplements.solo.get(&(mode.to_owned(), deck.to_owned()));
            (mode, Some(deck), kept.cloned())
        };
        let listed = deck.and_then(|deck| supplements.catalog.decks.get(deck));
        let limited = supplements.catalog.limited.iter().any(|id| id == mode);
        (submitted.is_some() || listed.is_some() || limited).then(|| {
            let listed = (!limited).then(|| listed.cloned().unwrap_or_default());
            Brought {
                submitted: submitted.is_some(),
                lists: submitted.or_else(|| listed.clone()).unwrap_or_default(),
                listed,
                limited,
            }
        })
    }

    /// What a single-player game's start request says of the lists: nothing at all unless the
    /// player changed what their deck brings.
    pub(super) fn solo_supplements(&self) -> Vec<Option<SupplementLists>> {
        self.brought(false)
            .and_then(Brought::submission)
            .map(Some)
            .into_iter()
            .collect()
    }

    /// What the player set for the deck that the form shows, for the next version of the library.
    pub(super) fn kept_supplement(&self) -> Option<SupplementLists> {
        let key = (
            self.format.id().to_owned(),
            self.chosen(self.format)?.key().to_owned(),
        );
        self.supplements.solo.get(&key).cloned()
    }

    pub(super) fn keep_supplement(&mut self, lists: SupplementLists) {
        if let Some(deck) = self.chosen(self.format) {
            let key = (self.format.id().to_owned(), deck.key().to_owned());
            self.supplements.solo.insert(key, lists);
        }
    }
}

/// Handles the page's messages. Returns whether the screen changed.
pub(super) fn update(
    state: &mut State,
    message: &SupplementMessage,
    context: &mut Context<'_, Command, Request>,
) -> bool {
    match message {
        SupplementMessage::Catalog(catalog) => {
            state.supplements.catalog = Arc::clone(catalog);
            return true;
        }
        &SupplementMessage::Edit { room } => {
            if state.dealing() {
                return false;
            }
            let Some(brought) = state.brought(room) else {
                return false;
            };
            state.open = None;
            state.fair_info = false;
            state.supplements.draft = Some(Draft {
                room,
                brought,
                tab: SupplementKind::default(),
                inspected: None,
            });
            context.request(Request::Menu(MenuAction::Visit(Page::Supplements)));
            return true;
        }
        _ => {}
    }
    let supplements = &mut state.supplements;
    let Some(draft) = &mut supplements.draft else {
        return false;
    };
    match message {
        SupplementMessage::Tab(tab) => {
            draft.tab = *tab;
            draft.inspected = None;
        }
        SupplementMessage::Inspect(name) => {
            draft.inspected = (draft.inspected.as_ref() != Some(name)).then(|| name.clone());
        }
        SupplementMessage::Copy { printing, add } => {
            return draft.copy(&supplements.catalog, printing, *add);
        }
        SupplementMessage::Done => {
            if draft.error(&supplements.catalog).is_some() {
                return false;
            }
            let Some(Draft {
                room, mut brought, ..
            }) = supplements.draft.take()
            else {
                return false;
            };
            brought.submitted = true;
            supplements.refusal = None;
            if room {
                let now = state.brought(true).and_then(Brought::submission);
                let lists = brought.submission();
                // A guest who changes nothing stays ready.
                if lists != now {
                    context.command(Command::Room(RoomCommand::Supplement(lists)));
                }
            } else {
                state.keep_supplement(brought.lists);
            }
            context.request(Request::Menu(MenuAction::Back));
        }
        SupplementMessage::Catalog(_) | SupplementMessage::Edit { .. } => return false,
    }
    true
}
